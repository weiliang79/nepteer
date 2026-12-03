import { beforeEach, expect, test, vi } from "vitest";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import App from "./App";
import * as physical from "./lib/physical-shortcut";
vi.mock("./lib/physical-shortcut", async (original) => ({
  ...(await original<typeof import("./lib/physical-shortcut")>()),
  shortcutStatus: vi.fn(),
  onPhysicalShortcut: vi.fn(),
  armShortcut: vi.fn(),
  disarmShortcut: vi.fn(),
}));
const disabledPhysical = {
  generation: 0,
  revision: 1,
  phase: "disarmed" as const,
  remainingMs: 0,
  opened: false,
  source: "windows" as const,
  readerOwner: "none" as const,
  interface: null,
  issue: null,
  navigation: { configured: false, pending: 0, delivering: false, issue: null },
  manualRescanRequired: false,
  lastAttempt: null,
  terminationReason: null,
  workerRunning: false,
  monitorPhase: "stopped" as const,
};
import * as diagnostics from "./lib/neptune";
vi.mock("./lib/neptune", async (original) => ({
  ...(await original<typeof import("./lib/neptune")>()),
  listCandidates: vi.fn(),
  stopMonitoring: vi.fn(),
  onDiagnostics: vi.fn(),
}));
import { showQuickAccess, quickAccessStatus } from "./lib/quick-access";
vi.mock("./lib/quick-access", () => ({
  showQuickAccess: vi.fn(),
  quickAccessStatus: vi.fn(),
}));
import { getTelemetry, temperature } from "./lib/telemetry";
import type { Snapshot } from "./lib/bindings";
vi.mock("./lib/telemetry", async (original) => ({
  ...(await original<typeof import("./lib/telemetry")>()),
  getTelemetry: vi.fn(),
}));
const fixture: Snapshot = {
  source: "mock",
  capturedAtUnixMs: 1700000000000,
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
beforeEach(() => {
  vi.mocked(physical.shortcutStatus)
    .mockReset()
    .mockResolvedValue(disabledPhysical);
  vi.mocked(physical.onPhysicalShortcut)
    .mockReset()
    .mockResolvedValue(() => {});
  vi.mocked(physical.disarmShortcut)
    .mockReset()
    .mockResolvedValue({ ...disabledPhysical, revision: 5 });
  vi.mocked(quickAccessStatus).mockResolvedValue({
    visible: false,
    epoch: 1,
    shortcutAvailable: true,
    shortcutHint: "Ctrl + Alt + Q",
    notice: null,
  });
  vi.mocked(showQuickAccess).mockReset();
  vi.mocked(showQuickAccess).mockResolvedValue({
    visible: true,
    epoch: 1,
    shortcutAvailable: true,
    shortcutHint: "Ctrl + Alt + Q",
    notice: null,
  });
  localStorage.clear();
  vi.mocked(getTelemetry).mockReset();
  vi.mocked(getTelemetry).mockResolvedValue(structuredClone(fixture));
});
test("renders mock readings, unavailable values and refreshes through the IPC wrapper", async () => {
  const user = userEvent.setup();
  render(<App />);
  expect(await screen.findByText("78 %")).toBeInTheDocument();
  expect(screen.getByText("54 °C")).toBeInTheDocument();
  expect(screen.getByText("2,800 RPM")).toBeInTheDocument();
  expect(screen.getAllByText("Unavailable").length).toBeGreaterThan(0);
  expect(
    screen.getByText(/All telemetry readings are fixed samples/),
  ).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Refresh snapshot" }));
  await waitFor(() => expect(getTelemetry).toHaveBeenCalledTimes(2));
});
test("settings persist units and theme; planned pages are explicit", async () => {
  const user = userEvent.setup();
  render(<App />);
  await screen.findByText("78 %");
  await user.click(screen.getByRole("button", { name: /Settings/ }));
  await user.selectOptions(
    screen.getByLabelText("Temperature units"),
    "fahrenheit",
  );
  await user.selectOptions(screen.getByLabelText("Theme"), "light");
  expect(document.documentElement.dataset.theme).toBe("light");
  expect(
    JSON.parse(localStorage.getItem("nepteer.preferences")!),
  ).toMatchObject({
    unit: "fahrenheit",
    theme: "light",
  });
  await user.click(screen.getByRole("button", { name: /Dashboard/ }));
  expect(screen.getByText("129 °F")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Quick Access" }));
  expect(
    screen.getByRole("heading", { name: "A panel within reach." }),
  ).toBeInTheDocument();
});
test("loading and IPC rejection are recoverable", async () => {
  vi.mocked(getTelemetry).mockRejectedValueOnce(new Error("IPC failed"));
  const user = userEvent.setup();
  render(<App />);
  expect(
    screen.getByText("Reading the selected Rust provider…"),
  ).toHaveAttribute("role", "status");
  expect(await screen.findByRole("alert")).toHaveTextContent("IPC failed");
  expect(screen.queryByText("78 %")).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Try again" }));
  expect(await screen.findByText("78 %")).toBeInTheDocument();
});
test("real zero readings remain zero, null and disabled capabilities remain unavailable", async () => {
  vi.mocked(getTelemetry).mockResolvedValue({
    ...fixture,
    batteryPercent: 0,
    fanRpm: 0,
    cpuTemperatureCelsius: 0,
    gpuTemperatureCelsius: 66,
  });
  render(<App />);
  expect(await screen.findByText("0 %")).toBeInTheDocument();
  expect(screen.getByText("0 RPM")).toBeInTheDocument();
  expect(screen.getByText("0 °C")).toBeInTheDocument();
  expect(screen.queryByText("66 °C")).not.toBeInTheDocument();
  expect(temperature(null, "fahrenheit")).toBe("Unavailable");
});
test("corrupt preferences fall back to defaults", async () => {
  localStorage.setItem("nepteer.preferences", "not json");
  render(<App />);
  expect(await screen.findByText("54 °C")).toBeInTheDocument();
});

const liveFixture: Snapshot = {
  ...fixture,
  source: "windows",
  device: {
    manufacturer: "Valve",
    model: "Jupiter",
    platform: "Windows",
    hostPlatform: "windows",
  },
  cpuTemperatureCelsius: null,
  gpuTemperatureCelsius: null,
  fanRpm: null,
  capabilities: {
    ...fixture.capabilities,
    cpuTemperature: false,
    fanRpm: false,
  },
};
test("live Windows source, identity and battery render with unsupported sensors", async () => {
  vi.mocked(getTelemetry).mockResolvedValue(liveFixture);
  render(<App />);
  expect(await screen.findByText("78 %")).toBeInTheDocument();
  expect(screen.getAllByText("LIVE WINDOWS")).toHaveLength(2);
  expect(screen.queryByText("MOCK DATA")).not.toBeInTheDocument();
  expect(screen.getByText("Manufacturer: Valve")).toBeInTheDocument();
  expect(screen.getByRole("heading", { name: "Jupiter" })).toBeInTheDocument();
  expect(screen.getByText(/identification: Unverified/)).toBeInTheDocument();
  for (const label of ["CPU temperature", "GPU temperature", "Fan speed"]) {
    const card = screen.getAllByText(label)[0].closest("article")!;
    expect(within(card).getByText("Unavailable")).toBeInTheDocument();
  }
  expect(
    screen.getByText(/On battery · Discharging · Windows power status/),
  ).toBeInTheDocument();
});
test("Windows errors and unknown identity stay unavailable without mock fallback; refresh reads battery again", async () => {
  const user = userEvent.setup();
  vi.mocked(getTelemetry)
    .mockResolvedValueOnce({
      ...liveFixture,
      batteryPercent: null,
      batteryStatus: "error",
      chargeState: "unknown",
      device: { ...liveFixture.device, model: null, manufacturer: null },
      issues: ["Battery: GetSystemPowerStatus failed (Windows error 5)."],
    })
    .mockResolvedValue(liveFixture);
  render(<App />);
  expect(
    await screen.findByRole("heading", { name: "Unknown model" }),
  ).toBeInTheDocument();
  expect(screen.getByText("Manufacturer: Unknown")).toBeInTheDocument();
  expect(
    screen.getByText(
      /Refresh snapshot reads battery again; device information may remain unavailable for this session/,
    ),
  ).toBeInTheDocument();
  expect(screen.getByText(/GetSystemPowerStatus failed/)).toBeInTheDocument();
  expect(screen.queryByText("78 %")).not.toBeInTheDocument();
  expect(screen.queryByText("MOCK DATA")).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Refresh snapshot" }));
  expect(await screen.findByText("78 %")).toBeInTheDocument();
  expect(getTelemetry).toHaveBeenLastCalledWith("auto");
});
test("a failed refresh clears previous live readings and retry stays in automatic mode", async () => {
  const user = userEvent.setup();
  vi.mocked(getTelemetry)
    .mockResolvedValueOnce(liveFixture)
    .mockRejectedValueOnce(new Error("Request failed"))
    .mockResolvedValue(liveFixture);
  render(<App />);
  await screen.findByText("78 %");
  await user.click(screen.getByRole("button", { name: "Refresh snapshot" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("Request failed");
  expect(screen.queryByText("78 %")).not.toBeInTheDocument();
  expect(screen.queryByText("MOCK DATA")).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Try again" }));
  expect(await screen.findByText("78 %")).toBeInTheDocument();
  expect(getTelemetry).toHaveBeenLastCalledWith("auto");
});
test("mock selection is deliberate and resets on restart without affecting preferences", async () => {
  const user = userEvent.setup();
  vi.mocked(getTelemetry).mockImplementation(async (mode) =>
    mode === "mock" ? fixture : liveFixture,
  );
  const view = render(<App />);
  await screen.findByText("78 %");
  await user.click(screen.getByRole("button", { name: /Settings/ }));
  await user.selectOptions(screen.getByLabelText("Telemetry provider"), "mock");
  await waitFor(() =>
    expect(screen.getByText("Data source: MOCK DATA")).toBeInTheDocument(),
  );
  expect(getTelemetry).toHaveBeenLastCalledWith("mock");
  expect(localStorage.getItem("nepteer.preferences") ?? "").not.toContain(
    "mock",
  );
  view.unmount();
  render(<App />);
  await screen.findByText("78 %");
  expect(getTelemetry).toHaveBeenLastCalledWith("auto");
  expect(screen.getAllByText("LIVE WINDOWS")).toHaveLength(2);
});
test("no battery and unknown percentage are distinct from zero", async () => {
  const user = userEvent.setup();
  vi.mocked(getTelemetry)
    .mockResolvedValueOnce({
      ...liveFixture,
      batteryPercent: null,
      batteryStatus: "no_battery",
      chargeState: "unknown",
    })
    .mockResolvedValueOnce({
      ...liveFixture,
      batteryPercent: null,
      batteryStatus: "unknown",
      chargeState: "unknown",
    });
  render(<App />);
  expect(
    await screen.findByText(/No system battery · External power disconnected/),
  ).toBeInTheDocument();
  expect(screen.queryByText("0 %")).not.toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Refresh snapshot" }));
  expect(await screen.findByText(/Percentage unknown/)).toBeInTheDocument();
  expect(screen.queryByText("0 %")).not.toBeInTheDocument();
});

test("dashboard opens QAM through Rust and reports an activation failure", async () => {
  const user = userEvent.setup();
  render(<App />);
  await screen.findByText("78 %");
  await user.click(screen.getByRole("button", { name: "Open Quick Access" }));
  expect(showQuickAccess).toHaveBeenCalledTimes(1);
  vi.mocked(showQuickAccess).mockRejectedValueOnce(
    new Error("Window activation failed"),
  );
  await user.click(screen.getByRole("button", { name: "Open Quick Access" }));
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "Window activation failed",
  );
});

test("Controller is a practical diagnostics page; leaving stops observation and preserves dashboard", async () => {
  vi.mocked(diagnostics.onDiagnostics).mockResolvedValue(() => {});
  vi.mocked(diagnostics.listCandidates).mockResolvedValue({
    source: "unsupported",
    probe: {
      token: 0,
      revision: 0,
      monitorGeneration: 0,
      outcome: "not_started",
      phase: "preparation",
      cycle: 0,
      remainingMs: 0,
      summary: null,
    },
    discovery: "not_scanned",
    candidates: [],
    discoveryIssue: null,
    monitor: {
      phase: "stopped",
      sessionGeneration: 0,
      candidateId: null,
      opened: false,
      reportCount: 0,
      lastReportLength: null,
      lastReportAtUnixMs: null,
      issue: null,
      buttonDecodingSupported: false,
      report: {
        recognition: "not_observed",
        format: null,
        reportId: null,
        messageType: null,
        framingVerified: false,
        physicalButtonsVerified: false,
        candidateReportCount: 0,
        unsupportedReportCount: 0,
        malformedReportCount: 0,
        lastIssue: null,
      },
      controls: [],
      transitions: [],
    },
  });
  vi.mocked(diagnostics.stopMonitoring).mockResolvedValue(
    await diagnostics.listCandidates(),
  );
  const user = userEvent.setup();
  render(<App />);
  await screen.findByText("78 %");
  await user.click(screen.getByRole("button", { name: /Controller/ }));
  expect(
    await screen.findByRole("region", { name: "Controller diagnostics" }),
  ).toBeInTheDocument();
  expect(
    screen.getByRole("button", { name: "Start Monitoring" }),
  ).toBeDisabled();
  await user.click(screen.getByRole("button", { name: /Dashboard/ }));
  expect(diagnostics.stopMonitoring).toHaveBeenCalled();
  expect(screen.getByText("78 %")).toBeInTheDocument();
  expect(
    screen.getByRole("button", { name: "Open Quick Access" }),
  ).toBeInTheDocument();
});

test("physical shortcut remains app-owned across navigation and minimization; disarm stays available", async () => {
  vi.mocked(physical.shortcutStatus).mockResolvedValue({
    ...disabledPhysical,
    generation: 1,
    revision: 3,
    phase: "armed",
    opened: true,
    remainingMs: 60000,
    readerOwner: "shortcut",
    workerRunning: true,
  });
  const user = userEvent.setup();
  render(<App />);
  await screen.findByText("78 %");
  await screen.findByText(
    /Shortcut armed — navigation disabled · 1 min remaining/,
  );
  await user.click(screen.getByRole("button", { name: "Quick Access" }));
  expect(screen.getByRole("button", { name: "Disarm Shortcut" })).toBeEnabled();
  document.dispatchEvent(new Event("visibilitychange"));
  expect(physical.disarmShortcut).not.toHaveBeenCalled();
  await user.click(screen.getByRole("button", { name: "Disarm Shortcut" }));
  expect(physical.disarmShortcut).toHaveBeenCalledWith(1);
  expect(showQuickAccess).not.toHaveBeenCalled(); // physical status is not a frontend window-visibility cache
});

test("external preference updates change dashboard selections and supported temperature formatting without remount", async () => {
  const { act } = await import("@testing-library/react");
  const { preferenceStore } = await import("./lib/preferences");
  const user = userEvent.setup();
  render(<App />);
  await screen.findByText("78 %");
  act(() => {
    preferenceStore.update("theme", "light");
    preferenceStore.update("unit", "fahrenheit");
  });
  expect(screen.getByText("129 °F")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: /Settings/ }));
  expect(screen.getByLabelText("Theme")).toHaveValue("light");
  expect(screen.getByLabelText("Temperature units")).toHaveValue("fahrenheit");
  await user.selectOptions(screen.getByLabelText("Theme"), "dark");
  expect(preferenceStore.getSnapshot().preferences).toEqual({
    theme: "dark",
    unit: "fahrenheit",
  });
});

test("optional identity appears only on a requested snapshot and preserves voluntary focus", async () => {
  const user = userEvent.setup();
  vi.mocked(getTelemetry)
    .mockResolvedValueOnce({
      ...liveFixture,
      device: { ...liveFixture.device, manufacturer: null, model: null },
      issues: [
        "Device: manufacturer/model unavailable; acquisition may still be in progress.",
      ],
    })
    .mockResolvedValue(liveFixture);
  render(<App />);
  await screen.findByRole("heading", { name: "Unknown model" });
  expect(getTelemetry).toHaveBeenCalledTimes(1);
  const refresh = screen.getByRole("button", { name: "Refresh snapshot" });
  await user.click(refresh);
  expect(
    await screen.findByRole("heading", { name: "Jupiter" }),
  ).toBeInTheDocument();
  expect(getTelemetry).toHaveBeenCalledTimes(2);
  expect(refresh).toHaveFocus();
});

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason: unknown) => void;
  const promise = new Promise<T>((yes, no) => {
    resolve = yes;
    reject = no;
  });
  return { promise, resolve, reject };
}

