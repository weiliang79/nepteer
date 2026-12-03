import { afterEach, expect, test, vi } from "vitest";
import { createAutomaticConsumer } from "./automatic-telemetry";
import type { Interest, AutomaticResult } from "./automatic-bindings";
import type { Snapshot } from "./bindings";

const snapshot: Snapshot = {
  source: "windows",
  capturedAtUnixMs: 1000,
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
  batteryPercent: 50,
  chargeState: "charging",
  powerSource: "online",
  batteryStatus: "available",
  issues: [],
  cpuTemperatureCelsius: null,
  gpuTemperatureCelsius: null,
  fanRpm: null,
};
function deferred<T>() {
  let resolve!: (value: T) => void, reject!: (reason: unknown) => void;
  const promise = new Promise<T>((yes, no) => {
    resolve = yes;
    reject = no;
  });
  return { promise, resolve, reject };
}
const flush = async () => {
  await Promise.resolve();
  await Promise.resolve();
  await Promise.resolve();
};
function harness() {
  let receive!: (event: AutomaticResult) => void;
  let visibility!: () => void;
  let token = 0;
  let nativeVisible = true;
  const stop = vi.fn(),
    stopVisibility = vi.fn();
  const interest = vi.fn(async (request: Interest) => {
    if (request.operation === "open") token++;
    return { lease: `main:${token}`, visible: nativeVisible };
  });
  const listen = vi.fn(
    async (callback: typeof receive): Promise<() => void> => {
      receive = callback;
      return stop;
    },
  );
  const options = {
    presented: true,
    pending: false,
    epoch: null,
    onSnapshot: vi.fn(),
    onFailure: vi.fn(),
    onRestore: vi.fn(),
  };
  const consumer = createAutomaticConsumer({
    native: () => true,
    interest,
    listen,
    visibility: (callback) => {
      visibility = callback;
      return stopVisibility;
    },
  });
  consumer.update(options);
  const event = (changes: Partial<AutomaticResult> = {}) => {
    const update = interest.mock.calls
      .map(([r]) => r)
      .filter((r) => r.operation === "update")
      .at(-1)! as Extract<Interest, { operation: "update" }>;
    return {
      lease: update.lease,
      revision: update.revision,
      generation: "1",
      cycle: "1",
      epoch: null,
      snapshot,
      error: null,
      ...changes,
    };
  };
  return {
    consumer,
    options,
    interest,
    listen,
    stop,
    stopVisibility,
    event,
    receive: (e: AutomaticResult) => receive(e),
    visibility: () => visibility(),
    setVisible: (v: boolean) => {
      nativeVisible = v;
    },
  };
}
afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

