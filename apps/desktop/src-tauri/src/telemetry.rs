use serde::{Deserialize, Serialize};

pub(crate) mod automatic;
pub(crate) mod coordinator;
mod windows;
use std::time::{SystemTime, UNIX_EPOCH};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DataSource {
    Mock,
    Windows,
    Unsupported,
}

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ChargeState {
    Charging,
    Discharging,
    Full,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PowerSource {
    Offline,
    Online,
    Unknown,
}

/// Deliberate per-request selection, never persisted or inferred from a read failure.
#[derive(Debug, Default, Clone, Copy, Deserialize, Serialize, TS, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderMode {
    #[default]
    Auto,
    Mock,
}

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BatteryStatus {
    Available,
    Unknown,
    NoBattery,
    Error,
}

pub fn selected_source(mode: ProviderMode, host_is_windows: bool) -> DataSource {
    match (mode, host_is_windows) {
        (ProviderMode::Auto, true) => DataSource::Windows,
        _ => DataSource::Mock,
    }
}

pub(crate) fn provider_for(
    mode: ProviderMode,
    coordinator: std::sync::Arc<coordinator::Coordinator>,
    host_is_windows: bool,
) -> Box<dyn TelemetryProvider> {
    if selected_source(mode, host_is_windows) == DataSource::Windows {
        return Box::new(windows::WindowsProvider(coordinator));
    }
    // Every non-Windows host deliberately uses the development mock provider.
    Box::new(MockProvider)
}

// Private fields prevent construction without validation. Units serialize as numbers.
#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq)]
#[serde(transparent)]
pub struct Percent(u8);
impl Percent {
    fn new(value: u8) -> Result<Self, String> {
        (value <= 100)
            .then_some(Self(value))
            .ok_or_else(|| "percentage exceeds 100".into())
    }
}

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq)]
#[serde(transparent)]
pub struct Celsius(f32);
impl Celsius {
    fn new(value: f32) -> Result<Self, String> {
        (value.is_finite() && (-273.15..=200.0).contains(&value))
            .then_some(Self(value))
            .ok_or_else(|| "invalid temperature".into())
    }
}

#[derive(Debug, Clone, Copy, Serialize, TS, PartialEq)]
#[serde(transparent)]
pub struct Rpm(u32);

#[derive(Debug, Clone, Serialize, TS, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub battery: bool,
    pub cpu_temperature: bool,
    pub gpu_temperature: bool,
    pub fan_rpm: bool,
    pub hardware_controls: bool,
}

#[derive(Debug, Clone, Serialize, TS, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub platform: String,
    pub host_platform: String,
}

#[derive(Debug, Clone, Serialize, TS, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub source: DataSource,
    /// Retrieval time, not the time of a physical sensor measurement.
    #[ts(type = "number")]
    pub captured_at_unix_ms: u64,
    pub device: Device,
    pub capabilities: Capabilities,
    pub battery_percent: Option<Percent>,
    pub charge_state: ChargeState,
    pub power_source: PowerSource,
    pub battery_status: BatteryStatus,
    /// Sanitized, non-identifying diagnostics for partial read failures.
    pub issues: Vec<String>,
    pub cpu_temperature_celsius: Option<Celsius>,
    pub gpu_temperature_celsius: Option<Celsius>,
    pub fan_rpm: Option<Rpm>,
}

pub trait TelemetryProvider: Send + Sync {
    fn snapshot(&self) -> Result<Snapshot, String>;
}

pub struct MockProvider;
impl TelemetryProvider for MockProvider {
    fn snapshot(&self) -> Result<Snapshot, String> {
        Ok(Snapshot {
            source: DataSource::Mock,
            captured_at_unix_ms: timestamp()?,
            device: Device {
                manufacturer: Some("Valve (simulated)".into()),
                model: Some("Steam Deck LCD (simulated)".into()),
                platform: "Windows 11 (simulated)".into(),
                host_platform: std::env::consts::OS.into(),
            },
            capabilities: Capabilities {
                battery: true,
                cpu_temperature: true,
                gpu_temperature: false,
                fan_rpm: true,
                hardware_controls: false,
            },
            battery_percent: Some(Percent::new(78)?),
            charge_state: ChargeState::Discharging,
            power_source: PowerSource::Offline,
            battery_status: BatteryStatus::Available,
            issues: Vec::new(),
            cpu_temperature_celsius: Some(Celsius::new(54.0)?),
            gpu_temperature_celsius: None,
            fan_rpm: Some(Rpm(2800)),
        })
    }
}

