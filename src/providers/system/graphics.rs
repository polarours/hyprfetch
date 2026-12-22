use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;

use super::ProviderError;
use super::SystemProvider;
use super::{read_trimmed, run_with_timeout};

#[derive(Debug, Clone, Serialize)]
pub struct GpuInfo {
    pub vendor: String,
    pub device_id: String,
    pub model: Option<String>,
    pub vram_mib: Option<u64>,
    pub usage_percent: Option<f64>,
}

impl GpuInfo {
    /// The short label used for the GPU row: the marketing prefix and the
    /// board qualifier are dropped and the VRAM is rounded to GB, so
    /// `NVIDIA GeForce RTX 4060 Max-Q / Mobile (8188 MiB)` becomes
    /// `NVIDIA RTX 4060 (8 GB)`. The full string stays in [`display_name`],
    /// reachable with `full = true` on the module.
    ///
    /// A card with no model name has nothing to shorten: it keeps the long
    /// vendor + device-id fallback.
    pub fn short_display_name(&self) -> String {
        let Some(model) = self.model.as_deref() else {
            return self.display_name();
        };
        let short_model = shorten_gpu_model(model);
        let base = if starts_with_vendor(&short_model, &self.vendor) {
            short_model
        } else {
            format!("{} {}", self.vendor, short_model)
        };
        let base = match self.vram_mib {
            Some(vram) => format!("{base} ({})", format_vram(vram)),
            None => base,
        };
        if let Some(usage) = self.usage_percent {
            format!("{base} ({usage:.1}%)")
        } else {
            base
        }
    }

