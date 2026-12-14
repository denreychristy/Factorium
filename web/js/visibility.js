export const NATURAL_RESOURCE_IDS = new Set([
	"trees",
	"dead-trees",
	"big-rocks",
	"huge-rocks",
	"big-sandy-rocks",
	"water",
]);

export const STARTING_CRAFTABLE_IDS = new Set([
	"wooden-chest",
	"iron-chest",
	"transport-belt",
	"burner-inserter",
	"stone-brick",
	"burner-mining-drill",
	"stone-furnace",
	"iron-plate",
	"copper-plate",
	"iron-gear-wheel",
	"firearm-magazine",
	"light-armor",
]);

export function setButtonVisible(btn, visible) {
	if (!btn) return;
	btn.style.display = visible ? "" : "none";
}

export const ALWAYS_VISIBLE_ROW_IDS = new Set([
	"building-space",
	"coal",
	"stone",
	"iron-ore",
	"copper-ore",
]);

export function isRowUnlocked(row, callEngine) {
	if (!row || !row.id) return true;
	if (ALWAYS_VISIBLE_ROW_IDS.has(row.id) || NATURAL_RESOURCE_IDS.has(row.id)) {
		return true;
	}
	if (STARTING_CRAFTABLE_IDS.has(row.id)) {
		return true;
	}

	const qtyNum = Number(callEngine("item_quantity_text", row.id) ?? 0);
	if (Number.isFinite(qtyNum) && qtyNum > 0) {
		return true;
	}

	if ((callEngine("burner_miner_count", row.id) ?? 0) > 0) return true;
	if ((callEngine("stone_furnace_count", row.id) ?? 0) > 0) return true;
	if ((callEngine("chest_count", row.id) ?? 0) > 0) return true;
	if (row.id === "radar-map-row" && (callEngine("radar_count") ?? 0) > 0) return true;

	return false;
}

export function updateRowVisibility(callEngine) {
	for (const section of document.querySelectorAll("section.item-category")) {
		const rows = Array.from(section.querySelectorAll(".item-row"));
		let anyVisible = false;

		for (const row of rows) {
			const visible = isRowUnlocked(row, callEngine);
			row.style.display = visible ? "" : "none";
			if (visible) anyVisible = true;
		}

		section.style.display = anyVisible ? "" : "none";
	}
}

export function updateButtonVisibility(engine, callEngine, bindings) {
	const freeTiles = callEngine("building_space") ?? 0;

	for (const craftBtn of document.querySelectorAll("[data-craft-item-id]")) {
		const itemId = craftBtn.dataset.craftItemId;
		const canCraft =
			typeof engine.can_craft_item === "function"
				? Boolean(itemId) && Boolean(engine.can_craft_item(itemId))
				: true;
		setButtonVisible(craftBtn, canCraft);
	}

	const radarCount = callEngine("radar_count") ?? 0;
	setButtonVisible(document.querySelector('[data-radar-action="remove"]'), radarCount > 0);
	const canRadar =
		typeof engine.can_place_radar === "function"
			? Boolean(engine.can_place_radar()) && freeTiles >= 4
			: freeTiles >= 4;
	setButtonVisible(document.querySelector('[data-radar-action="add"]'), canRadar);

	for (const box of document.querySelectorAll("[data-chest-row-id]")) {
		const chestId = box.dataset.chestRowId;
		const placed = callEngine("chest_count", chestId) ?? 0;
		setButtonVisible(box.querySelector('[data-chest-action="remove"]'), placed > 0);
		const canChest =
			typeof engine.can_place_chest === "function"
				? Boolean(engine.can_place_chest(chestId)) && freeTiles >= 1
				: freeTiles >= 1;
		setButtonVisible(box.querySelector('[data-chest-action="add"]'), canChest);
	}

	const availableDrills = Number(callEngine("item_quantity_text", "burner-mining-drill") ?? 0);

	for (const el of bindings.minerCountEls) {
		const oreId = el.dataset.minerCountOreId;
		const count = callEngine("burner_miner_count", oreId) ?? 0;
		const row = el.closest(".item-row");
		setButtonVisible(row?.querySelector("[data-remove-miner-ore-id]"), count > 0);

		const engineAllows =
			typeof engine.can_add_burner_miner === "function"
				? Boolean(engine.can_add_burner_miner(oreId))
				: true;
		const canMiner = engineAllows && freeTiles >= 4 && availableDrills >= 1;
		setButtonVisible(row?.querySelector("[data-add-miner-ore-id]"), canMiner);
	}

	const availableFurnaces = Number(callEngine("item_quantity_text", "stone-furnace") ?? 0);

	for (const el of bindings.furnaceCountEls) {
		const productId = el.dataset.furnaceCountProductId;
		const count = callEngine("stone_furnace_count", productId) ?? 0;
		const row = el.closest(".item-row");
		setButtonVisible(row?.querySelector("[data-remove-furnace-product-id]"), count > 0);

		const engineAllows =
			typeof engine.can_add_stone_furnace === "function"
				? Boolean(engine.can_add_stone_furnace(productId))
				: true;
		const canFurnace = engineAllows && freeTiles >= 4 && availableFurnaces >= 1;
		setButtonVisible(row?.querySelector("[data-add-furnace-product-id]"), canFurnace);
	}

	for (const box of bindings.feedAutomationEls) {
		const rowId = box.dataset.feedAutomationRowId;
		for (const ctrl of box.querySelectorAll(".feed-loader-controls")) {
			const addBtn = ctrl.querySelector('[data-feed-loader-action="add"]');
			const remBtn = ctrl.querySelector('[data-feed-loader-action="remove"]');
			const loaderId = addBtn?.dataset.loaderId;
			if (!loaderId) continue;
			const count = callEngine("feed_logistics_count", rowId, loaderId) ?? 0;
			setButtonVisible(remBtn, count > 0);
			const canLoader =
				typeof engine.can_add_feed_logistics === "function"
					? Boolean(engine.can_add_feed_logistics(rowId, loaderId))
					: true;
			setButtonVisible(addBtn, canLoader);
		}
	}

	for (const countEl of document.querySelectorAll("[data-row-chest-count]")) {
		const targetItemId = countEl.dataset.targetItemId;
		const chestId = countEl.dataset.chestId;
		const slot = countEl.closest(".row-chest-slot");
		const remBtn = slot?.querySelector('[data-row-chest-action="remove"]');
		const addBtn = slot?.querySelector('[data-row-chest-action="add"]');
	
		const placedOnRow = Number(callEngine("item_row_chest_count", targetItemId, chestId) ?? 0);
		const availableChests = Number(callEngine("item_quantity_text", chestId) ?? 0);
	
		setButtonVisible(remBtn, placedOnRow > 0);
		const canPlace =
			typeof engine.can_place_item_chest === "function"
				? Boolean(engine.can_place_item_chest(targetItemId, chestId))
				: true;
		setButtonVisible(addBtn, canPlace && freeTiles >= 1 && availableChests >= 1);
	}
}