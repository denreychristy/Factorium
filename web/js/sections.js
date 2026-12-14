const CATEGORY_SECTIONS = [
	{ id: "natural-resources", listId: "natural-resources-list", title: "Natural Resources" },
	{ id: "mining", listId: "mining-list", title: "Mining" },
	{ id: "smelting", listId: "smelting-list", title: "Smelting" },
	{ id: "logistics", listId: "logistics-list", title: "Logistics" },
	{ id: "production", listId: "production-list", title: "Production" },
	{ id: "intermediate-products", listId: "intermediate-products-list", title: "Intermediate" },
	{ id: "combat", listId: "combat-list", title: "Combat" },
	{ id: "research", listId: "research-list", title: "Research" },
];

export function mountCategorySections(parent = document.body) {
	const listsById = {};

	for (const sec of CATEGORY_SECTIONS) {
		const sectionEl = document.createElement("section");
		sectionEl.id = sec.id;
		sectionEl.className = "item-category";

		const headingEl = document.createElement("h3");
		headingEl.className = "item-category";
		headingEl.setAttribute("role", "button");
		headingEl.setAttribute("tabindex", "0");
		headingEl.setAttribute("aria-expanded", "true");
		headingEl.setAttribute("aria-controls", sec.listId);

		const titleSpan = document.createElement("span");
		titleSpan.className = "category-title-text";
		titleSpan.textContent = sec.title;

		const toggleIcon = document.createElement("span");
		toggleIcon.className = "category-toggle-icon";
		toggleIcon.setAttribute("aria-hidden", "true");
		toggleIcon.textContent = "▾";

		headingEl.append(titleSpan, toggleIcon);

		const listEl = document.createElement("div");
		listEl.id = sec.listId;
		listEl.className = "item-row-list";

		const toggleSection = () => {
			const isCollapsed = sectionEl.classList.toggle("collapsed");
			headingEl.setAttribute("aria-expanded", String(!isCollapsed));
			toggleIcon.textContent = isCollapsed ? "▸" : "▾";
		};

		headingEl.addEventListener("click", toggleSection);
		headingEl.addEventListener("keydown", (event) => {
			if (event.key === "Enter" || event.key === " ") {
				event.preventDefault();
				toggleSection();
			}
		});

		sectionEl.append(headingEl, listEl);
		parent.appendChild(sectionEl);
		listsById[sec.listId] = listEl;
	}

	return listsById;
}