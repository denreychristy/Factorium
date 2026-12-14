// Factorium - crates/sim/src/furnaces.rs

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::inventory::{Inventory, Item, RecipeBook};

pub const MAX_STONE_FURNACES_PER_PRODUCT: u32 = 10;
pub const FURNACE_COAL_CAPACITY: f32 = 50.0;
pub const FURNACE_INPUT_CAPACITY: f32 = 50.0;
pub const STONE_FURNACE_POWER_MW: f32 = 0.09;
pub const FURNACE_COAL_BURN_PER_SEC: f32 = 0.0225;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmeltingSpec {
	pub product_id: String,
	pub ingredients: Vec<(Item, f32)>,
	pub produces_per_cycle: f32,
	pub rate_per_sec: f32,
}

impl SmeltingSpec {
	pub fn from_recipe_book(
		recipe_book: &RecipeBook,
		product_id: &str,
		rate_override: Option<f32>,
	) -> Option<Self> {
		let recipe = recipe_book.get_by_id(product_id)?;
		if recipe.requires.is_empty() {
			return None;
		}

		let produces_per_cycle = recipe.produces.max(0.0);
		let rate_per_sec = rate_override.unwrap_or_else(|| {
			if recipe.time > 0.0 {
				produces_per_cycle / recipe.time
			} else {
				0.0
			}
		});

		let mut ingredients: Vec<(Item, f32)> = recipe
			.requires
			.iter()
			.map(|(item, amt)| (item.clone(), *amt))
			.collect();
		ingredients.sort_by(|a, b| a.0.id.cmp(&b.0.id));

		Some(Self {
			product_id: product_id.to_string(),
			ingredients,
			produces_per_cycle,
			rate_per_sec,
		})
	}

	pub fn primary_input(&self) -> Option<(&Item, f32)> {
		self.ingredients.first().map(|(item, amt)| (item, *amt))
	}
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoneFurnaceGroup {
	pub count: u32,
	pub coal_stored: f32,
	#[serde(default)]
	pub input_stored: f32,
	pub progress: f32,
}

impl StoneFurnaceGroup {
	pub fn max_coal_capacity(&self) -> f32 {
		(self.count as f32) * FURNACE_COAL_CAPACITY
	}

	pub fn coal_space_remaining(&self) -> f32 {
		(self.max_coal_capacity() - self.coal_stored).max(0.0)
	}

	pub fn max_input_capacity(&self) -> f32 {
		(self.count as f32) * FURNACE_INPUT_CAPACITY
	}

	pub fn input_space_remaining(&self) -> f32 {
		(self.max_input_capacity() - self.input_stored).max(0.0)
	}

	pub fn add_furnace(&mut self) -> bool {
		if self.count >= MAX_STONE_FURNACES_PER_PRODUCT {
			return false;
		}
		self.count += 1;
		true
	}

	pub fn remove_furnace(&mut self) -> bool {
		if self.count == 0 {
			return false;
		}
		self.count -= 1;
		self.coal_stored = self.coal_stored.min(self.max_coal_capacity());
		self.input_stored = self.input_stored.min(self.max_input_capacity());
		true
	}