for (const outcome of ["success", "failure"] as const) {
  test(`provider selection stays available during pending Windows work; late ${outcome} cannot overwrite Mock`, async () => {
    const windows = deferred<Snapshot>();
    const mock = deferred<Snapshot>();
    const user = userEvent.setup();
    vi.mocked(getTelemetry)
      .mockReturnValueOnce(windows.promise)
      .mockReturnValueOnce(mock.promise);
    render(<App />);
    expect(screen.getByRole("button", { name: "Reading…" })).toBeDisabled();
    await user.click(screen.getByRole("button", { name: /Settings/ }));
    const selector = screen.getByLabelText("Telemetry provider");
    expect(selector).toBeEnabled();
    await user.selectOptions(selector, "mock");
    expect(getTelemetry).toHaveBeenLastCalledWith("mock");
    expect(getTelemetry).toHaveBeenCalledTimes(2);
    await act(async () => {
      if (outcome === "success") windows.resolve(liveFixture);
      else windows.reject("Windows worker failed");
    });
    // An old finalizer cannot clear the newer pending request.
    await user.click(screen.getByRole("button", { name: /Dashboard/ }));
    expect(screen.getByRole("button", { name: "Reading…" })).toBeDisabled();
    expect(screen.queryByText("78 %")).not.toBeInTheDocument();
    expect(screen.queryByText("Windows worker failed")).not.toBeInTheDocument();
    await act(async () => mock.resolve({ ...fixture, batteryPercent: 42 }));
    expect(await screen.findByText("42 %")).toBeInTheDocument();
    expect(screen.getAllByText("MOCK DATA")).toHaveLength(2);
    expect(screen.queryByText("Jupiter")).not.toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Refresh snapshot" }),
    ).toBeEnabled();
  });
}