fn timestamp() -> Result<u64, String> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "system clock precedes Unix epoch".to_string())?;
    u64::try_from(elapsed.as_millis()).map_err(|_| "timestamp exceeds supported range".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mock_is_stable_explicit_and_capability_aware() {
        let first = MockProvider.snapshot().unwrap();
        let mut second = MockProvider.snapshot().unwrap();
        second.captured_at_unix_ms = first.captured_at_unix_ms;
        assert_eq!(first, second);
        assert_eq!(first.source, DataSource::Mock);
        assert_eq!(first.power_source, PowerSource::Offline);
        assert!(first.captured_at_unix_ms > 0);
        assert_eq!(first.battery_percent, Some(Percent(78)));
        assert_eq!(first.gpu_temperature_celsius, None);
        assert!(!first.capabilities.gpu_temperature);
        assert!(!first.capabilities.hardware_controls);
        let json = serde_json::to_value(first).unwrap();
        assert!(json["gpuTemperatureCelsius"].is_null());
        assert_eq!(json["fanRpm"], 2800);
        assert_eq!(json["source"], "mock");
    }
    #[test]
    fn units_validate_and_preserve_real_zero() {
        assert!(Percent::new(101).is_err());
        assert!(Celsius::new(f32::NAN).is_err());
        assert!(Celsius::new(f32::INFINITY).is_err());
        assert!(Celsius::new(-274.0).is_err());
        assert_eq!(Percent::new(0).unwrap(), Percent(0));
        assert_eq!(serde_json::to_value(Some(Rpm(0))).unwrap(), 0);
    }
    #[test]
    fn selection_is_explicit_on_windows_and_macos() {
        assert_eq!(
            selected_source(ProviderMode::Auto, true),
            DataSource::Windows
        );
        assert_eq!(selected_source(ProviderMode::Mock, true), DataSource::Mock);
        assert_eq!(selected_source(ProviderMode::Auto, false), DataSource::Mock);
        assert_eq!(selected_source(ProviderMode::Mock, false), DataSource::Mock);
        assert_eq!(
            provider_for(
                ProviderMode::Mock,
                std::sync::Arc::new(coordinator::Coordinator::default()),
                cfg!(windows)
            )
            .snapshot()
            .unwrap()
            .source,
            DataSource::Mock
        );
        #[cfg(not(windows))]
        assert_eq!(
            provider_for(
                ProviderMode::Auto,
                std::sync::Arc::new(coordinator::Coordinator::default()),
                false
            )
            .snapshot()
            .unwrap()
            .source,
            DataSource::Mock
        );
    }

    #[test]
    fn p19_snapshot_serialization_is_required_and_additive() {
        let mut snapshot = MockProvider.snapshot().unwrap();
        snapshot.captured_at_unix_ms = 42;
        for (power, wire) in [
            (PowerSource::Offline, "offline"),
            (PowerSource::Online, "online"),
            (PowerSource::Unknown, "unknown"),
        ] {
            snapshot.power_source = power;
            let mut json = serde_json::to_value(&snapshot).unwrap();
            assert_eq!(json.as_object().unwrap().len(), 12);
            assert_eq!(
                json.as_object_mut().unwrap().remove("powerSource"),
                Some(serde_json::json!(wire))
            );
            assert_eq!(
                json,
                serde_json::json!({
                    "source": "mock", "capturedAtUnixMs": 42,
                    "device": {"manufacturer":"Valve (simulated)","model":"Steam Deck LCD (simulated)","platform":"Windows 11 (simulated)","hostPlatform":std::env::consts::OS},
                    "capabilities":{"battery":true,"cpuTemperature":true,"gpuTemperature":false,"fanRpm":true,"hardwareControls":false},
                    "batteryPercent":78,"chargeState":"discharging","batteryStatus":"available","issues":[],
                    "cpuTemperatureCelsius":54.0,"gpuTemperatureCelsius":null,"fanRpm":2800
                })
            );
        }
    }

    fn bindings_text() -> String {
        let mut declarations = vec![
            DataSource::decl(),
            ChargeState::decl(),
            PowerSource::decl(),
            ProviderMode::decl(),
            BatteryStatus::decl(),
            Percent::decl(),
            Celsius::decl(),
            Rpm::decl(),
            Capabilities::decl(),
            Device::decl(),
            Snapshot::decl(),
            crate::quick_access::Status::decl(),
        ];
        declarations.extend(crate::neptune::declarations());
        format!(
            "// Generated from Rust by `pnpm bindings`. Do not edit.\n{}\n",
            declarations
                .iter()
                .map(|s| format!(
                    "export {}",
                    s.lines().map(str::trim_end).collect::<Vec<_>>().join("\n")
                ))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }

    fn bindings_path() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/lib/bindings.ts")
    }

    #[test]
    fn bindings_are_current() {
        assert_eq!(
            std::fs::read_to_string(bindings_path()).expect("bindings must be committed"),
            bindings_text(),
            "Rust DTOs changed; run pnpm bindings locally"
        );
        assert_eq!(
            std::fs::read_to_string(bindings_path().with_file_name("automatic-bindings.ts"))
                .unwrap(),
            super::automatic::bindings_text(),
            "Automatic transport changed; run its separate explicit exporter"
        );
    }

    #[test]
    #[ignore = "explicit generator; run pnpm bindings"]
    fn export_bindings() {
        std::fs::write(bindings_path(), bindings_text()).unwrap();
    }
}
