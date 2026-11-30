/* tslint:disable */
/* eslint-disable */

export class GameEngine {
    free(): void;
    [Symbol.dispose](): void;
    active_action_status(): string;
    add_burner_miner(ore_id: string): boolean;
    burner_miner_count(ore_id: string): number;
    burner_miner_fuel_text(ore_id: string): string;
    craft_item(item_id: string): boolean;
    feed_burner_miners(ore_id: string): number;
    get_state(): any;
    item_quantity_text(item_id: string): string;
    load_json(json: string): void;
    mine_item(item_id: string): void;
    constructor();
    queue_len(): number;
    remove_burner_miner(ore_id: string): boolean;
    save_json(): string;
    step(dt_seconds: number): void;
    trigger_natural_resource(resource_id: string): boolean;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_gameengine_free: (a: number, b: number) => void;
    readonly gameengine_active_action_status: (a: number) => [number, number];
    readonly gameengine_add_burner_miner: (a: number, b: number, c: number) => number;
    readonly gameengine_burner_miner_count: (a: number, b: number, c: number) => number;
    readonly gameengine_burner_miner_fuel_text: (a: number, b: number, c: number) => [number, number];
    readonly gameengine_craft_item: (a: number, b: number, c: number) => number;
    readonly gameengine_feed_burner_miners: (a: number, b: number, c: number) => number;
    readonly gameengine_get_state: (a: number) => [number, number, number];
    readonly gameengine_item_quantity_text: (a: number, b: number, c: number) => [number, number];
    readonly gameengine_load_json: (a: number, b: number, c: number) => [number, number];
    readonly gameengine_mine_item: (a: number, b: number, c: number) => void;
    readonly gameengine_new: () => number;
    readonly gameengine_queue_len: (a: number) => number;
    readonly gameengine_remove_burner_miner: (a: number, b: number, c: number) => number;
    readonly gameengine_save_json: (a: number) => [number, number, number, number];
    readonly gameengine_step: (a: number, b: number) => void;
    readonly gameengine_trigger_natural_resource: (a: number, b: number, c: number) => number;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_externrefs: WebAssembly.Table;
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