test("late Windows success after Mock delivery cannot replace Mock; returning Auto reports native busy", async () => {
  const windows = deferred<Snapshot>();
  const user = userEvent.setup();
  vi.mocked(getTelemetry)
    .mockReturnValueOnce(windows.promise)
    .mockResolvedValueOnce({ ...fixture, batteryPercent: 42 })
    .mockRejectedValue("Telemetry is busy; try refreshing.");
  render(<App />);
  await user.click(screen.getByRole("button", { name: /Settings/ }));
  await user.selectOptions(screen.getByLabelText("Telemetry provider"), "mock");
  await waitFor(() =>
    expect(screen.getByText("Data source: MOCK DATA")).toBeInTheDocument(),
  );
  await act(async () => windows.resolve(liveFixture));
  expect(screen.getByText("Data source: MOCK DATA")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: /Dashboard/ }));
  expect(screen.getByText("42 %")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: /Settings/ }));
  await user.selectOptions(screen.getByLabelText("Telemetry provider"), "auto");
  await user.click(screen.getByRole("button", { name: /Dashboard/ }));
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "Telemetry is busy; try refreshing.",
  );
  expect(screen.queryByText("42 %")).not.toBeInTheDocument();
  expect(screen.queryByText("78 %")).not.toBeInTheDocument();
});

