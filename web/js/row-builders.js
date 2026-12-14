import {
	applyLabel,
	buildFeedAutomationBox,
	buildInfoBlock,
	buildRowStorageChests,
	buildStepper,
	el,
} from "./dom-builders.js";

export function buildNaturalResourceRow(res, setLabeledContent) {
	const row = el("div", "item-row");
	row.id = res.id;

	const footprintText = res.tiles > 0 ? `(${res.tiles} tiles)` : null;
	const info = buildInfoBlock(res.name, res.id, res.iconId ?? null, setLabeledContent, footprintText);
	row.appendChild(info);

	if (res.actionLabel) {
		const actionBtn = el("button", "natural-action", res.actionLabel);
		actionBtn.dataset.naturalResourceId = res.id;
		row.appendChild(actionBtn);
	}

	return row;
}

export function buildRadarRow(setLabeledContent) {
	const row = el("div", "item-row");
	row.id = "radar-map-row";

	const info = el("div", "name-and-quantity");
	const nameEl = el("div", "item-name");
	nameEl.id = "radar-item-name";
	applyLabel(nameEl, "Radars (4 tiles each)", "radar", "item-icon", setLabeledContent);

	const qtyEl = el("div", "quantity", "0");
	qtyEl.id = "placed-radars-quantity";

	const statusEl = el("div", "radar-scan-status", "Idle");
	statusEl.id = "radar-scan-status";

	info.append(nameEl, qtyEl, statusEl);

	const controls = el("div", "quantity-with-buttons");
	const remBtn = el("button", "remove-radar", "-");
	remBtn.dataset.radarAction = "remove";
	const addBtn = el("button", "add-radar", "+");
	addBtn.dataset.radarAction = "add";
	controls.append(remBtn, addBtn);

	row.append(info, controls);
	return row;
}

export function buildChestRow(chest, setLabeledContent) {
	const row = el("div", "item-row");
	row.id = chest.id;
	row.dataset.chestRowId = chest.id;

	const info = el("div", "name-and-quantity");
	const nameEl = el("div", "item-name");
	applyLabel(nameEl, chest.name, chest.id, "item-icon", setLabeledContent);

	const footprintEl = el("div", "tile-footprint", "(1 tile)");
	const placedEl = el("div", "quantity", "0");
	placedEl.dataset.chestPlacedId = chest.id;

	info.append(nameEl, footprintEl, placedEl);

	const controls = el("div", "quantity-with-buttons");
	const remBtn = el("button", "remove-chest", "-");
	remBtn.dataset.chestAction = "remove";
	const addBtn = el("button", "add-chest", "+");
	addBtn.dataset.chestAction = "add";
	controls.append(remBtn, addBtn);

	row.append(info, controls);
	return row;
}

export function buildMiningRow(item, setLabeledContent, decorateLabels) {
	const row = el("div", "item-row");
	row.id = item.id;

	const info = buildInfoBlock(item.name, item.id, item.id, setLabeledContent);
	row.appendChild(info);

	if (item.id === "burner-mining-drill") {
		const craftBtn = el("button", "craft", "Craft");
		craftBtn.dataset.craftItemId = item.id;
		row.appendChild(craftBtn);
		return row;
	}

	const mineBtn = el("button", "craft", item.actionLabel ?? "Mine");
	mineBtn.dataset.mineItemId = item.id;
	row.appendChild(mineBtn);

	const machineBox = el("div", "name-and-quantity");
	const headerEl = el("div", "machine-header");
	applyLabel(headerEl, "Burner Miners", "burner-mining-drill", "mini-icon", setLabeledContent);

	const stepper = buildStepper({
		removeAttr: "removeMinerOreId",
		removeVal: item.id,
		countId: `${item.id}-burner-miners-quantity`,
		countAttr: "minerCountOreId",
		countVal: item.id,
		addAttr: "addMinerOreId",
		addVal: item.id,
	});

	const fuelEl = el("div", "burner-miner-fuel", "0/0 coal");
	fuelEl.id = `${item.id}-burner-miners-fuel`;
	fuelEl.dataset.minerFuelOreId = item.id;

	const feedBtn = el("button", "feed", "Feed");
	feedBtn.id = `feed-${item.id}-burner-miners`;
	feedBtn.dataset.feedOreId = item.id;

	machineBox.append(headerEl, stepper, fuelEl, feedBtn);
	row.append(
		machineBox,
		buildFeedAutomationBox(item.id, decorateLabels),
		buildRowStorageChests(item.id, setLabeledContent)
	);
	return row;
}

export function buildSmeltingRow(item, setLabeledContent, decorateLabels) {
	const row = el("div", "item-row");
	row.id = item.id;

	const info = buildInfoBlock(item.name, item.id, item.id, setLabeledContent);
	row.appendChild(info);

	if (item.id === "stone-furnace") {
		const craftBtn = el("button", "craft", "Craft");
		craftBtn.dataset.craftItemId = item.id;
		row.appendChild(craftBtn);
		return row;
	}

	const furnaceBox = el("div", "name-and-quantity");
	const headerEl = el("div", "machine-header");
	applyLabel(headerEl, "Stone Furnaces", "stone-furnace", "mini-icon", setLabeledContent);

	const stepper = buildStepper({
		removeAttr: "removeFurnaceProductId",
		removeVal: item.id,
		countId: `${item.id}-stone-furnaces-quantity`,
		countAttr: "furnaceCountProductId",
		countVal: item.id,
		addAttr: "addFurnaceProductId",
		addVal: item.id,
	});

	const fuelEl = el("div", "stone-furnace-fuel", "0/0 coal | 0/0 input");
	fuelEl.id = `${item.id}-stone-furnaces-fuel`;
	fuelEl.dataset.furnaceFuelProductId = item.id;

	const feedBtn = el("button", "feed", "Feed");
	feedBtn.id = `feed-${item.id}-stone-furnaces`;
	feedBtn.dataset.feedFurnaceProductId = item.id;

	furnaceBox.append(headerEl, stepper, fuelEl, feedBtn);
	row.append(
		furnaceBox,
		buildFeedAutomationBox(item.id, decorateLabels),
		buildRowStorageChests(item.id, setLabeledContent)
	);
	return row;
}

export function buildCatalogItemRow(entry, setLabeledContent) {
	const row = el("div", "item-row");
	row.id = entry.id;

	const info = buildInfoBlock(entry.name, entry.id, entry.id, setLabeledContent);
	row.appendChild(info);

	if (entry.has_recipe) {
		const craftBtn = el("button", "craft", "Craft");
		craftBtn.dataset.craftItemId = entry.id;
		row.appendChild(craftBtn);
	}

	const isChestItem =
		entry.id === "wooden-chest" || entry.id === "iron-chest" || entry.id === "steel-chest";
	if (!isChestItem) {
		row.appendChild(buildRowStorageChests(entry.id, setLabeledContent));
	}

	return row;
}