    pub fn display_name(&self) -> String {
        let base = match (&self.model, self.vram_mib) {
            (Some(model), Some(vram)) if starts_with_vendor(model, &self.vendor) => {
                format!("{model} ({vram} MiB)")
            }
            (Some(model), Some(vram)) => format!("{} {} ({vram} MiB)", self.vendor, model),
            (Some(model), _) if starts_with_vendor(model, &self.vendor) => model.clone(),
            (Some(model), _) => format!("{} {}", self.vendor, model),
            (None, Some(vram)) => format!("{} {} ({vram} MiB)", self.vendor, self.device_id),
            (None, _) => format!("{} {}", self.vendor, self.device_id),
        };
        if let Some(usage) = self.usage_percent {
            format!("{base} ({usage:.1}%)")
        } else {
            base
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct PciDeviceName {
    vendor: String,
    device: String,
}

/// A DRM GPU device: vendor, PCI device id, model, VRAM in MiB, sysfs path.
type GpuDevice = (String, String, Option<String>, Option<u64>, PathBuf);

fn lookup_pci_device_name(vendor_id: &str, device_id: &str) -> Option<PciDeviceName> {
    for path in pci_ids_paths() {
        let Ok(raw) = fs::read_to_string(path) else {
            continue;
        };
        if let Some(device) = parse_pci_ids(&raw, vendor_id, device_id) {
            return Some(device);
        }
    }

    None
}

fn pci_ids_paths() -> &'static [&'static str] {
    &[
        "/usr/share/hwdata/pci.ids",
        "/usr/share/misc/pci.ids",
        "/usr/share/pci.ids",
    ]
}

fn parse_pci_ids(raw: &str, vendor_id: &str, device_id: &str) -> Option<PciDeviceName> {
    let vendor_id = normalize_pci_id(vendor_id);
    let device_id = normalize_pci_id(device_id);
    let mut active_vendor = None;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if !line.starts_with('\t') {
            let Some((id, name)) = split_pci_id_line(trimmed) else {
                active_vendor = None;
                continue;
            };
            if id.eq_ignore_ascii_case(&vendor_id) {
                active_vendor = Some(name.to_string());
            } else if active_vendor.is_some() {
                break;
            }
            continue;
        }

        if active_vendor.is_none() || line.starts_with("\t\t") {
            continue;
        }

        let Some((id, name)) = split_pci_id_line(trimmed) else {
            continue;
        };
        if id.eq_ignore_ascii_case(&device_id) {
            return Some(PciDeviceName {
                vendor: active_vendor.unwrap_or_default(),
                device: clean_pci_device_name(name),
            });
        }
    }

    None
}

fn split_pci_id_line(line: &str) -> Option<(&str, &str)> {
    let mut parts = line.splitn(2, char::is_whitespace);
    let id = parts.next()?.trim();
    let name = parts.next()?.trim();
    (!id.is_empty() && !name.is_empty()).then_some((id, name))
}

fn clean_pci_device_name(name: &str) -> String {
    let name = name.trim();
    if let Some(start) = name.find('[')
        && let Some(end) = name.rfind(']')
        && end > start + 1
    {
        return name[start + 1..end].trim().to_string();
    }
    name.to_string()
}

fn normalize_pci_id(value: &str) -> String {
    value
        .trim()
        .strip_prefix("0x")
        .unwrap_or_else(|| value.trim())
        .to_ascii_lowercase()
}

fn vendor_name(vendor_id: &str, fallback: Option<&str>) -> String {
    match normalize_pci_id(vendor_id).as_str() {
        "1002" => "AMD".to_string(),
        "10de" => "NVIDIA".to_string(),
        "8086" => "Intel".to_string(),
        "1af4" => "Virtio".to_string(),
        _ => fallback
            .filter(|value| !value.is_empty())
            .unwrap_or("Unknown")
            .to_string(),
    }
}

fn starts_with_vendor(model: &str, vendor: &str) -> bool {
    model
        .to_ascii_lowercase()
        .starts_with(&vendor.to_ascii_lowercase())
}

/// `GeForce RTX 4060 Max-Q / Mobile` → `RTX 4060`. Marketing prefixes and
/// board qualifiers are the parts that make a GPU name twice as long as it
/// needs to be in a table; the model number is what identifies the card.
fn shorten_gpu_model(model: &str) -> String {
    let mut name = model.trim().to_string();

    for prefix in ["geforce ", "radeon "] {
        if name.len() > prefix.len() && name.to_ascii_lowercase().starts_with(prefix) {
            name = name[prefix.len()..].trim().to_string();
            break;
        }
    }

    const SUFFIXES: &[&str] = &[
        " max-q / mobile",
        " / mobile",
        " laptop gpu",
        " mobile gpu",
        " mobile",
        " laptop",
        " max-q",
    ];
    loop {
        let lower = name.to_ascii_lowercase();
        match SUFFIXES.iter().find(|suffix| lower.ends_with(*suffix)) {
            Some(suffix) if name.len() > suffix.len() => {
                name.truncate(name.len() - suffix.len());
                name = name.trim().to_string();
            }
            _ => break,
        }
    }
    name
}

/// VRAM as a one-number figure: 8188 MiB is 8 GB, 512 MiB stays in MB.
fn format_vram(mib: u64) -> String {
    if mib >= 1024 {
        format!("{} GB", (mib as f64 / 1024.0).round() as u64)
    } else {
        format!("{mib} MB")
    }
}

fn read_gpu_usage(
    vendor: &str,
    card_path: &Path,
    nvidia_gpus: &HashMap<String, NvidiaGpu>,
) -> Option<f64> {
    if vendor.eq_ignore_ascii_case("nvidia") {
        return nvidia_gpu_usage(card_path, nvidia_gpus);
    }
    if vendor.eq_ignore_ascii_case("amd") || vendor.eq_ignore_ascii_case("advanced micro devices") {
        return read_amd_gpu_usage(card_path);
    }
    if vendor.eq_ignore_ascii_case("intel") {
        return read_intel_gpu_usage(card_path);
    }
    None
}

/// What nvidia-smi reports about one device.
#[derive(Debug, Clone, Copy)]
struct NvidiaGpu {
    usage_percent: Option<f64>,
    memory_total_mib: Option<u64>,
}

/// Utilisation of a single NVIDIA device, matched by PCI bus id.
fn nvidia_gpu_usage(card_path: &Path, nvidia_gpus: &HashMap<String, NvidiaGpu>) -> Option<f64> {
    match_nvidia_usage(drm_pci_bus_id(card_path).as_deref(), nvidia_gpus)
}

/// The amount of memory of a single NVIDIA device, matched by PCI bus id.
fn nvidia_gpu_memory(card_path: &Path, nvidia_gpus: &HashMap<String, NvidiaGpu>) -> Option<u64> {
    match_nvidia_memory(drm_pci_bus_id(card_path).as_deref(), nvidia_gpus)
}

/// Match a reported NVIDIA utilisation against a device.
fn match_nvidia_usage(
    bus_id: Option<&str>,
    nvidia_gpus: &HashMap<String, NvidiaGpu>,
) -> Option<f64> {
    if let Some(bus_id) = bus_id
        && let Some(gpu) = nvidia_gpus.get(bus_id)
    {
        return gpu.usage_percent;
    }

    // Fall back to the only reported value when the bus ids cannot be matched,
    // for example because nvidia-smi reports a different domain width. A card
    // whose utilization is unavailable contributes no value.
    match nvidia_gpus.len() {
        1 => nvidia_gpus
            .values()
            .next()
            .and_then(|gpu| gpu.usage_percent),
        _ => None,
    }
}

/// Match the reported amount of memory against a device.
fn match_nvidia_memory(
    bus_id: Option<&str>,
    nvidia_gpus: &HashMap<String, NvidiaGpu>,
) -> Option<u64> {
    if let Some(bus_id) = bus_id
        && let Some(gpu) = nvidia_gpus.get(bus_id)
    {
        return gpu.memory_total_mib;
    }

    match nvidia_gpus.len() {
        1 => nvidia_gpus
            .values()
            .next()
            .and_then(|gpu| gpu.memory_total_mib),
        _ => None,
    }
}

/// How long the `nvidia-smi` query may take before its numbers give up. A
/// wedged driver or a runtime-PM wake must not stall the whole fetch.
const NVIDIA_PROBE_TIMEOUT: Duration = Duration::from_millis(2_000);

/// Every NVIDIA device, keyed by PCI bus id.
fn read_nvidia_gpus() -> HashMap<String, NvidiaGpu> {
    let Some(output) = run_with_timeout(
        "nvidia-smi",
        &[
            "--query-gpu=pci.bus_id,utilization.gpu,memory.total",
            "--format=csv,noheader,nounits",
        ],
        NVIDIA_PROBE_TIMEOUT,
    ) else {
        return HashMap::new();
    };

    parse_nvidia_smi(&output)
}

/// Parse the CSV output of `nvidia-smi`. A card with unavailable utilization
/// still gets an entry so its bus id remains in the map; otherwise a two-card
/// machine could look like a one-card machine and the single-value fallback
/// would report one card's numbers for both.
fn parse_nvidia_smi(stdout: &str) -> HashMap<String, NvidiaGpu> {
    stdout
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(',');
            let bus_id = fields.next()?.trim();
            if bus_id.is_empty() {
                return None;
            }
            let usage = fields
                .next()
                .and_then(|value| value.trim().parse::<f64>().ok());
            let memory = fields
                .next()
                .and_then(|value| value.trim().parse::<u64>().ok());
            Some((
                normalize_pci_bus_id(bus_id),
                NvidiaGpu {
                    usage_percent: usage,
                    memory_total_mib: memory,
                },
            ))
        })
        .collect()
}

