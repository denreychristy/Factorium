function handleFeedAutomationClick(event, callEngine) {
	const loaderBtn = event.target.closest("[data-feed-loader-action]");
	if (!loaderBtn) return false;

	const rowId = loaderBtn.closest("[data-feed-automation-row-id]")?.dataset.feedAutomationRowId;
	const loaderId = loaderBtn.dataset.loaderId;
	const action = loaderBtn.dataset.feedLoaderAction;

	if (rowId && loaderId) {
		if (action === "add") callEngine("add_feed_logistics", rowId, loaderId);
		if (action === "remove") callEngine("remove_feed_logistics", rowId, loaderId);
	}
	return true;
}

function handleRowChestClick(event, callEngine) {
	const chestBtn = event.target.closest("[data-row-chest-action]");
	if (!chestBtn) return false;

	const targetItemId = chestBtn.dataset.targetItemId;
	const chestId = chestBtn.dataset.chestId;
	const action = chestBtn.dataset.rowChestAction;

	if (targetItemId && chestId) {
		if (action === "add") callEngine("place_item_chest", targetItemId, chestId);
		if (action === "remove") callEngine("remove_item_chest", targetItemId, chestId);
	}
	return true;
}

export function wireUiEvents(listsById, catalogContainers, callEngine, onMutate) {
	const naturalList = listsById["natural-resources-list"];
	if (naturalList) {
		naturalList.addEventListener("click", (event) => {
			if (handleRowChestClick(event, callEngine)) {
				onMutate();
				return;
			}

			const resBtn = event.target.closest("[data-natural-resource-id]");
			if (resBtn) {
				const resourceId = resBtn.dataset.naturalResourceId;
				if (resourceId) callEngine("trigger_natural_resource", resourceId);
				onMutate();
			}
		});
	}

	const miningList = listsById["mining-list"];
	if (miningList) {
		miningList.addEventListener("click", (event) => {
			if (handleFeedAutomationClick(event, callEngine) || handleRowChestClick(event, callEngine)) {
				onMutate();
				return;
			}

			const craftBtn = event.target.closest("[data-craft-item-id]");
			if (craftBtn) {
				callEngine("craft_item", craftBtn.dataset.craftItemId);
				onMutate();
				return;
			}

			const mineBtn = event.target.closest("[data-mine-item-id]");
			if (mineBtn) {
				callEngine("mine_item", mineBtn.dataset.mineItemId);
				onMutate();
				return;
			}

			const addBtn = event.target.closest("[data-add-miner-ore-id]");
			if (addBtn) {
				callEngine("add_burner_miner", addBtn.dataset.addMinerOreId);
				onMutate();
				return;
			}

			const removeBtn = event.target.closest("[data-remove-miner-ore-id]");
			if (removeBtn) {
				callEngine("remove_burner_miner", removeBtn.dataset.removeMinerOreId);
				onMutate();
				return;
			}

			const feedBtn = event.target.closest("[data-feed-ore-id]");
			if (feedBtn) {
				callEngine("feed_burner_miners", feedBtn.dataset.feedOreId);
				onMutate();
			}
		});
	}

	const smeltingList = listsById["smelting-list"];
	if (smeltingList) {
		smeltingList.addEventListener("click", (event) => {
			if (handleFeedAutomationClick(event, callEngine) || handleRowChestClick(event, callEngine)) {
				onMutate();
				return;
			}

			const craftBtn = event.target.closest("[data-craft-item-id]");
			if (craftBtn) {
				callEngine("craft_item", craftBtn.dataset.craftItemId);
				onMutate();
				return;
			}

			const addBtn = event.target.closest("[data-add-furnace-product-id]");
			if (addBtn) {
				callEngine("add_stone_furnace", addBtn.dataset.addFurnaceProductId);
				onMutate();
				return;
			}

			const removeBtn = event.target.closest("[data-remove-furnace-product-id]");
			if (removeBtn) {
				callEngine("remove_stone_furnace", removeBtn.dataset.removeFurnaceProductId);
				onMutate();
				return;
			}

			const feedBtn = event.target.closest("[data-feed-furnace-product-id]");
			if (feedBtn) {
				callEngine("feed_stone_furnaces", feedBtn.dataset.feedFurnaceProductId);
				onMutate();
			}
		});
	}

	for (const container of Object.values(catalogContainers)) {
		if (!container) continue;
		container.addEventListener("click", (event) => {
			if (handleRowChestClick(event, callEngine)) {
				onMutate();
				return;
			}

			const radarBtn = event.target.closest("[data-radar-action]");
			if (radarBtn) {
				const action = radarBtn.dataset.radarAction;
				if (action === "add") callEngine("place_radar");
				if (action === "remove") callEngine("remove_radar");
				onMutate();
				return;
			}

			const chestBtn = event.target.closest("[data-chest-action]");
			if (chestBtn) {
				const chestId = chestBtn.closest("[data-chest-row-id]")?.dataset.chestRowId;
				const action = chestBtn.dataset.chestAction;
				if (chestId) {
					if (action === "add") callEngine("place_chest", chestId);
					if (action === "remove") callEngine("remove_chest", chestId);
					onMutate();
				}
				return;
			}

			const craftBtn = event.target.closest("[data-craft-item-id]");
			if (craftBtn) {
				callEngine("craft_item", craftBtn.dataset.craftItemId);
				onMutate();
			}
		});
	}
}