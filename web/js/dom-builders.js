const FEED_LOADERS = [
	{ id: "transport-belt", label: "Belt (0.1/s, 1t):" },
	{ id: "inserter", label: "Inserter (0.1/s, 1t):" },
	{ id: "rail", label: "Rail (0.5/s, 4t):" },
];

const ROW_STORAGE_CHESTS = [
	{ id: "wooden-chest", label: "Wooden Chest" },
	{ id: "iron-chest", label: "Iron Chest" },
];

export function el(tag, className, text) {
	const node = document.createElement(tag);
	if (className) node.className = className;
	if (text !== undefined && text !== null) node.textContent = String(text);
	return node;
}

export function applyLabel(target, text, iconId, iconClass, setLabeledContent) {
	if (!target) return;
	if (typeof setLabeledContent === "function") {
		setLabeledContent(target, text, iconId, iconClass);
	} else {
		target.textContent = text;
	}
}

export function buildInfoBlock(name, itemId, iconId, setLabeledContent, footprintText = null) {
	const info = el("div", "name-and-quantity");
	const nameEl = el("div", "item-name");
	applyLabel(nameEl, name, iconId, "item-icon", setLabeledContent);
	info.appendChild(nameEl);

	if (footprintText) {
		info.appendChild(el("div", "tile-footprint", footprintText));
	}

	if (itemId) {
		const qtyEl = el("div", "quantity", "...");
		qtyEl.id = `${itemId}-quantity`;
		qtyEl.dataset.itemId = itemId;
		info.appendChild(qtyEl);
	}

	return info;
}

export function buildStepper({
	removeAttr,
	removeVal,
	countId,
	countAttr,
	countVal,
	addAttr,
	addVal,
	initialCount = "0",
}) {
	const stepper = el("div", "quantity-with-buttons");

	const remBtn = el("button", null, "-");
	if (removeAttr && removeVal !== undefined) {
		remBtn.dataset[removeAttr] = removeVal;
	}

	const countEl = el("span", "quantity", initialCount);
	if (countId) countEl.id = countId;
	if (countAttr && countVal !== undefined) {
		countEl.dataset[countAttr] = countVal;
	}

	const addBtn = el("button", null, "+");
	if (addAttr && addVal !== undefined) {
		addBtn.dataset[addAttr] = addVal;
	}

	stepper.append(remBtn, countEl, addBtn);
	return stepper;
}

export function buildFeedAutomationBox(rowId, decorateLabels) {
	const box = el("div", "feed-automation");
	box.dataset.feedAutomationRowId = rowId;
	box.appendChild(el("div", "feed-automation-header", "Feed Automation"));

	for (const loader of FEED_LOADERS) {
		const ctrl = el("div", "feed-loader-controls");

		const labelSpan = el("span", "loader-label", loader.label);
		labelSpan.dataset.loaderLabel = loader.id;

		const remBtn = el("button", null, "-");
		remBtn.dataset.feedLoaderAction = "remove";
		remBtn.dataset.loaderId = loader.id;

		const countSpan = el("span", "loader-count", "0");
		countSpan.dataset.loaderCountId = loader.id;

		const addBtn = el("button", null, "+");
		addBtn.dataset.feedLoaderAction = "add";
		addBtn.dataset.loaderId = loader.id;

		ctrl.append(labelSpan, remBtn, countSpan, addBtn);
		box.appendChild(ctrl);
	}

	if (typeof decorateLabels === "function") {
		decorateLabels(box);
	}
	return box;
}

export function buildRowStorageChests(targetItemId, setLabeledContent) {
	const box = el("div", "row-storage-chests");
	box.dataset.storageTargetId = targetItemId;

	for (const chest of ROW_STORAGE_CHESTS) {
		const slot = el("div", "row-chest-slot");

		const labelEl = el("span", "row-chest-label");
		applyLabel(labelEl, chest.label, chest.id, "mini-icon", setLabeledContent);

		const stepper = el("div", "quantity-with-buttons");

		const remBtn = el("button", "remove-row-chest", "-");
		remBtn.dataset.rowChestAction = "remove";
		remBtn.dataset.targetItemId = targetItemId;
		remBtn.dataset.chestId = chest.id;

		const countEl = el("span", "quantity row-chest-count", "0");
		countEl.dataset.rowChestCount = "";
		countEl.dataset.targetItemId = targetItemId;
		countEl.dataset.chestId = chest.id;

		const addBtn = el("button", "add-row-chest", "+");
		addBtn.dataset.rowChestAction = "add";
		addBtn.dataset.targetItemId = targetItemId;
		addBtn.dataset.chestId = chest.id;

		stepper.append(remBtn, countEl, addBtn);
		slot.append(labelEl, stepper);
		box.appendChild(slot);
	}

	return box;
}