/// PCI bus id of a DRM device, for example `0000:01:00.0`.
fn drm_pci_bus_id(card_path: &Path) -> Option<String> {
    let resolved = fs::canonicalize(card_path.join("device")).ok()?;
    let name = resolved.file_name()?.to_str()?;
    name.contains(':').then(|| normalize_pci_bus_id(name))
}

/// Normalize a PCI bus id to the 8-digit domain form used by `nvidia-smi`.
///
/// Sysfs reports a 4-digit domain (`0000:01:00.0`) while `nvidia-smi` reports
/// an 8-digit one (`00000000:01:00.0`).
fn normalize_pci_bus_id(bus_id: &str) -> String {
    let Some((domain, rest)) = bus_id.split_once(':') else {
        return bus_id.to_string();
    };

    let mut domain = domain.to_string();
    while domain.len() < 8 {
        domain.insert(0, '0');
    }
    format!("{domain}:{rest}")
}

fn read_amd_gpu_usage(card_path: &Path) -> Option<f64> {
    let raw = fs::read_to_string(card_path.join("device/gpu_busy_percent")).ok()?;
    raw.trim().parse::<f64>().ok()
}

fn read_intel_gpu_usage(card_path: &Path) -> Option<f64> {
    // i915 exposes `device/gt_busy_percent`; xe exposes `gt/gt0/busy_percent`.
    // `device/gt_perf_status` is a hex register dump, not a percentage.
    for path in [
        card_path.join("device/gt_busy_percent"),
        card_path.join("gt/gt0/busy_percent"),
    ] {
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(percent) = raw.trim().parse::<f64>()
        {
            return Some(percent);
        }
    }
    None
}