// Exercise the real automatic consumer/hook through its native transport boundary.
import * as automaticCore from "@tauri-apps/api/core";
import * as automaticEvents from "@tauri-apps/api/event";
import type { Interest, AutomaticResult } from "./lib/automatic-bindings";
vi.mock("@tauri-apps/api/core", () => ({
  isTauri: vi.fn(() => false),
  invoke: vi.fn(),
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));
beforeEach(() => {
  vi.mocked(automaticCore.isTauri).mockReturnValue(false);
});
async function dashboardAutomatic() {
  let receive!: (event: { payload: AutomaticResult }) => void;
  vi.mocked(automaticCore.isTauri).mockReturnValue(true);
  vi.mocked(automaticCore.invoke).mockImplementation(async (command) => {
    expect(command).toBe("telemetry_refresh_interest");
    return { lease: "main:1", visible: true };
  });
  vi.mocked(automaticEvents.listen).mockImplementation(
    async (name, callback) => {
      if (name === "telemetry-refresh") receive = callback as typeof receive;
      return vi.fn();
    },
  );
  vi.mocked(getTelemetry).mockResolvedValue(liveFixture);
  render(<App />);
  await screen.findByText("78 %");
  const current = () =>
    vi
      .mocked(automaticCore.invoke)
      .mock.calls.map(([, args]) => (args as { request: Interest }).request)
      .filter((r) => r.operation === "update")
      .at(-1)! as Extract<Interest, { operation: "update" }>;
  await waitFor(() => expect(current().pending).toBe(false));
  const event = (changes: Partial<AutomaticResult> = {}) => ({
    lease: "main:1",
    revision: current().revision,
    epoch: null,
    generation: "0",
    cycle: "1",
    snapshot: liveFixture,
    error: null,
    ...changes,
  });
  return {
    event,
    send: async (value: AutomaticResult) => {
      await act(async () => receive({ payload: value }));
    },
  };
}
test("R02 R03 R04 R20 R22 R25 R26 R33 Dashboard quiet updates retain controls focus and truthful time", async () => {
  const h = await dashboardAutomatic();
  const refresh = screen.getByRole("button", { name: "Refresh snapshot" });
  refresh.focus();
  await h.send(
    h.event({
      snapshot: {
        ...liveFixture,
        batteryPercent: 79,
        chargeState: "charging",
        capturedAtUnixMs: 1700000010000,
      },
    }),
  );
  expect(screen.getByText("79 %")).toBeInTheDocument();
  expect(
    screen.getByText(
      /External power disconnected · Charging · Windows power status/,
    ),
  ).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Refresh snapshot" })).toBe(
    refresh,
  );
  expect(refresh).toHaveFocus();
  expect(refresh).toBeEnabled();
  expect(
    screen.queryByText("Reading the selected Rust provider…"),
  ).not.toBeInTheDocument();
  const time = screen.getByText(/Windows snapshot.*retrieved/).textContent;
  await h.send(h.event({ cycle: "2", snapshot: null, error: "failed" }));
  expect(
    screen.getByText("Previous reading — automatic refresh failed."),
  ).toBeInTheDocument();
  expect(screen.getByText("79 %")).toBeInTheDocument();
  expect(screen.getByText(/Windows snapshot.*retrieved/).textContent).toBe(
    time,
  );
  await h.send(
    h.event({
      cycle: "3",
      snapshot: {
        ...liveFixture,
        batteryPercent: null,
        batteryStatus: "no_battery",
      },
    }),
  );
  expect(
    screen.getByText(/No system battery · External power disconnected/),
  ).toBeInTheDocument();
  expect(screen.queryByText("79 %")).not.toBeInTheDocument();
  expect(screen.queryByText(/Previous reading/)).not.toBeInTheDocument();
  expect(refresh).toHaveFocus();
  await h.send(
    h.event({ cycle: "4", snapshot: { ...liveFixture, batteryPercent: 80 } }),
  );
  expect(screen.getByText("80 %")).toBeInTheDocument();
  expect(screen.queryByText(/Previous reading/)).not.toBeInTheDocument();
  expect(getTelemetry).toHaveBeenCalledTimes(1);
});
test("R08 R13 R16 R18 Dashboard manual and provider actions synchronously supersede automatic delivery", async () => {
  const h = await dashboardAutomatic();
  const old = h.event();
  const manual = deferred<Snapshot>();
  vi.mocked(getTelemetry).mockReturnValueOnce(manual.promise);
  const user = userEvent.setup();
  await user.click(screen.getByRole("button", { name: "Refresh snapshot" }));
  await h.send(old);
  expect(screen.queryByText("78 %")).not.toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Reading…" })).toBeDisabled();
  await act(async () => manual.resolve({ ...liveFixture, batteryPercent: 81 }));
  await h.send({ ...old, cycle: "2" });
  expect(screen.getByText("81 %")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: /Settings/ }));
  await user.selectOptions(screen.getByLabelText("Telemetry provider"), "mock");
  await h.send({ ...old, cycle: "3" });
  expect(screen.queryByText("81 %")).not.toBeInTheDocument();
  expect(
    vi
      .mocked(automaticCore.invoke)
      .mock.calls.some(
        ([, args]) =>
          (args as { request: Interest }).request.operation === "update" &&
          !(args as { request: Extract<Interest, { operation: "update" }> })
            .request.presented,
      ),
  ).toBe(true);
});

