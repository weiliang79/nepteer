//! Documented Windows power data and non-identifying manufacturer/model only.
//! Conversion helpers also compile in macOS tests; native calls are Windows-only.
use super::*;

pub(super) struct WindowsProvider(pub std::sync::Arc<super::coordinator::Coordinator>);

#[derive(Debug, Clone, Copy)]
pub(super) struct PowerReading {
    pub ac: u8,
    pub flags: u8,
    pub percent: u8,
}

#[derive(Debug, Default, Clone)]
pub(super) struct DeviceReading {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub oversized: bool,
}

struct BatteryReading {
    percent: Option<Percent>,
    charge: ChargeState,
    status: BatteryStatus,
    issue: Option<String>,
}

// ACLineStatus is independent of battery flags, percentage and optional identity.
fn power_source(ac: u8) -> PowerSource {
    match ac {
        0 => PowerSource::Offline,
        1 => PowerSource::Online,
        _ => PowerSource::Unknown,
    }
}

fn convert_power(result: Result<PowerReading, u32>) -> BatteryReading {
    let raw = match result {
        Ok(raw) => raw,
        Err(code) => {
            return BatteryReading {
                percent: None,
                charge: ChargeState::Unknown,
                status: BatteryStatus::Error,
                issue: Some(format!(
                    "Battery: GetSystemPowerStatus failed (Windows error {code})."
                )),
            }
        }
    };
    // 255 is the unknown sentinel, NOT a bitmask (it includes the no-battery bit).
    if raw.flags != 255 && raw.flags & 128 != 0 {
        return BatteryReading {
            percent: None,
            charge: ChargeState::Unknown,
            status: BatteryStatus::NoBattery,
            issue: None,
        };
    }
    let percent = Percent::new(raw.percent).ok();
    let valid_flags = raw.flags != 255 && raw.flags & !(1 | 2 | 4 | 8) == 0;
    let charge = if !valid_flags {
        ChargeState::Unknown
    } else if raw.flags & 8 != 0 {
        ChargeState::Charging
    } else if raw.ac == 0 {
        ChargeState::Discharging
    } else if raw.ac == 1 && raw.percent == 100 {
        // GetSystemPowerStatus has no independent "full" flag.
        ChargeState::Full
    } else {
        // AC connected below 100% does not prove charging or discharging.
        ChargeState::Unknown
    };
    BatteryReading {
        percent,
        charge,
        status: if percent.is_some() {
            BatteryStatus::Available
        } else {
            BatteryStatus::Unknown
        },
        issue: if raw.percent > 100 && raw.percent != 255 {
            Some("Battery: Windows returned an invalid percentage.".into())
        } else if !valid_flags {
            Some("Battery: charging status is unknown.".into())
        } else {
            None
        },
    }
}

fn clean_identity(value: Option<String>) -> Option<String> {
    let value = value?.trim().to_owned();
    if value.is_empty()
        || matches!(
            value.to_ascii_lowercase().as_str(),
            "unknown"
                | "none"
                | "not specified"
                | "default string"
                | "to be filled by o.e.m."
                | "system manufacturer"
                | "system product name"
        )
    {
        None
    } else {
        Some(value)
    }
}

#[cfg(test)]
fn windows_snapshot(
    power: Result<PowerReading, u32>,
    identity: Result<DeviceReading, ()>,
) -> Result<Snapshot, String> {
    snapshot_with_identity(
        power,
        match identity {
            Ok(value) => super::coordinator::Identity::Ready(normalize_identity(value)),
            Err(()) => super::coordinator::Identity::Failed,
        },
        timestamp(),
    )
}

pub(super) fn normalize_identity(mut value: DeviceReading) -> DeviceReading {
    for field in [&mut value.manufacturer, &mut value.model] {
        *field = clean_identity(field.take());
        if field.as_ref().is_some_and(|v| v.len() > 1024) {
            *field = None;
            value.oversized = true;
        }
    }
    value
}

