// Generated automatic refresh transport; existing telemetry bindings are unchanged.
import type { Snapshot } from "./bindings";
export type Interest = { "operation": "open", } | { "operation": "update", lease: string, revision: number, presented: boolean, pending: boolean, epoch: number | null, acknowledged_cycle: string | null, } | { "operation": "withdraw", lease: string, revision: number, };
export type Acknowledgement = { lease: string, visible: boolean, };
export type AutomaticResult = { lease: string, revision: number, generation: string, cycle: string, epoch: number | null, snapshot: Snapshot | null, error: string | null, };
