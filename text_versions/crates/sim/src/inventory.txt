// Factorium - Inventory

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::utils::format_standard_number;

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

const RECIPES_JSON: &str = include_str!("recipes.json");

// endregion

// ============================================================================================== //
// region: Raw JSON Deserialization Types
// ============================================================================================== //

#[derive(Debug, Deserialize)]
struct RawIngredient {
	id: String,
	#[serde(default)]
	amount: Option<f32>,
}

#[derive(Debug, Deserialize)]
struct RawRecipeData {
	#[serde(default)]
	time: Option<f32>,
	#[serde(rename = "yield", default)]
	yield_amount: Option<f32>,
	#[serde(default)]
	ingredients: Vec<RawIngredient>,
}

#[derive(Debug, Deserialize)]
struct RawCatalogEntry {
	id: String,
	name: String,
	#[serde(rename = "type")]
	item_type: Option<String>,
	wiki_link: Option<String>,
	category: Option<String>,
	recipe: Option<RawRecipeData>,
}

// endregion

// ============================================================================================== //
// region: enum ItemType
// ============================================================================================== //

#[derive(Clone, Copy, Debug, Eq, Deserialize, Hash, PartialEq, Serialize)]
pub enum ItemType {
	MACHINERY,
	NONE,
}

impl ItemType {
	pub fn from_str_opt(type_str: Option<&str>) -> Self {
		match type_str {
			Some("Machinery") => ItemType::MACHINERY,
			_ => ItemType::NONE,
		}
	}

	pub fn from_string(type_str: &str) -> Self {
		Self::from_str_opt(Some(type_str))
	}
}

// endregion

// ============================================================================================== //
// region: struct Item
// ============================================================================================== //

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Item {
	pub id: String,
	pub item_type: ItemType,
}

impl Item {
	pub fn new(id: impl Into<String>, item_type: ItemType) -> Self {
		Self {
			id: id.into(),
			item_type,
		}
	}
}

// endregion

// ============================================================================================== //
// region: struct Recipe
// ============================================================================================== //

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Recipe {
	pub output_item: Item,
	pub name: String,
	pub category: Option<String>,
	pub wiki_link: Option<String>,
	pub time: f32,
	pub produces: f32,
	pub requires: HashMap<Item, f32>,
}

// endregion

// ============================================================================================== //
// region: RecipeBook
// ============================================================================================== //

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct RecipeBook {
	pub all_items: HashSet<Item>,
	pub by_output: HashMap<Item, Recipe>,
}

impl RecipeBook {
	pub fn from_embedded_json() -> Result<Self, serde_json::Error> {
		Self::from_json_str(RECIPES_JSON)
	}

	pub fn from_json_str(json: &str) -> Result<Self, serde_json::Error> {
		let entries: Vec<RawCatalogEntry> = serde_json::from_str(json)?;

		// First pass: map every catalog entry's id to its ItemType so ingredients can look it up
		let mut known_types: HashMap<String, ItemType> = HashMap::with_capacity(entries.len());
		for entry in &entries {
			known_types.insert(entry.id.clone(), ItemType::from_str_opt(entry.item_type.as_deref()));
		}

		let mut all_items: HashSet<Item> = HashSet::new();
		let mut by_output: HashMap<Item, Recipe> = HashMap::new();

		for entry in entries {
			let output_type = ItemType::from_str_opt(entry.item_type.as_deref());
			let output_item = Item::new(&entry.id, output_type);
			all_items.insert(output_item.clone());

			let Some(raw_recipe) = entry.recipe else {
				continue;
			};

			let mut requires = HashMap::with_capacity(raw_recipe.ingredients.len());
			for ing in raw_recipe.ingredients {
				let ing_type = known_types.get(&ing.id).copied().unwrap_or(ItemType::NONE);
				let ing_item = Item::new(&ing.id, ing_type);
				all_items.insert(ing_item.clone());
				*requires.entry(ing_item).or_insert(0.0) += ing.amount.unwrap_or(0.0);
			}

			let recipe = Recipe {
				output_item,
				name: entry.name,
				category: entry.category,
				wiki_link: entry.wiki_link,
				time: raw_recipe.time.unwrap_or(0.0),
				produces: raw_recipe.yield_amount.unwrap_or(0.0),
				requires,
			};

			by_output.insert(recipe.output_item.clone(), recipe);
		}

		Ok(Self {
			all_items,
			by_output,
		})
	}

	pub fn get(&self, item: &Item) -> Option<&Recipe> {
		self.by_output.get(item)
	}

	pub fn get_by_id(&self, item_id: &str) -> Option<&Recipe> {
		self.by_output
			.iter()
			.find(|(item, _)| item.id == item_id)
			.map(|(_, recipe)| recipe)
	}
}

// endregion

// ============================================================================================== //
// region: struct Inventory
// ============================================================================================== //

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Inventory {
	pub by_item: HashMap<Item, f32>,
}

impl Inventory {
	pub fn from_recipe_book(recipe_book: &RecipeBook) -> Self {
		let mut by_item: HashMap<Item, f32> = HashMap::with_capacity(recipe_book.all_items.len());

		for item in &recipe_book.all_items {
			by_item.insert(item.clone(), 0.0);
		}

		Inventory { by_item }
	}

	pub fn get(&self, item: &Item) -> Option<f32> {
		self.by_item.get(item).copied()
	}

	pub fn get_scientific_notation_string(&self, item: &Item) -> String {
		let Some(qty) = self.get(item) else {
			return "0".to_string();
		};

		let standard = format_standard_number(qty);
		if standard.chars().count() > 4 {
			format!("{:.2e}", qty)
		} else {
			standard
		}
	}

	pub fn add(&mut self, item: &Item, amount: f32) {
		if amount <= 0.0 || !amount.is_finite() {
			return;
		}
		*self.by_item.entry(item.clone()).or_insert(0.0) += amount;
	}
}

// endregion

// ============================================================================================== //