test("P23 P26 P27 P28 P29 Dashboard power source follows whole automatic snapshots and original time", async () => {
  const h = await dashboardAutomatic();
  const refresh = screen.getByRole("button", { name: "Refresh snapshot" });
  refresh.focus();
  expect(screen.getByText(/On battery · Discharging/)).toBeInTheDocument();
  const initialTime = screen.getByText(
    /Windows snapshot.*retrieved/,
  ).textContent;
  // Until an actual event completes, the old reading and time remain visible.
  expect(screen.getByText("78 %")).toBeInTheDocument();
  expect(screen.getByText(/Windows snapshot.*retrieved/).textContent).toBe(
    initialTime,
  );
  await h.send(
    h.event({
      snapshot: {
        ...liveFixture,
        batteryPercent: 95,
        powerSource: "online",
        chargeState: "unknown",
        capturedAtUnixMs: 1700000010000,
      },
    }),
  );
  expect(screen.getByText("95 %")).toBeInTheDocument();
  expect(
    screen.getByText(
      "Plugged in · Charging state unknown · Windows power status",
    ),
  ).toBeInTheDocument();
  const acceptedTime = screen.getByText(
    /Windows snapshot.*retrieved/,
  ).textContent;
  await h.send(h.event({ cycle: "2", snapshot: null, error: "failed" }));
  expect(screen.getByText(/Previous reading/)).toBeInTheDocument();
  expect(
    screen.getByText(/Plugged in · Charging state unknown/),
  ).toBeInTheDocument();
  expect(screen.getByText(/Windows snapshot.*retrieved/).textContent).toBe(
    acceptedTime,
  );
  await h.send(
    h.event({
      cycle: "3",
      snapshot: {
        ...liveFixture,
        powerSource: "unknown",
        chargeState: "charging",
      },
    }),
  );
  expect(
    screen.getByText("Power source unknown · Charging · Windows power status"),
  ).toBeInTheDocument();
  expect(screen.queryByText(/Plugged in/)).not.toBeInTheDocument();
  expect(screen.queryByText(/Previous reading/)).not.toBeInTheDocument();
  expect(refresh).toHaveFocus();
  expect(getTelemetry).toHaveBeenCalledTimes(1);
});