fn read_gpu_vram(device_path: &Path) -> Option<u64> {
    let vram_total = device_path.join("mem_info_vram_total");
    if let Ok(raw) = fs::read_to_string(vram_total) {
        if let Ok(bytes) = raw.trim().parse::<u64>() {
            let mib = bytes / (1024 * 1024);
            if mib > 0 {
                return Some(mib);
            }
        }
    }
    // The size of a PCI BAR (resource0) is not the amount of video memory, so
    // there is no fallback when the dedicated VRAM attribute is unavailable.
    None
}

impl SystemProvider {
    pub fn gpu_info(&self) -> Result<Vec<GpuInfo>, ProviderError> {
        let drm_path = Path::new("/sys/class/drm");
        let entries = fs::read_dir(drm_path).map_err(ProviderError::io)?;
        let mut gpus: BTreeSet<GpuDevice> = BTreeSet::new();

        for entry in entries {
            let entry = entry.map_err(ProviderError::io)?;
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                continue;
            };
            if !name.starts_with("card") || name.contains('-') {
                continue;
            }

            let device_path = entry.path().join("device");
            if !device_path.exists() {
                continue;
            }

            let vendor_id = read_trimmed(device_path.join("vendor")).unwrap_or_default();
            let device_id = read_trimmed(device_path.join("device")).unwrap_or_default();
            if vendor_id.is_empty() || device_id.is_empty() {
                continue;
            }

            let product_name = read_trimmed(device_path.join("product_name"))
                .ok()
                .filter(|value| !value.is_empty());
            let pci_device = lookup_pci_device_name(&vendor_id, &device_id);
            let vendor = vendor_name(
                &vendor_id,
                pci_device.as_ref().map(|device| device.vendor.as_str()),
            );
            let model = pci_device.map(|device| device.device).or(product_name);
            let vram_mib = read_gpu_vram(&device_path);
            gpus.insert((vendor, device_id, model, vram_mib, entry.path()));
        }

        if gpus.is_empty() {
            return Err(ProviderError::not_found("no DRM GPU devices found"));
        }

        // The vendor tool costs a process spawn (~20 ms) and is skipped in
        // fast mode: usage and vendor-reported VRAM are simply omitted.
        let nvidia_gpus = if self.fast {
            HashMap::new()
        } else {
            read_nvidia_gpus()
        };

