/* tslint:disable */
/* eslint-disable */

/**
 * Decides whether the browser may join the peer swarm on this network.
 */
export function decide_p2p(consent: boolean, network: string, save_data: boolean, roaming: boolean): string;

/**
 * Estimates energy for a JSON `VehicleProfile` and a JSON array of `GeoPoint`.
 */
export function estimate_energy(vehicle_json: string, points_json: string): string;

/**
 * Filters hazards to the ones ahead of the driver.
 */
export function evaluate_hazard_alerts(context_json: string, now_ms: number, hazards_json: string, lookahead_m: number): string;

/**
 * Maximum automatic upload attempts for an offline report.
 */
export function max_upload_attempts(): number;

/**
 * Offline coverage for a JSON array of `GeoPoint`, padded by `corridor_km`.
 */
export function offline_coverage(points_json: string, corridor_km: number): string;

/**
 * Plans deleting one offline asset and every asset that depends on it.
 */
export function plan_offline_removal(assets_json: string, target_id: string): string;

/**
 * Validates a bookmark payload before the web client stores or syncs it.
 */
export function validate_bookmark(json: string): boolean;

export function version(): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly decide_p2p: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
    readonly estimate_energy: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly evaluate_hazard_alerts: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number, number];
    readonly max_upload_attempts: () => number;
    readonly offline_coverage: (a: number, b: number, c: number) => [number, number, number, number];
    readonly plan_offline_removal: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly validate_bookmark: (a: number, b: number) => [number, number, number];
    readonly version: () => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