test("R25 R29 R36 listener readiness precedes native registration; no renderer acquisition timers", async () => {
  vi.useFakeTimers();
  const h = harness();
  const ready = deferred<() => void>();
  h.listen.mockReturnValueOnce(ready.promise);
  const started = h.consumer.start();
  expect(h.interest).not.toHaveBeenCalled();
  ready.resolve(h.stop);
  await started;
  await flush();
  expect(h.interest.mock.calls.map(([r]) => r.operation)).toEqual([
    "open",
    "update",
  ]);
  await vi.advanceTimersByTimeAsync(60000);
  expect(h.interest).toHaveBeenCalledTimes(2);
  expect(vi.getTimerCount()).toBe(0);
  h.consumer.dispose();
  expect(h.stop).toHaveBeenCalledTimes(1);
  expect(h.stopVisibility).toHaveBeenCalledTimes(1);
  expect(h.interest).toHaveBeenLastCalledWith(
    expect.objectContaining({ operation: "withdraw" }),
  );
});
test("R16 R18 R19 R33 stale automatic event fences use lease revision epoch cycle and generation", async () => {
  const h = harness();
  await h.consumer.start();
  const old = h.event();
  for (const changes of [
    { lease: "main:999" },
    { revision: 0 },
    { epoch: 3 },
    { cycle: "bad" },
    { generation: "bad" },
  ])
    h.receive({ ...old, ...changes });
  expect(h.options.onSnapshot).not.toHaveBeenCalled();
  h.receive(old);
  expect(h.options.onSnapshot).toHaveBeenCalledWith(snapshot);
  h.receive(old);
  h.receive({ ...old, cycle: "2", generation: "0" });
  expect(h.options.onSnapshot).toHaveBeenCalledTimes(1);
  h.consumer.invalidate();
  h.receive({ ...old, cycle: "3" });
  expect(h.options.onSnapshot).toHaveBeenCalledTimes(1);
  h.consumer.update({ ...h.options, pending: false });
  h.receive({ ...old, cycle: "4" });
  expect(h.options.onSnapshot).toHaveBeenCalledTimes(1);
  await flush();
  h.receive(
    h.event({ cycle: "5", snapshot: { ...snapshot, batteryPercent: 51 } }),
  );
  expect(h.options.onSnapshot).toHaveBeenCalledTimes(2);
  expect(h.interest).toHaveBeenLastCalledWith(
    expect.objectContaining({ acknowledged_cycle: "5" }),
  );
  h.consumer.dispose();
});
test("R20 R21 R22 explicit unavailable replaces availability; failure retains previous timestamp; recovery", async () => {
  const h = harness();
  await h.consumer.start();
  h.receive(h.event());
  h.receive(h.event({ cycle: "2", snapshot: null, error: "failed" }));
  expect(h.options.onFailure).toHaveBeenCalledWith(
    "Previous reading — automatic refresh failed.",
  );
  expect(h.options.onSnapshot).toHaveBeenCalledTimes(1);
  for (const [i, status] of (
    ["unknown", "no_battery", "error"] as const
  ).entries()) {
    h.receive(
      h.event({
        cycle: String(i + 3),
        snapshot: {
          ...snapshot,
          capturedAtUnixMs: 1001 + i,
          batteryPercent: null,
          batteryStatus: status,
        },
      }),
    );
    expect(h.options.onSnapshot).toHaveBeenLastCalledWith(
      expect.objectContaining({ batteryPercent: null, batteryStatus: status }),
    );
  }
  h.receive(
    h.event({
      cycle: "6",
      snapshot: { ...snapshot, batteryPercent: 52, capturedAtUnixMs: 2000 },
    }),
  );
  expect(h.options.onSnapshot).toHaveBeenLastCalledWith(
    expect.objectContaining({ batteryPercent: 52, capturedAtUnixMs: 2000 }),
  );
  h.consumer.dispose();
});
test("R27 R28 manual pending blocks automatic events and completion cannot unlock manual", async () => {
  const h = harness();
  await h.consumer.start();
  const event = h.event();
  h.consumer.invalidate();
  h.consumer.update({ ...h.options, pending: true });
  h.receive(event);
  h.receive(h.event({ cycle: "2" }));
  expect(h.options.onSnapshot).not.toHaveBeenCalled();
  await flush();
  expect(h.interest).toHaveBeenLastCalledWith(
    expect.objectContaining({ pending: true }),
  );
  h.consumer.update({ ...h.options, pending: false });
  await flush();
  h.receive(h.event({ cycle: "3" }));
  expect(h.options.onSnapshot).toHaveBeenCalledTimes(1);
  h.consumer.dispose();
});
test("R29 listener resolves after destruction and is removed without registration", async () => {
  const h = harness();
  const ready = deferred<() => void>();
  h.listen.mockReturnValueOnce(ready.promise);
  const start = h.consumer.start();
  h.consumer.dispose();
  ready.resolve(h.stop);
  await start;
  expect(h.stop).toHaveBeenCalledTimes(1);
  expect(h.interest).not.toHaveBeenCalled();
});
test("R37 delayed open response is withdrawn; remount rejects old callback and lease", async () => {
  const h = harness();
  const open = deferred<{ lease: string; visible: boolean }>();
  h.interest.mockReturnValueOnce(open.promise);
  const start = h.consumer.start();
  await flush();
  h.consumer.dispose();
  open.resolve({ lease: "main:1", visible: true });
  await start;
  expect(h.interest).toHaveBeenLastCalledWith({
    operation: "withdraw",
    lease: "main:1",
    revision: 0xffffffff,
  });
  await h.consumer.start();
  const old = h.event();
  h.consumer.dispose();
  h.receive(old);
  expect(h.options.onSnapshot).not.toHaveBeenCalled();
});
test.each(["listener", "registration"])(
  "R36 %s failure disables automatic interest without retry loops",
  async (kind) => {
    const h = harness();
    if (kind === "listener") h.listen.mockRejectedValueOnce("listener failure");
    else h.interest.mockRejectedValueOnce("command denied");
    await h.consumer.start();
    await flush();
    expect(h.options.onFailure).toHaveBeenCalledWith(
      expect.stringContaining("use manual Refresh"),
    );
    const calls = h.interest.mock.calls.length;
    h.consumer.update({ ...h.options, pending: true });
    await flush();
    expect(h.interest).toHaveBeenCalledTimes(calls);
    h.consumer.dispose();
  },
);
test("R37 an obsolete update rejection cannot disable newer manual interest", async () => {
  const h = harness();
  await h.consumer.start();
  await flush();
  const pending = deferred<{ lease: string; visible: boolean }>();
  h.interest.mockReturnValueOnce(pending.promise);
  h.consumer.invalidate();
  h.consumer.update({ ...h.options, pending: false });
  pending.reject("obsolete registration");
  await flush();
  expect(h.options.onFailure).not.toHaveBeenCalled();
  h.receive(h.event());
  expect(h.options.onSnapshot).toHaveBeenCalledTimes(1);
  h.consumer.dispose();
});
test("R09 native visibility acknowledgement controls restore; hidden document rejects delivery", async () => {
  const h = harness();
  h.setVisible(false);
  await h.consumer.start();
  await flush();
  h.setVisible(true);
  h.visibility();
  await flush();
  expect(h.options.onRestore).toHaveBeenCalledTimes(1);
  vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
  h.visibility();
  h.receive(h.event());
  expect(h.options.onSnapshot).not.toHaveBeenCalled();
  expect(h.interest).toHaveBeenLastCalledWith(
    expect.objectContaining({ presented: false }),
  );
  h.consumer.dispose();
});

test("R37 rapid interest changes retain only one update promise and the latest desired state", async () => {
  const h = harness();
  await h.consumer.start();
  await flush();
  const pending = deferred<{ lease: string; visible: boolean }>();
  h.interest.mockReturnValueOnce(pending.promise);
  h.consumer.invalidate();
  const calls = h.interest.mock.calls.length;
  for (let n = 0; n < 20; n++)
    h.consumer.update({ ...h.options, pending: n % 2 === 0 });
  expect(h.interest).toHaveBeenCalledTimes(calls);
  pending.resolve({ lease: "main:1", visible: true });
  await flush();
  await flush();
  expect(h.interest).toHaveBeenCalledTimes(calls + 1);
  expect(h.interest).toHaveBeenLastCalledWith(
    expect.objectContaining({ pending: false }),
  );
  h.consumer.dispose();
});
