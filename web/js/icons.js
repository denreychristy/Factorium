const WIKI_IMAGE_OVERRIDES = {
	trees: "https://wiki.factorio.com/images/Tree_01.png",
	"dead-trees": "https://wiki.factorio.com/images/Dead_tree_desert.png",
	"big-rocks": "https://wiki.factorio.com/images/Big_rock.png",
	"huge-rocks": "https://wiki.factorio.com/images/Huge_rock.png",
	"big-sandy-rocks": "https://wiki.factorio.com/images/Big_sand_rock.png",
	water: "https://wiki.factorio.com/images/Water.png",
};

export function wikiIconUrl(itemId) {
	if (WIKI_IMAGE_OVERRIDES[itemId]) {
		return WIKI_IMAGE_OVERRIDES[itemId];
	}
	const pascal = itemId
		.split("-")
		.filter(Boolean)
		.map((part) => part.charAt(0).toUpperCase() + part.slice(1))
		.join("_");
	return `https://wiki.factorio.com/images/${pascal}.png`;
}

export function createItemIcon(itemId, altText, sizeClass = "item-icon") {
	const img = document.createElement("img");
	img.className = sizeClass;
	img.src = wikiIconUrl(itemId);
	img.alt = altText;
	img.loading = "lazy";
	img.addEventListener("error", () => {
		img.style.display = "none";
	});
	return img;
}

export function setLabeledContent(container, labelText, iconId = null, sizeClass = "item-icon") {
	if (!container) return;
	container.textContent = "";
	if (iconId) {
		container.appendChild(createItemIcon(iconId, labelText, sizeClass));
	}
	const span = document.createElement("span");
	span.textContent = labelText;
	container.appendChild(span);
}

export function decorateLoaderLabels(rootElement) {
	if (!rootElement) return;
	for (const labelEl of rootElement.querySelectorAll("[data-loader-label]")) {
		const loaderId = labelEl.dataset.loaderLabel;
		const text = labelEl.textContent.trim();
		setLabeledContent(labelEl, text, loaderId, "mini-icon");
	}
}