        Ok(gpus
            .into_iter()
            .map(|(vendor, device_id, model, vram_mib, card_path)| {
                let usage_percent = read_gpu_usage(&vendor, &card_path, &nvidia_gpus);
                // nvidia-smi knows how much memory the card has; the size of
                // the PCI bar is not the amount of video memory
                let vram_mib = if self.fast {
                    // The PCI BAR is not video memory; without the vendor tool
                    // there is no trustworthy VRAM size, so omit it.
                    None
                } else if vendor.eq_ignore_ascii_case("nvidia") {
                    nvidia_gpu_memory(&card_path, &nvidia_gpus).or(vram_mib)
                } else {
                    vram_mib
                };
                GpuInfo {
                    vendor,
                    device_id,
                    model,
                    vram_mib,
                    usage_percent,
                }
            })
            .collect())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn does_not_report_pci_bar_size_as_vram() {
        // An integrated GPU has no dedicated `mem_info_vram_total`. The PCI
        // BAR (resource0) is not video memory, so it must not be reported as
        // such — the comments in gpu_info say exactly this.
        let dir = tempfile::tempdir().unwrap();
        let device = dir.path();
        fs::write(device.join("resource0"), vec![0u8; 4 * 1024 * 1024]).unwrap();

        assert_eq!(read_gpu_vram(device), None);
    }

    #[test]
    fn reads_intel_busy_percent_from_the_right_file() {
        let dir = tempfile::tempdir().unwrap();
        let card = dir.path();
        let device = card.join("device");
        fs::create_dir(&device).unwrap();
        fs::write(device.join("gt_busy_percent"), "42\n").unwrap();

        assert_eq!(read_intel_gpu_usage(card), Some(42.0));
    }

    #[test]
    fn reads_intel_busy_percent_from_xe_gt_directory() {
        let dir = tempfile::tempdir().unwrap();
        let card = dir.path();
        let gt0 = card.join("gt/gt0");
        fs::create_dir_all(&gt0).unwrap();
        fs::write(gt0.join("busy_percent"), "17\n").unwrap();

        assert_eq!(read_intel_gpu_usage(card), Some(17.0));
    }

    #[test]
    fn parses_pci_ids_for_gpu_names() {
        let raw = r#"
10de  NVIDIA Corporation
	28e0  AD107M [GeForce RTX 4060 Max-Q / Mobile]
8086  Intel Corporation
	7d55  Meteor Lake-P [Intel Arc Graphics]
"#;

        let nvidia = parse_pci_ids(raw, "0x10de", "0x28e0").unwrap();
        assert_eq!(nvidia.vendor, "NVIDIA Corporation");
        assert_eq!(nvidia.device, "GeForce RTX 4060 Max-Q / Mobile");

        let intel = parse_pci_ids(raw, "8086", "7d55").unwrap();
        assert_eq!(intel.vendor, "Intel Corporation");
        assert_eq!(intel.device, "Intel Arc Graphics");
    }

    #[test]
    fn gpu_short_name_drops_brand_and_board_qualifier() {
        let gpu = GpuInfo {
            vendor: "NVIDIA".to_string(),
            device_id: "0x28e0".to_string(),
            model: Some("GeForce RTX 4060 Max-Q / Mobile".to_string()),
            vram_mib: Some(8188),
            usage_percent: Some(45.0),
        };
        assert_eq!(gpu.short_display_name(), "NVIDIA RTX 4060 (8 GB) (45.0%)");
        // The full form is still available for `full = true`.
        assert_eq!(
            gpu.display_name(),
            "NVIDIA GeForce RTX 4060 Max-Q / Mobile (8188 MiB) (45.0%)"
        );
    }

    #[test]
    fn gpu_short_name_keeps_chips_without_a_brand_prefix() {
        let gpu = GpuInfo {
            vendor: "Intel".to_string(),
            device_id: "0x7d55".to_string(),
            model: Some("Intel Arc Graphics".to_string()),
            vram_mib: None,
            usage_percent: None,
        };
        assert_eq!(gpu.short_display_name(), "Intel Arc Graphics");
    }

    #[test]
    fn gpu_short_name_falls_back_when_there_is_no_model() {
        let gpu = GpuInfo {
            vendor: "NVIDIA".to_string(),
            device_id: "0x1234".to_string(),
            model: None,
            vram_mib: Some(512),
            usage_percent: None,
        };
        assert_eq!(gpu.short_display_name(), "NVIDIA 0x1234 (512 MiB)");
    }

