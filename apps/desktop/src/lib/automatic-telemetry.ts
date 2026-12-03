import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import type { Snapshot } from "./bindings";
import type {
  Interest,
  Acknowledgement,
  AutomaticResult,
} from "./automatic-bindings";

const unavailable =
  "Automatic battery refresh unavailable; use manual Refresh.";
type Options = {
  presented: boolean;
  pending: boolean;
  epoch: number | null;
  onSnapshot: (snapshot: Snapshot) => void;
  onFailure: (message: string) => void;
  onRestore?: () => void;
};
type Environment = {
  native: () => boolean;
  interest: (request: Interest) => Promise<Acknowledgement>;
  listen: (callback: (event: AutomaticResult) => void) => Promise<UnlistenFn>;
  visibility: (callback: () => void, failed: () => void) => () => void;
};
const environment: Environment = {
  native: isTauri,
  interest: (request) => invoke("telemetry_refresh_interest", { request }),
  listen: (callback) =>
    listen<AutomaticResult>("telemetry-refresh", (event) =>
      callback(event.payload),
    ),
  visibility: (callback, failed) => {
    document.addEventListener("visibilitychange", callback);
    // Existing native events, with no window-management or emission permission.
    let disposed = false;
    const stops: UnlistenFn[] = [];
    for (const event of ["tauri://resize", "tauri://focus"]) {
      void listen(event, callback)
        .then((stop) => {
          if (disposed) stop();
          else stops.push(stop);
        })
        .catch(() => {
          if (!disposed) failed();
        });
    }
    return () => {
      disposed = true;
      document.removeEventListener("visibilitychange", callback);
      stops.forEach((stop) => stop());
    };
  },
};

// One controller per mounted consumer. There are no renderer acquisition timers.
export function createAutomaticConsumer(env: Environment = environment) {
  let options: Options;
  let lease: string | null = null;
  let revision = 0;
  let lifetime = 0;
  let active = false;
  let failed = false;
  let stop: UnlistenFn | undefined;
  let stopVisibility: (() => void) | undefined;
  let lastCycle = 0n;
  let lastGeneration = 0n;
  let nativeVisible: boolean | undefined;
  let sending = false;
  let dirty = false;
  let restorePending = false;
  const nextRevision = () => {
    if (revision === 0xffffffff) {
      failed = true;
      options.onFailure(unavailable);
      return false;
    }
    revision += 1;
    return true;
  };
  const request = (): Interest => ({
    operation: "update",
    lease: lease!,
    revision,
    presented: options.presented && document.visibilityState !== "hidden",
    pending: options.pending,
    epoch: options.epoch,
    acknowledged_cycle: null,
  });
  const fail = (current: number) => {
    if (!active || current !== lifetime || failed) return;
    failed = true;
    options.onFailure(unavailable);
    stop?.();
    stop = undefined;
    stopVisibility?.();
    stopVisibility = undefined;
    if (lease && nextRevision())
      void env
        .interest({ operation: "withdraw", lease, revision })
        .catch(() => {});
  };
  const send = (restore = false) => {
    if (!active || failed || !lease) return;
    if (sending) {
      dirty = true;
      restorePending ||= restore;
      return;
    }
    sending = true;
    const current = lifetime;
    const sentRevision = revision;
    void env
      .interest(request())
      .then((ack) => {
        if (!active || failed || current !== lifetime) return;
        if (!ack.visible) nativeVisible = false;
        if (sentRevision !== revision) return;
        const before = nativeVisible;
        nativeVisible = ack.visible && document.visibilityState !== "hidden";
        if (
          restore &&
          before === false &&
          ack.visible &&
          options.presented &&
          !options.pending
        )
          options.onRestore?.();
      })
      .catch(() => {
        if (sentRevision === revision) fail(current);
      })
      .finally(() => {
        if (current !== lifetime) return;
        sending = false;
        if (dirty) {
          const restoreNext = restorePending;
          dirty = false;
          restorePending = false;
          send(restoreNext);
        }
      });
  };
  return {
    update(next: Options) {
      const changed =
        !options ||
        options.presented !== next.presented ||
        options.pending !== next.pending ||
        options.epoch !== next.epoch;
      options = next;
      if (changed && nextRevision()) send();
    },
    invalidate() {
      // Synchronous renderer fence precedes React updates and native command delivery.
      if (nextRevision()) {
        options = { ...options, pending: true };
        send();
      }
    },
    async start() {
      if (!env.native()) return;
      const current = ++lifetime;
      active = true;
      failed = false;
      lease = null;
      nativeVisible = undefined;
      sending = false;
      dirty = false;
      restorePending = false;
      try {
        const unlisten = await env.listen((event) => {
          if (
            !active ||
            failed ||
            current !== lifetime ||
            event.lease !== lease ||
            event.revision !== revision ||
            event.epoch !== options.epoch ||
            !options.presented ||
            options.pending ||
            document.visibilityState === "hidden"
          )
            return;
          if (!/^\d+$/.test(event.cycle) || !/^\d+$/.test(event.generation))
            return;
          const cycle = BigInt(event.cycle),
            generation = BigInt(event.generation);
          if (cycle <= lastCycle || generation < lastGeneration) return;
          lastCycle = cycle;
          lastGeneration = generation;
          void env
            .interest({
              ...request(),
              acknowledged_cycle: event.cycle,
            } as Interest)
            .catch(() => {
              if (event.revision === revision) fail(current);
            });
          if (event.snapshot?.source === "windows")
            options.onSnapshot(event.snapshot);
          else if (event.error)
            options.onFailure("Previous reading — automatic refresh failed.");
        });
        if (!active || current !== lifetime) {
          unlisten();
          return;
        }
        stop = unlisten;
        const ack = await env.interest({ operation: "open" });
        if (!active || current !== lifetime) {
          void env
            .interest({
              operation: "withdraw",
              lease: ack.lease,
              revision: 0xffffffff,
            })
            .catch(() => {});
          return;
        }
        lease = ack.lease;
        nativeVisible = ack.visible;
        send(); // listener is ready before any active interest is published
        stopVisibility = env.visibility(
          () => {
            if (document.visibilityState === "hidden") nativeVisible = false;
            if (nextRevision()) send(true);
          },
          () => fail(current),
        );
      } catch {
        fail(current);
      }
    },
    dispose() {
      active = false;
      ++lifetime;
      stop?.();
      stop = undefined;
      stopVisibility?.();
      stopVisibility = undefined;
      if (lease && nextRevision())
        void env
          .interest({ operation: "withdraw", lease, revision })
          .catch(() => {});
      lease = null;
    },
  };
}

export function useAutomaticTelemetry(options: Options) {
  const [consumer] = useState(() => createAutomaticConsumer());
  useEffect(() => {
    consumer.update(options);
  });
  useEffect(() => {
    void consumer.start();
    return () => consumer.dispose();
  }, [consumer]);
  return consumer;
}