pub(super) fn snapshot_with_identity(
    power: Result<PowerReading, u32>,
    identity: super::coordinator::Identity,
    time: Result<u64, String>,
) -> Result<Snapshot, String> {
    use super::coordinator::Identity;
    let power_source = power
        .as_ref()
        .map_or(PowerSource::Unknown, |raw| power_source(raw.ac));
    let battery = convert_power(power);
    let mut issues: Vec<String> = battery.issue.into_iter().collect();
    let value = match identity {
        Identity::Ready(value) | Identity::Empty(value) => {
            if value.oversized {
                issues.push(
                    "Device: oversized manufacturer/model information is unavailable.".into(),
                );
            }
            value
        }
        Identity::Failed => {
            issues.push("Device: manufacturer/model query failed or returned no result.".into());
            DeviceReading::default()
        }
        Identity::Closed => return Err(super::coordinator::CLOSED.into()),
        Identity::Running | Identity::NotStarted => {
            issues.push(super::coordinator::PENDING.into());
            DeviceReading::default()
        }
    };
    let device = Device {
        manufacturer: value.manufacturer,
        model: value.model,
        platform: "Windows".into(),
        host_platform: "windows".into(),
    };
    Ok(Snapshot {
        source: DataSource::Windows,
        captured_at_unix_ms: time?,
        device,
        capabilities: Capabilities {
            battery: true,
            cpu_temperature: false,
            gpu_temperature: false,
            fan_rpm: false,
            hardware_controls: false,
        },
        battery_percent: battery.percent,
        charge_state: battery.charge,
        power_source,
        battery_status: battery.status,
        issues,
        cpu_temperature_celsius: None,
        gpu_temperature_celsius: None,
        fan_rpm: None,
    })
}

#[cfg(windows)]
pub(super) fn read_power() -> Result<PowerReading, u32> {
    use windows_sys::Win32::{
        Foundation::GetLastError,
        System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
    };
    let mut status = std::mem::MaybeUninit::<SYSTEM_POWER_STATUS>::uninit();
    // SAFETY: valid, aligned output pointer to the documented structure; read only after success.
    if unsafe { GetSystemPowerStatus(status.as_mut_ptr()) } == 0 {
        // SAFETY: called immediately after the failing Windows API on the same thread.
        return Err(unsafe { GetLastError() });
    }
    // SAFETY: GetSystemPowerStatus succeeded and initialized the structure.
    let status = unsafe { status.assume_init() };
    Ok(PowerReading {
        ac: status.ACLineStatus,
        flags: status.BatteryFlag,
        percent: status.BatteryLifePercent,
    })
}

#[cfg(windows)]
pub(super) fn read_device() -> Result<DeviceReading, ()> {
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct ComputerSystem {
        manufacturer: Option<String>,
        model: Option<String>,
    }
    // Local ROOT\CIMV2 only. SELECT exactly two non-unique fields, never SELECT *.
    // Every interface and enumerator is destroyed here, on the identity thread,
    // before this function returns and before coordinator publication.
    let connection = wmi::WMIConnection::new().map_err(|_| ())?;
    let mut results = connection
        .exec_query("SELECT Manufacturer, Model FROM Win32_ComputerSystem")
        .map_err(|_| ())?;
    let value: ComputerSystem = first_result(&mut results)?.into_desr().map_err(|_| ())?;
    Ok(DeviceReading {
        manufacturer: value.manufacturer,
        model: value.model,
        oversized: false,
    })
}

#[cfg(any(windows, test))]
fn first_result<T, E>(results: &mut impl Iterator<Item = Result<T, E>>) -> Result<T, ()> {
    results.next().ok_or(())?.map_err(|_| ())
}

// Non-Windows production selects Mock; synthetic tests inject both adapters.
#[cfg(not(windows))]
pub(super) fn read_power() -> Result<PowerReading, u32> {
    Err(50)
}
#[cfg(not(windows))]
pub(super) fn read_device() -> Result<DeviceReading, ()> {
    Err(())
}