test("P30 P31 newer manual and Mock power source reject obsolete automatic data", async () => {
  const h = await dashboardAutomatic();
  const old = h.event({ snapshot: { ...liveFixture, powerSource: "online" } });
  const manual = deferred<Snapshot>();
  vi.mocked(getTelemetry).mockReturnValueOnce(manual.promise);
  const user = userEvent.setup();
  await user.click(screen.getByRole("button", { name: "Refresh snapshot" }));
  await act(async () =>
    manual.resolve({
      ...liveFixture,
      batteryPercent: 81,
      powerSource: "unknown",
    }),
  );
  await h.send(old);
  expect(
    screen.getByText(/Power source unknown · Discharging/),
  ).toBeInTheDocument();
  expect(screen.getByText("81 %")).toBeInTheDocument();
  vi.mocked(getTelemetry).mockResolvedValue(fixture);
  await user.click(screen.getByRole("button", { name: /Settings/ }));
  await user.selectOptions(screen.getByLabelText("Telemetry provider"), "mock");
  await user.click(screen.getByRole("button", { name: /Dashboard/ }));
  expect(await screen.findByText("78 %")).toBeInTheDocument();
  await h.send({ ...old, cycle: "2" });
  expect(
    screen.getByText("On battery · Discharging · Mock sample"),
  ).toBeInTheDocument();
  expect(screen.queryByText(/Plugged in/)).not.toBeInTheDocument();
});

