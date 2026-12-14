import { collectBindings, createBindingsUpdater } from "./bindings.js";
import { wireUiEvents } from "./events.js";
import { decorateLoaderLabels, setLabeledContent } from "./icons.js";
import { updateSkyBackground } from "./sky.js";
import {
	buildCatalogItemRow,
	buildChestRow,
	buildMiningRow,
	buildNaturalResourceRow,
	buildRadarRow,
	buildSmeltingRow,
} from "./templates.js";

const DEDICATED_ITEM_IDS = new Set([
	"coal",
	"stone",
	"iron-ore",
	"copper-ore",
	"stone-brick",
	"iron-plate",
	"copper-plate",
	"steel-plate",
	"burner-mining-drill",
	"stone-furnace",
	"wooden-chest",
	"iron-chest",
	"steel-chest",
	"lab",
	"automation-science-pack",
]);

const EXCLUDED_CATALOG_ITEM_IDS = new Set([
	"wood",
	"water",
]);

const INITIAL_NATURAL_RESOURCES = [
	{ id: "building-space", name: "Building Space", tiles: 1, actionLabel: null, iconId: null },
	{ id: "trees", name: "Trees", tiles: 4, actionLabel: "Clear", iconId: "trees" },
	{ id: "dead-trees", name: "Dead Trees", tiles: 10, actionLabel: "Clear", iconId: "dead-trees" },
	{ id: "big-rocks", name: "Big Rocks", tiles: 9, actionLabel: "Clear", iconId: "big-rocks" },
	{ id: "huge-rocks", name: "Huge Rocks", tiles: 25, actionLabel: "Clear", iconId: "huge-rocks" },
	{ id: "big-sandy-rocks", name: "Big Sandy Rocks", tiles: 16, actionLabel: "Clear", iconId: "big-sandy-rocks" },
	{ id: "water", name: "Water", tiles: 1, actionLabel: "Fill", iconId: "water" },
];

const INITIAL_MINING = [
	{ id: "coal", name: "Coal", actionLabel: "Mine" },
	{ id: "stone", name: "Stone", actionLabel: "Mine" },
	{ id: "iron-ore", name: "Iron Ore", actionLabel: "Mine" },
	{ id: "copper-ore", name: "Copper Ore", actionLabel: "Mine" },
	{ id: "burner-mining-drill", name: "Burner Mining Drill", actionLabel: "Craft" },
];

const INITIAL_SMELTING = [
	{ id: "stone-brick", name: "Stone Brick" },
	{ id: "iron-plate", name: "Iron Plate" },
	{ id: "copper-plate", name: "Copper Plate" },
	{ id: "steel-plate", name: "Steel Plate" },
	{ id: "stone-furnace", name: "Stone Furnace", hasCraft: true },
];

const CHEST_DEFS = [
	{ id: "wooden-chest", name: "Wooden Chest" },
	{ id: "iron-chest", name: "Iron Chest" },
	{ id: "steel-chest", name: "Steel Chest" },
];

const INITIAL_RESEARCH = [
	{ id: "lab", name: "Lab", has_recipe: true },
	{ id: "automation-science-pack", name: "Red Science", has_recipe: true },
];

export function createUiController(engine, listsById) {
	function callEngine(methodName, ...args) {
		const fn = engine[methodName];
		if (typeof fn === "function") {
			return fn.apply(engine, args);
		}
		return undefined;
	}

	const catalogContainers = {
		Logistics: listsById["logistics-list"],
		Production: listsById["production-list"],
		"Intermediate product": listsById["intermediate-products-list"],
		Combat: listsById["combat-list"],
		Research: listsById["research-list"],
	};

	function renderAllRows() {
		const naturalList = listsById["natural-resources-list"];
		if (naturalList) {
			naturalList.innerHTML = "";
			for (const res of INITIAL_NATURAL_RESOURCES) {
				naturalList.appendChild(buildNaturalResourceRow(res, setLabeledContent));
			}
		}

		const miningList = listsById["mining-list"];
		if (miningList) {
			miningList.innerHTML = "";
			for (const item of INITIAL_MINING) {
				miningList.appendChild(buildMiningRow(item, setLabeledContent, decorateLoaderLabels));
			}
		}

		const smeltingList = listsById["smelting-list"];
		if (smeltingList) {
			smeltingList.innerHTML = "";
			for (const item of INITIAL_SMELTING) {
				smeltingList.appendChild(buildSmeltingRow(item, setLabeledContent, decorateLoaderLabels));
			}
		}

		for (const container of Object.values(catalogContainers)) {
			if (container) container.innerHTML = "";
		}

		if (catalogContainers.Logistics) {
			for (const chest of CHEST_DEFS) {
				catalogContainers.Logistics.appendChild(buildChestRow(chest, setLabeledContent));
			}
		}

		if (catalogContainers.Production) {
			catalogContainers.Production.appendChild(buildRadarRow(setLabeledContent));
		}

		if (catalogContainers.Research) {
			for (const item of INITIAL_RESEARCH) {
				catalogContainers.Research.appendChild(buildCatalogItemRow(item, setLabeledContent));
			}
		}

		if (typeof engine.catalog_items_json === "function") {
			const rawCatalog = JSON.parse(engine.catalog_items_json());
			rawCatalog.sort((a, b) => a.name.localeCompare(b.name));

			for (const entry of rawCatalog) {
				if (DEDICATED_ITEM_IDS.has(entry.id) || EXCLUDED_CATALOG_ITEM_IDS.has(entry.id)) {
					continue;
				}

				let targetContainer = null;
				if (entry.category === "Logistics") {
					targetContainer = catalogContainers.Logistics;
				} else if (entry.category === "Combat") {
					targetContainer = catalogContainers.Combat;
				} else if (entry.category === "Intermediate product") {
					targetContainer = catalogContainers["Intermediate product"];
				} else if (entry.item_type === "Machinery" || entry.category === "Production") {
					targetContainer = catalogContainers.Production;
				}

				if (!targetContainer) continue;
				targetContainer.appendChild(buildCatalogItemRow(entry, setLabeledContent));
			}
		}
	}

	renderAllRows();

	const bindings = collectBindings();
	const { refreshDynamicState } = createBindingsUpdater(engine, callEngine, bindings);

	wireUiEvents(listsById, catalogContainers, callEngine, refreshDynamicState);

	function refreshAll() {
		refreshDynamicState();
		updateSkyBackground(callEngine("time_of_day") ?? 0, bindings.timeStatusEl);
	}

	return {
		refreshAll,
		tick: refreshAll,
	};
}