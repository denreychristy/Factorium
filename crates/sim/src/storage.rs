// Factorium - Storage Chests & Item Capacity

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::building_space::BuildingSpaceSystem;
use crate::inventory::{Inventory, Item};

pub const CHEST_TILE_FOOTPRINT: u32 = 1;
pub const DEFAULT_STACK_SIZE: f32 = 50.0;
pub const WOODEN_CHEST_CAPACITY_BONUS: f32 = 100.0;
pub const IRON_CHEST_CAPACITY_BONUS: f32 = 250.0;
pub const STEEL_CHEST_CAPACITY_BONUS: f32 = 500.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StorageSystem {
	pub stack_sizes: HashMap<String, f32>,
	pub placed_wooden_chests: u32,
	pub placed_iron_chests: u32,
	pub placed_steel_chests: u32,
}

impl StorageSystem {
	pub fn new() -> Self {
		let mut stack_sizes = HashMap::new();
		for id in [
			"coal",
			"stone",
			"iron-ore",
			"copper-ore",
			"wood",
			"stone-brick",
			"iron-plate",
			"copper-plate",
			"steel-plate",
			"burner-mining-drill",
			"stone-furnace",
			"radar",
			"transport-belt",
			"inserter",
			"rail",
			"wooden-chest",
			"iron-chest",
			"steel-chest",
		] {
			stack_sizes.insert(id.to_string(), DEFAULT_STACK_SIZE);
		}

		Self {
			stack_sizes,
			placed_wooden_chests: 0,
			placed_iron_chests: 0,
			placed_steel_chests: 0,
		}
	}

	pub fn stack_size(&self, item_id: &str) -> f32 {
		self.stack_sizes
			.get(item_id)
			.copied()
			.unwrap_or(DEFAULT_STACK_SIZE)
	}

	pub fn chest_bonus_capacity(&self) -> f32 {
		(self.placed_wooden_chests as f32) * WOODEN_CHEST_CAPACITY_BONUS
			+ (self.placed_iron_chests as f32) * IRON_CHEST_CAPACITY_BONUS
			+ (self.placed_steel_chests as f32) * STEEL_CHEST_CAPACITY_BONUS
	}

	/// Total max capacity for `item_id`: `1 * stack_size + placed_chests_capacity`.
	pub fn max_capacity(&self, item_id: &str) -> f32 {
		self.stack_size(item_id) + self.chest_bonus_capacity()
	}

	pub fn chest_count(&self, chest_id: &str) -> u32 {
		match chest_id {
			"wooden-chest" => self.placed_wooden_chests,
			"iron-chest" => self.placed_iron_chests,
			"steel-chest" => self.placed_steel_chests,
			_ => 0,
		}
	}

	pub fn place_chest(
		&mut self,
		chest_id: &str,
		inventory: &mut Inventory,
		space: &mut BuildingSpaceSystem,
		resolve_item: impl Fn(&str) -> Item,
	) -> bool {
		if !matches!(chest_id, "wooden-chest" | "iron-chest" | "steel-chest") {
			return false;
		}

		let item = resolve_item(chest_id);
		if inventory.get(&item).unwrap_or(0.0) < 1.0 {
			return false;
		}
		if !space.allocate(CHEST_TILE_FOOTPRINT) {
			return false;
		}

		if let Some(qty) = inventory.by_item.get_mut(&item) {
			*qty = (*qty - 1.0).max(0.0);
		}

		match chest_id {
			"wooden-chest" => self.placed_wooden_chests += 1,
			"iron-chest" => self.placed_iron_chests += 1,
			"steel-chest" => self.placed_steel_chests += 1,
			_ => {}
		}
		true
	}

	pub fn remove_chest(
		&mut self,
		chest_id: &str,
		inventory: &mut Inventory,
		space: &mut BuildingSpaceSystem,
		resolve_item: impl Fn(&str) -> Item,
	) -> bool {
		if self.chest_count(chest_id) == 0 {
			return false;
		}

		match chest_id {
			"wooden-chest" => self.placed_wooden_chests -= 1,
			"iron-chest" => self.placed_iron_chests -= 1,
			"steel-chest" => self.placed_steel_chests -= 1,
			_ => return false,
		}

		space.free(CHEST_TILE_FOOTPRINT);
		let item = resolve_item(chest_id);
		inventory.add(&item, 1.0);
		true
	}

	pub fn clamp_inventory(&self, inventory: &mut Inventory) {
		for (item, qty) in inventory.by_item.iter_mut() {
			if is_natural_resource(&item.id) {
				continue;
			}
			let cap = self.max_capacity(&item.id);
			if *qty > cap {
				*qty = cap;
			}
		}
	}
}

pub fn is_natural_resource(item_id: &str) -> bool {
	matches!(
		item_id,
		"trees"
			| "dead-trees"
			| "big-rocks"
			| "huge-rocks"
			| "big-sandy-rocks"
			| "water"
			| "wood"
	)
}