	pub fn step(
		&mut self,
		dt: f32,
		spec: &SmeltingSpec,
		inventory: &mut Inventory,
		resolve_item: impl Fn(&str) -> Item,
	) {
		if self.count == 0
			|| self.coal_stored <= 0.0
			|| spec.rate_per_sec <= 0.0
			|| spec.produces_per_cycle <= 0.0
			|| dt <= 0.0
			|| !dt.is_finite()
		{
			return;
		}

		let Some((_, req_per_cycle)) = spec.primary_input() else {
			return;
		};
		if req_per_cycle <= 0.0 {
			return;
		}

		let affordable = (self.input_stored / req_per_cycle).floor() as u32;
		if affordable < 1 {
			return;
		}

		let total_burn_rate = (self.count as f32) * FURNACE_COAL_BURN_PER_SEC;
		let max_burn_time = self.coal_stored / total_burn_rate;
		let active_dt = dt.min(max_burn_time);

		self.coal_stored = (self.coal_stored - total_burn_rate * active_dt).max(0.0);
		if self.coal_stored < 1e-6 {
			self.coal_stored = 0.0;
		}

		self.progress += (self.count as f32) * spec.rate_per_sec * active_dt;
		let completed_cycles = (self.progress / spec.produces_per_cycle).floor() as u32;
		if completed_cycles >= 1 {
			let cycles_to_run = completed_cycles.min(affordable);
			if cycles_to_run >= 1 {
				let output_amount = (cycles_to_run as f32) * spec.produces_per_cycle;
				let input_cost = (cycles_to_run as f32) * req_per_cycle;
				self.progress = (self.progress - output_amount).max(0.0);
				self.input_stored = (self.input_stored - input_cost).max(0.0);
				if self.input_stored < 1e-6 {
					self.input_stored = 0.0;
				}

				let product_item = resolve_item(&spec.product_id);
				inventory.add(&product_item, output_amount);
			}
		}

		// Prevent accumulating free cycles beyond what's currently buffered
		let max_buffered_output =
			((self.input_stored / req_per_cycle).floor()) * spec.produces_per_cycle;
		if self.progress > max_buffered_output {
			self.progress = max_buffered_output;
		}
	}
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoneFurnaceSystem {
	pub groups: HashMap<String, StoneFurnaceGroup>,
}

impl StoneFurnaceSystem {
	pub fn group(&self, product_id: &str) -> Option<&StoneFurnaceGroup> {
		self.groups.get(product_id)
	}

	pub fn group_mut(&mut self, product_id: &str) -> &mut StoneFurnaceGroup {
		self.groups.entry(product_id.to_string()).or_default()
	}

	pub fn remove_furnace(&mut self, product_id: &str) -> bool {
		self.group_mut(product_id).remove_furnace()
	}

	/// Transfers both coal and the recipe's input ore/material from `inventory`
	/// into the furnace group for `product_id`. Returns total items transferred.
	pub fn feed(
		&mut self,
		product_id: &str,
		recipe_book: &RecipeBook,
		inventory: &mut Inventory,
		resolve_item: impl Fn(&str) -> Item,
	) -> f32 {
		let mut total_fed = 0.0;

		// 1. Feed coal
		let coal_space = self.group_mut(product_id).coal_space_remaining();
		if coal_space > 0.0 {
			let coal_item = resolve_item("coal");
			let available_coal = inventory.get(&coal_item).unwrap_or(0.0).max(0.0);
			let coal_transfer = available_coal.min(coal_space);
			if coal_transfer > 0.0 {
				if let Some(inv_coal) = inventory.by_item.get_mut(&coal_item) {
					*inv_coal = (*inv_coal - coal_transfer).max(0.0);
				}
				self.group_mut(product_id).coal_stored += coal_transfer;
				total_fed += coal_transfer;
			}
		}

		// 2. Feed smelting input (e.g., iron-ore for iron-plate)
		if let Some(spec) = SmeltingSpec::from_recipe_book(recipe_book, product_id, None) {
			if let Some((input_item, _)) = spec.primary_input() {
				let input_space = self.group_mut(product_id).input_space_remaining();
				if input_space > 0.0 {
					let available_input = inventory.get(input_item).unwrap_or(0.0).max(0.0);
					let input_transfer = available_input.min(input_space);
					if input_transfer > 0.0 {
						if let Some(inv_in) = inventory.by_item.get_mut(input_item) {
							*inv_in = (*inv_in - input_transfer).max(0.0);
						}
						self.group_mut(product_id).input_stored += input_transfer;
						total_fed += input_transfer;
					}
				}
			}
		}

		total_fed
	}

	pub fn step(
		&mut self,
		dt: f32,
		recipe_book: &RecipeBook,
		inventory: &mut Inventory,
		resolve_item: impl Fn(&str) -> Item + Copy,
	) {
		if dt <= 0.0 || !dt.is_finite() {
			return;
		}

		for (product_id, group) in self.groups.iter_mut() {
			let rate_override = match product_id.as_str() {
				"stone-brick" | "iron-plate" | "copper-plate" => Some(0.3125),
				"steel-plate" => Some(0.0625),
				_ => None,
			};
			if let Some(spec) =
				SmeltingSpec::from_recipe_book(recipe_book, product_id, rate_override)
			{
				group.step(dt, &spec, inventory, resolve_item);
			}
		}
	}
}