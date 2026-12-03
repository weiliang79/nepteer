import { useCallback, useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { getTelemetry } from "@/lib/telemetry";
import type { Snapshot, Status, NavigationAction } from "@/lib/bindings";
import {
  hideQuickAccess,
  quickAccessStatus,
  onQuickAccessChange,
  onProviderChange,
  onQamNavigation,
  claimQamNavigation,
  completeQamNavigation,
} from "@/lib/quick-access";
import { preferenceStore, usePreferences } from "@/lib/preferences";
import { version } from "@/lib/app-info";
import { useAutomaticTelemetry } from "@/lib/automatic-telemetry";
const items = {
  Performance:
    "Power profiles and sensor controls are planned. No TDP, clocks or fan settings can be changed here.",
  Controller:
    "Desktop-only controller navigation can be enabled when arming in the main dashboard for the reviewed X360 configuration. This panel cannot manage HID readers or remap controllers.",
  Display:
    "Display controls are planned. This preview does not change resolution, refresh rate or fullscreen modes.",
  Settings:
    "Choose the shared theme and temperature units. The telemetry provider is managed in the main dashboard.",
};
export default function QuickAccess() {
  const { preferences, updatePreference, storageError, syncError } =
    usePreferences();
  const focusDiagnostics =
    import.meta.env.VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS === "true";
  const cancelDiagnosticDelay = useRef<(() => void) | null>(null);
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const telemetryError = useRef<string | null>(null);
  const [hint, setHint] = useState("Open from dashboard");
  const [notice, setNotice] = useState<string | null>(null);
  const [section, setSection] = useState<keyof typeof items | null>(null);
  const [visibility, setVisibility] = useState({ visible: false, epoch: 0 });
  const [automaticError, setAutomaticError] = useState<string | null>(null);
  const automatic = useAutomaticTelemetry({
    presented: visibility.visible,
    pending: loading && visibility.visible,
    epoch: visibility.epoch,
    onSnapshot: (value) => {
      setSnapshot(value);
      const previousError = telemetryError.current;
      setError((current) => (current === previousError ? null : current));
      telemetryError.current = null;
      setAutomaticError(null);
    },
    onFailure: setAutomaticError,
  });
  const close = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLElement>(null);
  const sequence = useRef(0);
  const nativeStatus = useRef<Status | null>(null);
  const navBusy = useRef(false);
  const pendingNavigation = useRef<
    import("@/lib/bindings").NavigationEvent | null
  >(null);
  const lastNavigation = useRef<
    import("@/lib/bindings").NavigationRequest | null
  >(null);
  const activeNavigation = useRef<{ hide: boolean } | null>(null);
  const sectionRef = useRef<keyof typeof items | null>(null);
  const refreshInFlight = useRef(false);
  function changeSection(value: keyof typeof items | null) {
    const active = document.activeElement;
    if (
      sectionRef.current === "Settings" &&
      value !== "Settings" &&
      active instanceof HTMLElement &&
      active.closest("#qam-section-settings")
    ) {
      panel.current
        ?.querySelector<HTMLButtonElement>('[data-qam-control="settings"]')
        ?.focus();
    }
    sectionRef.current = value;
    setSection(value);
  }
  function controls() {
    return Array.from(
      panel.current?.querySelectorAll<HTMLButtonElement>(
        "button[data-qam-control]",
      ) ?? [],
    ).filter((button) => {
      if (!button.isConnected) return false;
      // Inspect only on explicit navigation, never poll or restore focus on updates.
      for (
        let node: HTMLElement | null = button;
        node;
        node = node.parentElement
      ) {
        if (
          node.hidden ||
          node.hasAttribute("inert") ||
          node.getAttribute("aria-hidden") === "true"
        )
          return false;
        const style = getComputedStyle(node);
        if (
          style.display === "none" ||
          style.visibility === "hidden" ||
          style.visibility === "collapse"
        )
          return false;
        if (node === panel.current) break;
      }
      return true;
    });
  }
  function available(button: HTMLButtonElement) {
    return (
      !button.matches(":disabled") &&
      button.getAttribute("aria-disabled") !== "true"
    );
  }
  function navigate(action: NavigationAction) {
    if (action === "left" || action === "right") return;
    const buttons = controls();
    const fallback = buttons.find(available);
    if (action === "back") {
      const current = sectionRef.current;
      if (current) {
        changeSection(null);
        const owner = buttons.find(
          (button) => button.dataset.section === current && available(button),
        );
        (owner ?? fallback)?.focus();
      } else void hide();
      return;
    }
    const index = buttons.findIndex(
      (button) => button === document.activeElement,
    );
    // Recover only on explicit navigation in a natively validated visible/focused QAM.
    // Missing or hidden focus must never turn A into an activation of an unknown target.
    if (index < 0) {
      fallback?.focus();
      return;
    }
    if (action === "previous" || action === "next") {
      const step = action === "next" ? 1 : -1;
      for (let offset = 1; offset <= buttons.length; offset++) {
        const target =
          buttons[(index + offset * step + buttons.length) % buttons.length];
        if (available(target)) {
          target.focus();
          break;
        }
      }
    } else if (action === "activate" && available(buttons[index])) {
      buttons[index].click();
    }
  }
  const navigateRef = useRef(navigate);
  useEffect(() => {
    navigateRef.current = navigate;
  });
  const alive = useRef(true);
  const refresh = useCallback(
    async (slowDiagnostic = false) => {
      automatic.invalidate();
      setAutomaticError(null);
      refreshInFlight.current = true;
      const request = ++sequence.current;
      if (focusDiagnostics) {
        cancelDiagnosticDelay.current?.();
        cancelDiagnosticDelay.current = null;
      }
      setLoading(true);
      telemetryError.current = null;
      setError(null);
      setSnapshot(null);
      try {
        let value: Snapshot;
        if (
          import.meta.env.VITE_ENABLE_QAM_FOCUS_DIAGNOSTICS === "true" &&
          slowDiagnostic
        ) {
          // Attach both handlers immediately: an early read error must wait for the delay,
          // without becoming an unhandled rejection while the test-only module loads.
          const reading = getTelemetry().then(
            (value) => ({ ok: true as const, value }),
            (reason: unknown) => ({ ok: false as const, reason }),
          );
          const { createDiagnosticDelay } =
            await import("@/lib/qam-focus-diagnostics");
          if (!alive.current || request !== sequence.current) return;
          const delay = createDiagnosticDelay();
          cancelDiagnosticDelay.current = delay.cancel;
          const [result] = await Promise.all([reading, delay.promise]);
          if (!result.ok) throw result.reason;
          value = result.value;
        } else {
          value = await getTelemetry();
        }
        if (alive.current && request === sequence.current) setSnapshot(value);
      } catch (reason) {
        if (alive.current && request === sequence.current) {
          telemetryError.current = String(reason);
          setError(telemetryError.current);
        }
      } finally {
        if (alive.current && request === sequence.current) {
          if (focusDiagnostics) {
            cancelDiagnosticDelay.current?.();
            cancelDiagnosticDelay.current = null;
          }
          refreshInFlight.current = false;
          setLoading(false);
        }
      }
    },
    [focusDiagnostics, automatic],
  );
  async function hide() {
    if (activeNavigation.current) {
      activeNavigation.current.hide = true;
      return;
    }
    try {
      await hideQuickAccess();
    } catch (reason) {
      setError(`Could not hide Quick Access: ${String(reason)}`);
    }
  }
  useEffect(() => {
    alive.current = true;
    sequence.current += 1;
    let disposed = false;
    const stops: Array<() => void> = [];
    const reloadPreferences = () => preferenceStore.reload();
    const opened = () => {
      reloadPreferences();
      if (!window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches) {
        panel.current?.animate?.(
          [
            { opacity: 0.6, transform: "translateX(6px)" },
            { opacity: 1, transform: "translateX(0)" },
          ],
          { duration: 140, easing: "ease-out" },
        );
      }
      close.current?.focus();
      void refresh();
    };
    const acceptStatus = (status: Status) => {
      const before = nativeStatus.current;
      if (before && status.epoch < before.epoch) return;
      nativeStatus.current = status;
      setVisibility({ visible: status.visible, epoch: status.epoch });
      setHint(status.shortcutHint);
      setNotice(status.notice);
      if (status.visible && (!before?.visible || before.epoch !== status.epoch))
        opened();
      if (!status.visible) {
        automatic.invalidate();
        sequence.current += 1;
        if (focusDiagnostics) {
          cancelDiagnosticDelay.current?.();
          cancelDiagnosticDelay.current = null;
        }
      }
    };
    // All navigation is revalidated by native claim, not by a React visibility flag.
    const navigation = async (
      event: import("@/lib/bindings").NavigationEvent,
    ): Promise<void> => {
      if (disposed) return;
      const last = lastNavigation.current;
      if (
        last &&
        (event.request.generation < last.generation ||
          (event.request.generation === last.generation &&
            event.request.sequence <= last.sequence))
      )
        return;
      if (navBusy.current) {
        const pending = pendingNavigation.current?.request;
        if (
          !pending ||
          event.request.generation > pending.generation ||
          (event.request.generation === pending.generation &&
            event.request.sequence > pending.sequence)
        )
          pendingNavigation.current = event;
        return;
      }
      lastNavigation.current = event.request;
      navBusy.current = true;
      let lease: { hide: boolean } | null = null;
      const started = performance.now();
      try {
        // Resynchronize native status if an open notification was delayed or the webview just mounted.
        acceptStatus(await quickAccessStatus());
        if (
          disposed ||
          !nativeStatus.current?.visible ||
          nativeStatus.current.epoch !== event.request.epoch
        )
          return;
        const claim = await claimQamNavigation(event.request);
        if (
          !claim ||
          disposed ||
          claim.event.request.generation !== event.request.generation ||
          claim.event.request.sequence !== event.request.sequence ||
          claim.event.request.epoch !== nativeStatus.current?.epoch ||
          !nativeStatus.current.visible ||
          document.visibilityState === "hidden" ||
          !document.hasFocus() ||
          performance.now() - started >= claim.validForMs
        )
          return;
        lease = { hide: false };
        activeNavigation.current = lease;
        navigateRef.current(claim.event.action);
      } catch {
        if (!disposed)
          setError(
            "Controller navigation unavailable. Use keyboard/touch, then Disarm and rearm manually.",
          );
      } finally {
        activeNavigation.current = null;
        // Native still permits only one claimed delivery. Do not hold the client guard
        // across the completion response: the next native offer may arrive before it.
        navBusy.current = false;
        const pending = pendingNavigation.current;
        pendingNavigation.current = null;
        const completion = completeQamNavigation(
          event.request,
          lease?.hide ?? false,
        );
        if (pending) void navigation(pending);
        // Complete even after a lost claim response/unmount: release any granted native lease.
        try {
          await completion;
        } catch {
          if (!disposed)
            setError(
              "Navigation completion unavailable; reader cleanup may remain pending. Do not assume Disarm completed.",
            );
        }
      }
    };
    void (async () => {
      for (const subscribe of [
        () =>
          onQuickAccessChange((status) => {
            if (!disposed) acceptStatus(status);
          }),
        () =>
          onProviderChange(() => {
            automatic.invalidate();
            void quickAccessStatus()
              .then((status) => {
                if (!disposed) {
                  acceptStatus(status);
                  if (status.visible) {
                    reloadPreferences();
                    void refresh();
                  }
                }
              })
              .catch((reason) => {
                if (!disposed) setError(String(reason));
              });
          }),
        () =>
          onQamNavigation((event) => {
            void navigation(event);
          }),
      ]) {
        const stop = await subscribe();
        if (disposed) {
          stop();
          return;
        }
        stops.push(stop);
      }
      const status = await quickAccessStatus();
      if (!disposed) acceptStatus(status);
    })().catch((reason) => {
      if (!disposed) setError(String(reason));
    });
    reloadPreferences();
    const keyboard = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        void hide();
      }
      if (event.key === "Tab") {
        // Busy aria-disabled Refresh stays in the keyboard order.
        const buttons = controls().filter(
          (button) => !button.matches(":disabled"),
        );
        if (!buttons?.length) return;
        const first = buttons[0],
          last = buttons[buttons.length - 1];
        if (event.shiftKey && document.activeElement === first) {
          event.preventDefault();
          last.focus();
        } else if (!event.shiftKey && document.activeElement === last) {
          event.preventDefault();
          first.focus();
        }
      }
    };
    document.addEventListener("keydown", keyboard);
    return () => {
      disposed = true;
      alive.current = false;
      if (focusDiagnostics) {
        cancelDiagnosticDelay.current?.();
        cancelDiagnosticDelay.current = null;
      }
      stops.forEach((stop) => stop());
      document.removeEventListener("keydown", keyboard);
    };
    // Native openings own foreground refresh. Renderer interest cannot establish
    // automatic eligibility without current native visibility and epoch.
  }, [focusDiagnostics, refresh, automatic]);
  const source =
    snapshot?.source === "windows"
      ? "LIVE WINDOWS"
      : snapshot?.source === "mock"
        ? "MOCK DATA"
        : loading
          ? "READING PROVIDER"
          : "SOURCE UNAVAILABLE";
  return (
    <main
      className="qam-panel"
      ref={panel}
      role="dialog"
      aria-modal="false"
      aria-labelledby="qam-title"
    >
      <header className="qam-header">
        <div className="brand-mark" aria-hidden="true">
          N
        </div>
        <div>
          <p className="eyebrow">NEPTEER</p>
          <h1 id="qam-title">Quick Access</h1>
        </div>
        <Button
          ref={close}
          data-qam-control="close"
          variant="ghost"
          onClick={() => void hide()}
          aria-label="Close Quick Access"
        >
          ✕
        </Button>
      </header>
      <aside
        className="qam-input-help"
        aria-label="Quick Access input guidance"
      >
        <strong>Controller navigation: desktop only</strong>
        <p>Games and other tools may still receive the same buttons.</p>
        <p>
          When enabled: ↑/↓ move · A select · B back/close. Left/Right: no
          action. Tap or click any control.
        </p>
      </aside>
      <section className="qam-battery" aria-label="Battery status">
        <span className="source-pill">{source}</span>
        <p className="eyebrow">BATTERY</p>
        <p className="qam-reading">
          {snapshot?.batteryPercent != null && snapshot.capabilities.battery
            ? `${snapshot.batteryPercent} %`
            : "Unavailable"}
        </p>
        <p className="muted">
          {snapshot?.batteryStatus === "no_battery"
            ? "No system battery"
            : snapshot
              ? `${snapshot.chargeState} · ${snapshot.batteryStatus === "error" ? "Read failed" : snapshot.batteryStatus === "unknown" ? "Percentage unknown" : "Read only"}`
              : "Open the panel or refresh to read telemetry."}
        </p>
        {snapshot?.source === "mock" && (
          <p className="muted">
            Fixed development samples · No live hardware readings
          </p>
        )}
      </section>
      {loading && <p role="status">Reading battery information…</p>}
      {automaticError && (
        <p className="qam-error">
          {snapshot
            ? automaticError
            : automaticError.replace("Previous reading — ", "")}
        </p>
      )}
      {error && (
        <div className="qam-error" role="alert">
          {error}
        </div>
      )}
      {snapshot?.issues.map((issue, index) => (
        <p className="qam-error" key={index}>
          {issue}
        </p>
      ))}
      <Button
        data-qam-control="refresh"
        variant="outline"
        onClick={() => {
          // DOM clicks, keyboard activation and controller A share this synchronous gate.
          if (!refreshInFlight.current) void refresh();
        }}
        aria-disabled={loading}
        aria-busy={loading}
      >
        Refresh battery
      </Button>
      {focusDiagnostics && (
        <div className="flex flex-wrap items-center gap-2">
          <span className="eyebrow">TEST BUILD ONLY</span>
          <Button
            data-qam-control="slow-refresh"
            variant="outline"
            aria-disabled={loading}
            aria-busy={loading}
            onClick={() => {
              if (!refreshInFlight.current) void refresh(true);
            }}
          >
            Test Slow Refresh (5s)
          </Button>
        </div>
      )}
      <nav className="qam-navigation" aria-label="Quick Access sections">
        {Object.entries(items).map(([name, text]) => (
          <div key={name}>
            <Button
              variant="ghost"
              data-section={name}
              data-qam-control={name.toLowerCase()}
              aria-controls={
                section === name
                  ? `qam-section-${name.toLowerCase()}`
                  : undefined
              }
              aria-expanded={section === name}
              onClick={() =>
                changeSection(
                  sectionRef.current === name
                    ? null
                    : (name as keyof typeof items),
                )
              }
            >
              {name}
              <span className="planned-tag">
                {name === "Settings" ? "Preferences" : "Planned"}
              </span>
              <span className="qam-section-indicator" aria-hidden="true">
                {section === name ? "−" : "+"}
              </span>
            </Button>
            {section === name && name === "Settings" ? (
              <section
                id="qam-section-settings"
                className="qam-settings qam-section-content"
                aria-label="Appearance & preferences"
              >
                <p className="muted">Appearance & preferences</p>
                {(
                  [
                    [
                      "theme",
                      "Theme",
                      [
                        ["dark", "Dark"],
                        ["light", "Light"],
                      ],
                    ],
                    [
                      "unit",
                      "Temperature units",
                      [
                        ["celsius", "Celsius (°C)"],
                        ["fahrenheit", "Fahrenheit (°F)"],
                      ],
                    ],
                  ] as const
                ).map(([field, label, options]) => (
                  <div role="group" aria-label={label} key={field}>
                    <h2>{label}</h2>
                    <div className="qam-preference-options">
                      {options.map(([value, text]) => (
                        <Button
                          key={value}
                          variant="outline"
                          data-qam-control={value}
                          aria-pressed={preferences[field] === value}
                          onClick={() => {
                            if (
                              field === "theme" &&
                              (value === "dark" || value === "light")
                            )
                              updatePreference("theme", value);
                            if (
                              field === "unit" &&
                              (value === "celsius" || value === "fahrenheit")
                            )
                              updatePreference("unit", value);
                          }}
                        >
                          <span aria-hidden="true">
                            {preferences[field] === value ? "✓" : "○"}
                          </span>{" "}
                          {text}
                        </Button>
                      ))}
                    </div>
                  </div>
                ))}
              </section>
            ) : (
              section === name && (
                <p
                  id={`qam-section-${name.toLowerCase()}`}
                  className="qam-section-content muted"
                >
                  {text}
                </p>
              )
            )}
          </div>
        ))}
      </nav>
      {storageError && (
        <p role="alert">
          Preferences apply for this session. Local storage is unavailable;
          changes may not survive restart. Select an option to retry saving.
        </p>
      )}
      {syncError && (
        <p role="alert">
          Live preference synchronization unavailable. Verify both windows
          before continuing.
        </p>
      )}
      <footer className="qam-footer">
        <p>Keyboard: {hint}</p>
        <p>Tab / Shift+Tab move · Enter / Space select · Escape close</p>
        {notice && <p role="status">{notice}</p>}
        <span>v{version} · READ-ONLY PREVIEW</span>
      </footer>
    </main>
  );
}