impl TelemetryProvider for WindowsProvider {
    fn snapshot(&self) -> Result<Snapshot, String> {
        self.0.snapshot()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn power(ac: u8, flags: u8, percent: u8) -> BatteryReading {
        convert_power(Ok(PowerReading { ac, flags, percent }))
    }
    #[test]
    fn percentages_preserve_zero_and_reject_unknown_and_invalid() {
        for value in [0, 1, 50, 99, 100] {
            assert_eq!(power(0, 0, value).percent, Some(Percent(value)));
        }
        for value in [101, 254, 255] {
            let reading = power(0, 0, value);
            assert_eq!(reading.percent, None);
            assert_eq!(reading.status, BatteryStatus::Unknown);
        }
        assert!(power(0, 0, 101).issue.is_some());
    }
    #[test]
    fn no_battery_overrides_percentage_and_unknown_flags_are_not_no_battery() {
        for flags in [128, 128 | 8] {
            let reading = power(1, flags, 100);
            assert_eq!(reading.status, BatteryStatus::NoBattery);
            assert_eq!(reading.percent, None);
            assert_eq!(reading.charge, ChargeState::Unknown);
        }
        assert_eq!(power(255, 255, 255).status, BatteryStatus::Unknown);
        assert_eq!(power(255, 255, 50).percent, Some(Percent(50)));
    }
    #[test]
    fn charging_discharging_full_and_unknown_are_conservative() {
        assert_eq!(power(1, 8 | 1, 70).charge, ChargeState::Charging);
        assert_eq!(power(0, 0, 0).charge, ChargeState::Discharging);
        assert_eq!(power(1, 1, 100).charge, ChargeState::Full);
        assert_eq!(power(1, 8, 100).charge, ChargeState::Charging);
        assert_eq!(power(1, 0, 70).charge, ChargeState::Unknown);
        assert_eq!(power(255, 0, 100).charge, ChargeState::Unknown);
        assert_eq!(power(1, 255, 100).charge, ChargeState::Unknown);
        assert_eq!(power(0, 16, 50).charge, ChargeState::Unknown);
    }
    #[test]
    fn failures_remain_windows_and_sensors_are_never_fabricated() {
        let value = windows_snapshot(Err(5), Err(())).unwrap();
        assert_eq!(value.source, DataSource::Windows);
        assert_eq!(value.battery_status, BatteryStatus::Error);
        assert_eq!(value.battery_percent, None);
        assert_eq!(value.charge_state, ChargeState::Unknown);
        assert_eq!(value.device.manufacturer, None);
        assert_eq!(value.device.model, None);
        assert_eq!(value.issues.len(), 2);
        assert!(value.issues[0].contains("Windows error 5"));
        assert_eq!(value.cpu_temperature_celsius, None);
        assert_eq!(value.gpu_temperature_celsius, None);
        assert_eq!(value.fan_rpm, None);
        assert!(
            !value.capabilities.cpu_temperature
                && !value.capabilities.fan_rpm
                && !value.capabilities.hardware_controls
        );
        assert!(serde_json::to_value(value).unwrap()["batteryPercent"].is_null());
    }
    #[test]
    fn identity_is_optional_trimmed_and_never_classifies_deck_variants() {
        let value = windows_snapshot(
            Ok(PowerReading {
                ac: 1,
                flags: 8,
                percent: 55,
            }),
            Ok(DeviceReading {
                manufacturer: Some(" Valve ".into()),
                model: Some(" Jupiter ".into()),
                oversized: false,
            }),
        )
        .unwrap();
        assert_eq!(value.device.manufacturer.as_deref(), Some("Valve"));
        assert_eq!(value.device.model.as_deref(), Some("Jupiter"));
        for placeholder in [" ", "Unknown", "To Be Filled By O.E.M.", "Default string"] {
            assert_eq!(clean_identity(Some(placeholder.into())), None);
        }
        assert_eq!(clean_identity(None), None);
        let value = windows_snapshot(
            Ok(PowerReading {
                ac: 0,
                flags: 0,
                percent: 50,
            }),
            Err(()),
        )
        .unwrap();
        assert_eq!(value.battery_percent, Some(Percent(50)));
        assert_eq!(value.device.model, None);
    }
}

#[cfg(test)]
mod first_result_tests {
    use super::*;
    #[test]
    fn c17_no_row_is_failure_and_extra_rows_are_never_consumed() {
        assert!(first_result(&mut std::iter::empty::<Result<DeviceReading, ()>>()).is_err());
        let mut calls = 0;
        let mut rows = std::iter::from_fn(|| {
            calls += 1;
            assert_eq!(calls, 1);
            Some(Ok::<_, ()>(DeviceReading::default()))
        });
        assert!(first_result(&mut rows).is_ok());
        assert_eq!(calls, 1);
        assert!(
            first_result(&mut [Err::<DeviceReading, _>("fake-private-error")].into_iter()).is_err()
        );
    }
}

#[cfg(test)]
mod power_contract_tests {
    use super::*;
    #[test]
    fn c13_c14_c15_c16_percentage_and_charge_are_independent() {
        for (raw, percent, status, charge, issue) in [
            (
                PowerReading {
                    ac: 0,
                    flags: 0,
                    percent: 0,
                },
                Some(Percent(0)),
                BatteryStatus::Available,
                ChargeState::Discharging,
                false,
            ),
            (
                PowerReading {
                    ac: 1,
                    flags: 8,
                    percent: 255,
                },
                None,
                BatteryStatus::Unknown,
                ChargeState::Charging,
                false,
            ),
            (
                PowerReading {
                    ac: 0,
                    flags: 0,
                    percent: 255,
                },
                None,
                BatteryStatus::Unknown,
                ChargeState::Discharging,
                false,
            ),
            (
                PowerReading {
                    ac: 1,
                    flags: 255,
                    percent: 255,
                },
                None,
                BatteryStatus::Unknown,
                ChargeState::Unknown,
                true,
            ),
            (
                PowerReading {
                    ac: 1,
                    flags: 128 | 8,
                    percent: 100,
                },
                None,
                BatteryStatus::NoBattery,
                ChargeState::Unknown,
                false,
            ),
            (
                PowerReading {
                    ac: 1,
                    flags: 255,
                    percent: 50,
                },
                Some(Percent(50)),
                BatteryStatus::Available,
                ChargeState::Unknown,
                true,
            ),
            (
                PowerReading {
                    ac: 0,
                    flags: 16,
                    percent: 50,
                },
                Some(Percent(50)),
                BatteryStatus::Available,
                ChargeState::Unknown,
                true,
            ),
        ] {
            let battery = convert_power(Ok(raw));
            assert_eq!(
                (
                    battery.percent,
                    battery.status,
                    battery.charge,
                    battery.issue.is_some()
                ),
                (percent, status, charge, issue)
            );
        }
    }
}

#[cfg(test)]
mod power_source_tests {
    use super::super::coordinator::Identity;
    use super::*;

