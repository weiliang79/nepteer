import { afterEach, expect, test, vi } from "vitest";
import { mockIPC, clearMocks } from "@tauri-apps/api/mocks";
import { getTelemetry } from "./telemetry";
import type { Snapshot } from "./bindings";
afterEach(() => {
  clearMocks();
  vi.unstubAllGlobals();
});
test("browser preview reports missing native provider", async () => {
  vi.stubGlobal("isTauri", false);
  await expect(getTelemetry()).rejects.toThrow(
    "Browser preview has no telemetry provider",
  );
});
test("native wrapper invokes exactly the read-only command", async () => {
  vi.stubGlobal("isTauri", true);
  const snapshot: Snapshot = {
    source: "mock",
    capturedAtUnixMs: 42,
    device: {
      manufacturer: "Valve (simulated)",
      model: "Steam Deck LCD (simulated)",
      platform: "Windows 11 (simulated)",
      hostPlatform: "macos",
    },
    capabilities: {
      battery: true,
      cpuTemperature: true,
      gpuTemperature: false,
      fanRpm: true,
      hardwareControls: false,
    },
    batteryPercent: 78,
    chargeState: "discharging",
    powerSource: "offline",
    batteryStatus: "available",
    issues: [],
    cpuTemperatureCelsius: 54,
    gpuTemperatureCelsius: null,
    fanRpm: 2800,
  };
  const handler = vi.fn((command: string) => {
    expect(command).toBe("get_telemetry");
    return snapshot;
  });
  mockIPC(handler);
  await expect(getTelemetry()).resolves.toEqual(snapshot);
  expect(handler).toHaveBeenCalledTimes(1);
  expect(handler).toHaveBeenCalledWith("get_telemetry", {});
  await getTelemetry("mock");
  expect(handler).toHaveBeenLastCalledWith("get_telemetry", { mode: "mock" });
});
