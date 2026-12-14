/* tslint:disable */
/* eslint-disable */

export class GameEngine {
    free(): void;
    [Symbol.dispose](): void;
    active_action_status(): string;
    add_burner_miner(ore_id: string): boolean;
    add_feed_logistics(row_id: string, loader_id: string): boolean;
    add_stone_furnace(product_id: string): boolean;
    building_space(): number;
    burner_miner_count(ore_id: string): number;
    burner_miner_fuel_text(ore_id: string): string;
    can_add_burner_miner(_ore_id: string): boolean;
    can_add_feed_logistics(_row_id: string, loader_id: string): boolean;
    can_add_stone_furnace(product_id: string): boolean;
    can_craft_item(item_id: string): boolean;
    can_place_chest(chest_id: string): boolean;
    can_place_radar(): boolean;
    catalog_items_json(): string;
    chest_count(chest_id: string): number;
    craft_item(item_id: string): boolean;
    feed_burner_miners(ore_id: string): number;
    feed_logistics_count(row_id: string, loader_id: string): number;
    feed_stone_furnaces(product_id: string): number;
    item_capacity(item_id: string): number;
    item_quantity_text(item_id: string): string;
    mine_item(item_id: string): void;
    constructor();
    place_chest(chest_id: string): boolean;
    place_radar(): boolean;
    queue_len(): number;
    radar_count(): number;
    radar_status_text(): string;
    remove_burner_miner(ore_id: string): boolean;
    remove_chest(chest_id: string): boolean;
    remove_feed_logistics(row_id: string, loader_id: string): boolean;
    remove_radar(): boolean;
    remove_stone_furnace(product_id: string): boolean;
    step(dt_seconds: number): void;
    stone_furnace_count(product_id: string): number;
    stone_furnace_fuel_text(product_id: string): string;
    time_of_day(): number;
    trigger_natural_resource(resource_id: string): boolean;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_gameengine_free: (a: number, b: number) => void;
    readonly gameengine_active_action_status: (a: number) => [number, number];
    readonly gameengine_add_burner_miner: (a: number, b: number, c: number) => number;
    readonly gameengine_add_feed_logistics: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly gameengine_add_stone_furnace: (a: number, b: number, c: number) => number;
    readonly gameengine_building_space: (a: number) => number;
    readonly gameengine_burner_miner_count: (a: number, b: number, c: number) => number;
    readonly gameengine_burner_miner_fuel_text: (a: number, b: number, c: number) => [number, number];
    readonly gameengine_can_add_burner_miner: (a: number, b: number, c: number) => number;
    readonly gameengine_can_add_feed_logistics: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly gameengine_can_add_stone_furnace: (a: number, b: number, c: number) => number;
    readonly gameengine_can_craft_item: (a: number, b: number, c: number) => number;
    readonly gameengine_can_place_chest: (a: number, b: number, c: number) => number;
    readonly gameengine_can_place_radar: (a: number) => number;
    readonly gameengine_catalog_items_json: (a: number) => [number, number];
    readonly gameengine_chest_count: (a: number, b: number, c: number) => number;
    readonly gameengine_craft_item: (a: number, b: number, c: number) => number;
    readonly gameengine_feed_burner_miners: (a: number, b: number, c: number) => number;
    readonly gameengine_feed_logistics_count: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly gameengine_feed_stone_furnaces: (a: number, b: number, c: number) => number;
    readonly gameengine_item_capacity: (a: number, b: number, c: number) => number;
    readonly gameengine_item_quantity_text: (a: number, b: number, c: number) => [number, number];
    readonly gameengine_mine_item: (a: number, b: number, c: number) => void;
    readonly gameengine_new: () => number;
    readonly gameengine_place_chest: (a: number, b: number, c: number) => number;
    readonly gameengine_place_radar: (a: number) => number;
    readonly gameengine_queue_len: (a: number) => number;
    readonly gameengine_radar_count: (a: number) => number;
    readonly gameengine_radar_status_text: (a: number) => [number, number];
    readonly gameengine_remove_burner_miner: (a: number, b: number, c: number) => number;
    readonly gameengine_remove_chest: (a: number, b: number, c: number) => number;
    readonly gameengine_remove_feed_logistics: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly gameengine_remove_radar: (a: number) => number;
    readonly gameengine_remove_stone_furnace: (a: number, b: number, c: number) => number;
    readonly gameengine_step: (a: number, b: number) => void;
    readonly gameengine_stone_furnace_count: (a: number, b: number, c: number) => number;
    readonly gameengine_stone_furnace_fuel_text: (a: number, b: number, c: number) => [number, number];
    readonly gameengine_time_of_day: (a: number) => number;
    readonly gameengine_trigger_natural_resource: (a: number, b: number, c: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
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
