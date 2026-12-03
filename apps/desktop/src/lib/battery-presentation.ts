import type { Snapshot } from "./bindings";

// Keep independent observations visible, even when their combination is unusual.
export function batteryStateText(snapshot: Snapshot): string {
  const power =
    snapshot.powerSource === "online"
      ? "Plugged in"
      : snapshot.powerSource === "offline"
        ? snapshot.batteryStatus === "available" &&
          snapshot.chargeState !== "charging" &&
          snapshot.chargeState !== "full"
          ? "On battery"
          : "External power disconnected"
        : "Power source unknown";
  if (snapshot.batteryStatus === "no_battery")
    return `No system battery · ${power}`;
  if (snapshot.batteryStatus === "error") return `Read failed · ${power}`;
  const charge = {
    charging: "Charging",
    discharging: "Discharging",
    full: "Full",
    unknown: "Charging state unknown",
  }[snapshot.chargeState];
  return `${power} · ${charge}`;
}