test.each([
  ["online", "unknown", "available", 95, "Plugged in · Charging state unknown"],
  ["offline", "discharging", "available", 72, "On battery · Discharging"],
  ["unknown", "charging", "available", 70, "Power source unknown · Charging"],
  ["online", "charging", "unknown", null, "Plugged in · Charging"],
  ["online", "unknown", "no_battery", null, "No system battery · Plugged in"],
  [
    "offline",
    "unknown",
    "no_battery",
    null,
    "No system battery · External power disconnected",
  ],
  ["unknown", "unknown", "error", null, "Read failed · Power source unknown"],
] as const)(
  "P23 P24 P25 presentation %s / %s / %s",
  async (powerSource, chargeState, batteryStatus, batteryPercent, text) => {
    vi.mocked(getTelemetry).mockResolvedValueOnce({
      ...liveFixture,
      powerSource,
      chargeState,
      batteryStatus,
      batteryPercent,
    });
    render(<App />);
    const detail =
      batteryStatus === "unknown"
        ? "Percentage unknown"
        : "Windows power status";
    expect(await screen.findByText(`${text} · ${detail}`)).toBeInTheDocument();
    if (batteryPercent === null) {
      expect(screen.queryByText("0 %")).not.toBeInTheDocument();
      expect(screen.getAllByText("Unavailable").length).toBeGreaterThan(0);
    } else expect(screen.getByText(`${batteryPercent} %`)).toBeInTheDocument();
  },
);
