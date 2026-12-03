import { expect, test } from "vitest";
import type { Snapshot } from "./bindings";
import { batteryStateText } from "./battery-presentation";

const snapshot: Snapshot = {
  source: "windows",
  capturedAtUnixMs: 42,
  device: {
    manufacturer: null,
    model: null,
    platform: "Windows",
    hostPlatform: "windows",
  },
  capabilities: {
    battery: true,
    cpuTemperature: false,
    gpuTemperature: false,
    fanRpm: false,
    hardwareControls: false,
  },
  batteryPercent: 95,
  powerSource: "online",
  chargeState: "unknown",
  batteryStatus: "available",
  issues: [],
  cpuTemperatureCelsius: null,
  gpuTemperatureCelsius: null,
  fanRpm: null,
};
test("P23 P24 shared labels preserve independent power and charge observations", () => {
  for (const [powerSource, power] of [
    ["online", "Plugged in"],
    ["offline", "On battery"],
    ["unknown", "Power source unknown"],
  ] as const)
    for (const [chargeState, charge] of [
      ["charging", "Charging"],
      ["discharging", "Discharging"],
      ["full", "Full"],
      ["unknown", "Charging state unknown"],
    ] as const)
      expect(batteryStateText({ ...snapshot, powerSource, chargeState })).toBe(
        `${powerSource === "offline" && (chargeState === "charging" || chargeState === "full") ? "External power disconnected" : power} · ${charge}`,
      );
});
test("P25 absent battery and unavailable readings use literal external power labels", () => {
  for (const [powerSource, power] of [
    ["online", "Plugged in"],
    ["offline", "External power disconnected"],
    ["unknown", "Power source unknown"],
  ] as const) {
    expect(
      batteryStateText({
        ...snapshot,
        powerSource,
        batteryStatus: "no_battery",
        batteryPercent: null,
        chargeState: "charging",
      }),
    ).toBe(`No system battery · ${power}`);
    expect(
      batteryStateText({
        ...snapshot,
        powerSource,
        batteryStatus: "error",
        batteryPercent: null,
      }),
    ).toBe(`Read failed · ${power}`);
    expect(
      batteryStateText({
        ...snapshot,
        powerSource,
        batteryStatus: "unknown",
        batteryPercent: null,
        chargeState: "charging",
      }),
    ).toBe(`${power} · Charging`);
  }
});
