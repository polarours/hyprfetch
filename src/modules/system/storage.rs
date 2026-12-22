use serde_json::json;

use crate::config::ModuleConfig;
use crate::model::{ModuleId, ModuleOutput, OutputRow};
use crate::modules::{Module, ModuleContext};
use crate::util::humanize_kib;

pub struct DiskModule;

pub struct BatteryModule;

impl Module for DiskModule {
    fn id(&self) -> ModuleId {
        ModuleId::Disk
    }

    fn run(&self, ctx: &ModuleContext<'_>, config: &ModuleConfig) -> ModuleOutput {
        let mut mounts = config.option_string_list("mounts");
        if mounts.is_empty() {
            mounts.push("/".to_string());
        }

        let mut rows = Vec::new();
        let mut disks = Vec::new();
        for mount in &mounts {
            let Ok(disk) = ctx.providers.system.disk_info(mount) else {
                continue;
            };

            let used_bytes = disk.total_bytes.saturating_sub(disk.available_bytes);
            let usage_percent = disk_usage_percent(used_bytes, disk.total_bytes);
            let mut rendered = format!(
                "{} / {} ({:.0}%)",
                humanize_kib(used_bytes / 1024),
                humanize_kib(disk.total_bytes / 1024),
                usage_percent
            );
            if let Some(filesystem) = disk.filesystem.as_deref() {
                rendered.push_str(&format!(" - {filesystem}"));
            }

            rows.push(
                OutputRow::new(format!("Disk ({mount})"), rendered).with_usage(usage_percent),
            );
            disks.push(json!({
                "mount": disk.mount,
                "filesystem": disk.filesystem,
                "used_bytes": used_bytes,
                "available_bytes": disk.available_bytes,
                "total_bytes": disk.total_bytes
            }));
        }

        if rows.is_empty() {
            return ModuleOutput::unavailable(self.id(), "no readable mount points");
        }

        ModuleOutput::ok(self.id(), rows, json!({ "disks": disks }))
    }
}

impl Module for BatteryModule {
    fn id(&self) -> ModuleId {
        ModuleId::Battery
    }

    fn run(&self, ctx: &ModuleContext<'_>, _config: &ModuleConfig) -> ModuleOutput {
        match ctx.providers.system.battery_info() {
            Ok(batteries) => {
                // The model name (L23M4PK5) does not belong in the label: it
                // was the widest key in the table, so it pushed every value
                // column ten cells to the right for one line of detail.
                let multiple = batteries.len() > 1;
                let rows = batteries
                    .iter()
                    .enumerate()
                    .map(|(index, battery)| {
                        let key = if multiple {
                            format!("Battery {}", index + 1)
                        } else {
                            "Battery".to_string()
                        };
                        OutputRow::new(
                            key,
                            render_battery_value(
                                battery.capacity_percent,
                                battery.status.as_deref(),
                                battery.health_percent,
                                battery.cycle_count,
                            ),
                        )
                    })
                    .collect::<Vec<_>>();
                ModuleOutput::ok(self.id(), rows, json!(batteries))
            }
            Err(error) => ModuleOutput::unavailable(self.id(), error.to_string()),
        }
    }
}

fn disk_usage_percent(used_bytes: u64, total_bytes: u64) -> f64 {
    if total_bytes == 0 {
        0.0
    } else {
        used_bytes as f64 / total_bytes as f64 * 100.0
    }
}

fn render_battery_value(
    capacity_percent: Option<u8>,
    status: Option<&str>,
    health_percent: Option<u8>,
    cycle_count: Option<u32>,
) -> String {
    let charge = match (capacity_percent, status) {
        (Some(capacity), Some(status)) => format!("{capacity}% [{status}]"),
        (Some(capacity), None) => format!("{capacity}%"),
        (None, Some(status)) => status.to_string(),
        (None, None) => "unknown".to_string(),
    };
    // Health rides along only when the firmware reports it; a battery without
    // the counters keeps the plain row instead of showing a guess.
    let mut parts = vec![charge];
    if let Some(health) = health_percent {
        parts.push(format!("health {health}%"));
    }
    if let Some(cycles) = cycle_count {
        parts.push(format!("{cycles} cycles"));
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_disk_usage_percent() {
        assert_eq!(disk_usage_percent(9, 10), 90.0);
        assert_eq!(disk_usage_percent(9, 0), 0.0);
    }

    #[test]
    fn formats_battery_value() {
        assert_eq!(
            render_battery_value(Some(49), Some("Charging"), None, None),
            "49% [Charging]"
        );
        assert_eq!(render_battery_value(Some(49), None, None, None), "49%");
        // Health and cycles join the row when the firmware reports them.
        assert_eq!(
            render_battery_value(Some(99), Some("Not charging"), Some(88), Some(120)),
            "99% [Not charging], health 88%, 120 cycles"
        );
        assert_eq!(
            render_battery_value(Some(99), None, Some(88), None),
            "99%, health 88%"
        );
    }
}
