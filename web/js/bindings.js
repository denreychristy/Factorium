import {
	NATURAL_RESOURCE_IDS,
	updateButtonVisibility,
	updateRowVisibility,
} from "./visibility.js";

export function collectBindings() {
	return {
		quantityEls: Array.from(document.querySelectorAll("[data-item-id]")),
		minerCountEls: Array.from(document.querySelectorAll("[data-miner-count-ore-id]")),
		minerFuelEls: Array.from(document.querySelectorAll("[data-miner-fuel-ore-id]")),
		furnaceCountEls: Array.from(document.querySelectorAll("[data-furnace-count-product-id]")),
		furnaceFuelEls: Array.from(document.querySelectorAll("[data-furnace-fuel-product-id]")),
		feedAutomationEls: Array.from(document.querySelectorAll("[data-feed-automation-row-id]")),
		chestPlacedEls: Array.from(document.querySelectorAll("[data-chest-placed-id]")),
		rowChestCountEls: Array.from(document.querySelectorAll("[data-row-chest-count]")),
		placedRadarsEl: document.getElementById("placed-radars-quantity"),
		radarStatusEl: document.getElementById("radar-scan-status"),
		queueStatusEl: document.getElementById("action-queue-status"),
		timeStatusEl: document.getElementById("time-of-day-status"),
	};
}

export function createBindingsUpdater(engine, callEngine, bindings) {
	function updateQuantities() {
		for (const el of bindings.quantityEls) {
			const itemId = el.dataset.itemId;
			if (!itemId) continue;

			if (itemId === "building-space") {
				el.textContent = String(callEngine("building_space") ?? 0);
			} else if (NATURAL_RESOURCE_IDS.has(itemId)) {
				el.textContent = String(callEngine("item_quantity_text", itemId) ?? "0");
			} else {
				const qtyText = callEngine("item_quantity_text", itemId) ?? "0";
				const cap = callEngine("item_capacity", itemId);
				el.textContent = cap !== undefined ? `${qtyText} / ${cap}` : String(qtyText);
			}
		}
	}

	function updateMachinesAndRadars() {
		for (const el of bindings.minerCountEls) {
			const oreId = el.dataset.minerCountOreId;
			if (oreId) el.textContent = String(callEngine("burner_miner_count", oreId) ?? 0);
		}
		for (const el of bindings.minerFuelEls) {
			const oreId = el.dataset.minerFuelOreId;
			if (oreId) el.textContent = String(callEngine("burner_miner_fuel_text", oreId) ?? "0/0 coal");
		}
		for (const el of bindings.furnaceCountEls) {
			const productId = el.dataset.furnaceCountProductId;
			if (productId) el.textContent = String(callEngine("stone_furnace_count", productId) ?? 0);
		}
		for (const el of bindings.furnaceFuelEls) {
			const productId = el.dataset.furnaceFuelProductId;
			if (productId) {
				el.textContent = String(
					callEngine("stone_furnace_fuel_text", productId) ?? "0/0 coal | 0/0 input"
				);
			}
		}
		for (const box of bindings.feedAutomationEls) {
			const rowId = box.dataset.feedAutomationRowId;
			if (!rowId) continue;
			for (const countEl of box.querySelectorAll("[data-loader-count-id]")) {
				const loaderId = countEl.dataset.loaderCountId;
				if (loaderId) {
					countEl.textContent = String(callEngine("feed_logistics_count", rowId, loaderId) ?? 0);
				}
			}
		}
		for (const el of bindings.chestPlacedEls) {
			const chestId = el.dataset.chestPlacedId;
			if (chestId) el.textContent = String(callEngine("chest_count", chestId) ?? 0);
		}
		for (const el of bindings.rowChestCountEls) {
			const targetItemId = el.dataset.targetItemId;
			const chestId = el.dataset.chestId;
			if (targetItemId && chestId) {
				el.textContent = String(callEngine("item_row_chest_count", targetItemId, chestId) ?? 0);
			}
		}
		if (bindings.placedRadarsEl) {
			bindings.placedRadarsEl.textContent = String(callEngine("radar_count") ?? 0);
		}
		if (bindings.radarStatusEl) {
			bindings.radarStatusEl.textContent = String(callEngine("radar_status_text") ?? "Idle");
		}
	}

	function updateQueueStatus() {
		if (bindings.queueStatusEl && typeof engine.active_action_status === "function") {
			bindings.queueStatusEl.textContent = engine.active_action_status();
		}
	}

	function refreshDynamicState() {
		updateQuantities();
		updateMachinesAndRadars();
		updateButtonVisibility(engine, callEngine, bindings);
		updateRowVisibility(callEngine);
		updateQueueStatus();
	}

	return {
		refreshDynamicState,
		updateQueueStatus,
	};
}