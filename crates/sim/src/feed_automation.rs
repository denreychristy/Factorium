// Factorium - Feed Automation (Belts, Inserters, Rails)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::building_space::BuildingSpaceSystem;
use crate::furnaces::{SmeltingSpec, StoneFurnaceSystem};
use crate::inventory::{Inventory, Item, RecipeBook};
use crate::miners::BurnerMinerSystem;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RowFeedLoaders {
	pub transport_belt: u32,
	pub inserter: u32,
	pub rail: u32,
	pub progress_coal: f32,
	#[serde(default)]
	pub progress_input: f32,
}

impl RowFeedLoaders {
	pub fn count_for(&self, loader_id: &str) -> u32 {
		match loader_id {
			"transport-belt" => self.transport_belt,
			"inserter" => self.inserter,
			"rail" => self.rail,
			_ => 0,
		}
	}

	pub fn set_count(&mut self, loader_id: &str, new_count: u32) {
		match loader_id {
			"transport-belt" => self.transport_belt = new_count,
			"inserter" => self.inserter = new_count,
			"rail" => self.rail = new_count,
			_ => {}
		}
	}

	/// Items fed per second:
	/// transport-belt = 0.1/s, inserter = 0.1/s, rail = 0.5/s
	pub fn rate_per_sec(&self) -> f32 {
		(self.transport_belt as f32) * 0.1
			+ (self.inserter as f32) * 0.1
			+ (self.rail as f32) * 0.5
	}

	pub fn coal_rate_per_sec(&self) -> f32 {
		self.rate_per_sec()
	}
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeedAutomationSystem {
	pub rows: HashMap<String, RowFeedLoaders>,
}

impl FeedAutomationSystem {
	pub fn loader_tile_cost(loader_id: &str) -> Option<u32> {
		match loader_id {
			"transport-belt" | "inserter" => Some(1),
			"rail" => Some(4),
			_ => None,
		}
	}

	pub fn count(&self, row_id: &str, loader_id: &str) -> u32 {
		self.rows
			.get(row_id)
			.map(|r| r.count_for(loader_id))
			.unwrap_or(0)
	}

	pub fn add_loader(
		&mut self,
		row_id: &str,
		loader_id: &str,
		inventory: &mut Inventory,
		space: &mut BuildingSpaceSystem,
		resolve_item: impl Fn(&str) -> Item,
	) -> bool {
		let Some(tile_cost) = Self::loader_tile_cost(loader_id) else {
			return false;
		};
		let loader_item = resolve_item(loader_id);
		if inventory.get(&loader_item).unwrap_or(0.0) < 1.0 {
			return false;
		}
		if !space.allocate(tile_cost) {
			return false;
		}

		if let Some(v) = inventory.by_item.get_mut(&loader_item) {
			*v = (*v - 1.0).max(0.0);
		}
		let row = self.rows.entry(row_id.to_string()).or_default();
		let next = row.count_for(loader_id) + 1;
		row.set_count(loader_id, next);
		true
	}

	pub fn remove_loader(
		&mut self,
		row_id: &str,
		loader_id: &str,
		inventory: &mut Inventory,
		space: &mut BuildingSpaceSystem,
		resolve_item: impl Fn(&str) -> Item,
	) -> bool {
		let Some(tile_cost) = Self::loader_tile_cost(loader_id) else {
			return false;
		};
		let Some(row) = self.rows.get_mut(row_id) else {
			return false;
		};
		let current = row.count_for(loader_id);
		if current == 0 {
			return false;
		}

		row.set_count(loader_id, current - 1);
		space.free(tile_cost);
		let loader_item = resolve_item(loader_id);
		inventory.add(&loader_item, 1.0);
		true
	}

	/// Feeds whole coal items and smelting input items from `inventory` into
	/// the row's miners or stone furnaces so items stay in whole numbers.
	pub fn step(
		&mut self,
		dt: f32,
		recipe_book: &RecipeBook,
		inventory: &mut Inventory,
		miners: &mut BurnerMinerSystem,
		furnaces: &mut StoneFurnaceSystem,
		resolve_item: impl Fn(&str) -> Item + Copy,
	) {
		if dt <= 0.0 || !dt.is_finite() {
			return;
		}

		let coal_item = resolve_item("coal");

		for (row_id, row) in self.rows.iter_mut() {
			let rate = row.rate_per_sec();
			if rate <= 0.0 {
				continue;
			}

			// 1. Coal feeding
			row.progress_coal += rate * dt;
			let whole_coal = row.progress_coal.floor() as u32;
			if whole_coal > 0 {
				let ore_item = resolve_item(row_id);
				let miner_space = miners
					.group(&ore_item)
					.map(|g| g.space_remaining().floor() as u32)
					.unwrap_or(0);
				let furnace_coal_space = furnaces
					.group(row_id)
					.map(|g| g.coal_space_remaining().floor() as u32)
					.unwrap_or(0);

				let total_coal_space = miner_space.saturating_add(furnace_coal_space);
				let available_coal = inventory.get(&coal_item).unwrap_or(0.0).floor() as u32;
				let coal_to_feed = whole_coal.min(total_coal_space).min(available_coal);

				if coal_to_feed > 0 {
					row.progress_coal = (row.progress_coal - coal_to_feed as f32).max(0.0);
					let mut remaining_coal = coal_to_feed as f32;

					if let Some(inv_coal) = inventory.by_item.get_mut(&coal_item) {
						*inv_coal = (*inv_coal - remaining_coal).max(0.0);
					}

					if miner_space > 0 && remaining_coal > 0.0 {
						let fed_miner = remaining_coal.min(miner_space as f32);
						let g = miners.group_mut(&ore_item);
						g.coal_stored = (g.coal_stored + fed_miner).min(g.max_coal_capacity());
						remaining_coal -= fed_miner;
					}

					if furnace_coal_space > 0 && remaining_coal > 0.0 {
						let fed_furnace = remaining_coal.min(furnace_coal_space as f32);
						let g = furnaces.group_mut(row_id);
						g.coal_stored = (g.coal_stored + fed_furnace).min(g.max_coal_capacity());
					}
				} else if row.progress_coal >= 1.0 {
					row.progress_coal = 0.99;
				}
			}

			// 2. Smelting input feeding (e.g., iron-ore on iron-plate row)
			if let Some(spec) = SmeltingSpec::from_recipe_book(recipe_book, row_id, None) {
				if let Some((input_item, _)) = spec.primary_input() {
					row.progress_input += rate * dt;
					let whole_input = row.progress_input.floor() as u32;
					if whole_input > 0 {
						let input_space = furnaces
							.group(row_id)
							.map(|g| g.input_space_remaining().floor() as u32)
							.unwrap_or(0);
						let available_input = inventory.get(input_item).unwrap_or(0.0).floor() as u32;
						let input_to_feed = whole_input.min(input_space).min(available_input);

						if input_to_feed > 0 {
							row.progress_input =
								(row.progress_input - input_to_feed as f32).max(0.0);
							let fed_f = input_to_feed as f32;
							if let Some(inv_in) = inventory.by_item.get_mut(input_item) {
								*inv_in = (*inv_in - fed_f).max(0.0);
							}
							let g = furnaces.group_mut(row_id);
							g.input_stored =
								(g.input_stored + fed_f).min(g.max_input_capacity());
						} else if row.progress_input >= 1.0 {
							row.progress_input = 0.99;
						}
					}
				}
			}
		}
	}
}