    #[test]
    fn p01_p04_all_ac_bytes_map_in_actual_snapshot_assembly() {
        for ac in 0..=255 {
            let value = snapshot_with_identity(
                Ok(PowerReading {
                    ac,
                    flags: 8,
                    percent: 70,
                }),
                Identity::Failed,
                Ok(42),
            )
            .unwrap();
            assert_eq!(
                value.power_source,
                match ac {
                    0 => PowerSource::Offline,
                    1 => PowerSource::Online,
                    _ => PowerSource::Unknown,
                }
            );
            assert_eq!(value.charge_state, ChargeState::Charging);
            assert_eq!(value.battery_percent, Some(Percent(70)));
            assert_eq!(value.captured_at_unix_ms, 42);
            assert_eq!(
                value.issues,
                ["Device: manufacturer/model query failed or returned no result."]
            );
        }
    }

    // Frozen pre-6C.3 expectations: every flag and percentage byte with representative
    // offline/online/unknown/reserved AC bytes. This checks the whole assembly, not
    // just a new helper, including exact existing issue precedence and sensor fields.
    #[test]
    fn p05_p16_assembly_preserves_predecessor_battery_contract() {
        for ac in [0, 1, 2, 254, 255] {
            for flags in 0..=255 {
                for percent in 0..=255 {
                    let value = snapshot_with_identity(
                        Ok(PowerReading { ac, flags, percent }),
                        Identity::Ready(DeviceReading::default()),
                        Ok(1234),
                    )
                    .unwrap();
                    let absent = flags != 255 && flags & 128 != 0;
                    let valid = flags <= 15;
                    let expected_percent = (!absent && percent <= 100).then_some(Percent(percent));
                    let expected_charge = match (absent, valid, flags & 8 != 0, ac, percent) {
                        (true, _, _, _, _) | (_, false, _, _, _) => ChargeState::Unknown,
                        (_, _, true, _, _) => ChargeState::Charging,
                        (_, _, _, 0, _) => ChargeState::Discharging,
                        (_, _, _, 1, 100) => ChargeState::Full,
                        _ => ChargeState::Unknown,
                    };
                    let expected_status = if absent {
                        BatteryStatus::NoBattery
                    } else if percent <= 100 {
                        BatteryStatus::Available
                    } else {
                        BatteryStatus::Unknown
                    };
                    let expected_issue = if absent {
                        None
                    } else if (101..=254).contains(&percent) {
                        Some("Battery: Windows returned an invalid percentage.")
                    } else if !valid {
                        Some("Battery: charging status is unknown.")
                    } else {
                        None
                    };
                    assert_eq!(value.battery_percent, expected_percent);
                    assert_eq!(value.charge_state, expected_charge);
                    assert_eq!(value.battery_status, expected_status);
                    assert_eq!(value.issues, expected_issue.into_iter().collect::<Vec<_>>());
                    assert_eq!(value.power_source, power_source(ac));
                    assert_eq!(value.source, DataSource::Windows);
                    assert_eq!(value.captured_at_unix_ms, 1234);
                    assert_eq!(
                        (
                            value.cpu_temperature_celsius,
                            value.gpu_temperature_celsius,
                            value.fan_rpm
                        ),
                        (None, None, None)
                    );
                    assert_eq!(
                        serde_json::to_value(value.capabilities).unwrap(),
                        serde_json::json!({"battery":true,"cpuTemperature":false,"gpuTemperature":false,"fanRpm":false,"hardwareControls":false})
                    );
                }
            }
        }
        let failed =
            snapshot_with_identity(Err(5), Identity::Ready(DeviceReading::default()), Ok(1234))
                .unwrap();
        assert_eq!(failed.power_source, PowerSource::Unknown);
        assert_eq!(failed.battery_status, BatteryStatus::Error);
        assert_eq!(failed.battery_percent, None);
        assert_eq!(failed.charge_state, ChargeState::Unknown);
        assert_eq!(failed.source, DataSource::Windows);
        assert_eq!(
            failed.issues,
            ["Battery: GetSystemPowerStatus failed (Windows error 5)."]
        );
    }
}