    #[test]
    fn gpu_display_name_avoids_duplicate_vendor_prefix() {
        let gpu = GpuInfo {
            vendor: "Intel".to_string(),
            device_id: "0x7d55".to_string(),
            model: Some("Intel Arc Graphics".to_string()),
            vram_mib: None,
            usage_percent: None,
        };

        assert_eq!(gpu.display_name(), "Intel Arc Graphics");
    }

    #[test]
    fn normalizes_pci_bus_id_domains() {
        assert_eq!(normalize_pci_bus_id("0000:01:00.0"), "00000000:01:00.0");
        assert_eq!(normalize_pci_bus_id("00000000:01:00.0"), "00000000:01:00.0");
        assert_eq!(normalize_pci_bus_id("not-a-bus-id"), "not-a-bus-id");
    }

    #[test]
    fn a_gpu_with_unavailable_usage_keeps_its_bus_id() {
        // When one card reports [N/A] utilization, dropping its row from the
        // map shrinks the map to one entry and the "only GPU" fallback then
        // assigns the other card's usage to it. Keep the bus id with no usage.
        let raw = "00000000:01:00.0, 50, 4096\n00000000:02:00.0, [N/A], 8188\n";
        let gpus = parse_nvidia_smi(raw);

        assert_eq!(gpus.len(), 2);
        assert_eq!(gpus["00000000:02:00.0"].usage_percent, None);
        // A third, unmatched bus id must not inherit a value from the map.
        assert_eq!(match_nvidia_usage(Some("00000000:09:00.0"), &gpus), None);
        // The card with real usage still reports it.
        assert_eq!(
            match_nvidia_usage(Some("00000000:01:00.0"), &gpus),
            Some(50.0)
        );
    }

    #[test]
    fn matches_nvidia_usage_by_bus_id() {
        let gpus = nvidia_gpus(&[
            ("00000000:01:00.0", 12.0, Some(4096)),
            ("00000000:02:00.0", 34.0, Some(8188)),
        ]);

        assert_eq!(
            match_nvidia_usage(Some("00000000:02:00.0"), &gpus),
            Some(34.0)
        );
        assert_eq!(match_nvidia_usage(Some("00000000:03:00.0"), &gpus), None);
    }

    #[test]
    fn falls_back_to_the_only_nvidia_usage() {
        let gpus = nvidia_gpus(&[("00000000:01:00.0", 12.0, Some(4096))]);

        assert_eq!(
            match_nvidia_usage(Some("00000000:09:00.0"), &gpus),
            Some(12.0)
        );
        assert_eq!(match_nvidia_usage(None, &gpus), Some(12.0));
    }

    #[test]
    fn matches_the_nvidia_memory_by_bus_id() {
        let gpus = nvidia_gpus(&[
            ("00000000:01:00.0", 12.0, Some(4096)),
            ("00000000:02:00.0", 34.0, Some(8188)),
        ]);

        assert_eq!(
            match_nvidia_memory(Some("00000000:02:00.0"), &gpus),
            Some(8188)
        );
        assert_eq!(match_nvidia_memory(Some("00000000:03:00.0"), &gpus), None);
    }

    #[test]
    fn falls_back_to_the_only_nvidia_memory() {
        let gpus = nvidia_gpus(&[("00000000:01:00.0", 12.0, Some(4096))]);

        assert_eq!(
            match_nvidia_memory(Some("00000000:09:00.0"), &gpus),
            Some(4096)
        );
        assert_eq!(match_nvidia_memory(None, &gpus), Some(4096));
    }

    /// The nvidia-smi output of a card, for the tests above.
    fn nvidia_gpus(entries: &[(&str, f64, Option<u64>)]) -> HashMap<String, NvidiaGpu> {
        entries
            .iter()
            .map(|(bus_id, usage, memory)| {
                (
                    (*bus_id).to_string(),
                    NvidiaGpu {
                        usage_percent: Some(*usage),
                        memory_total_mib: *memory,
                    },
                )
            })
            .collect()
    }
}
