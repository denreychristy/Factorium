// Factorium - Miners

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::inventory::{Inventory, Item, ItemType};

// endregion

// ============================================================================================== //
// region: Constants (Factorio Burner Mining Drill & Coal)
// ============================================================================================== //

pub const MAX_BURNER_MINERS_PER_ORE: u32 = 10;
pub const FUEL_CAPACITY_PER_MINER: f32 = 50.0;

pub const BURNER_MINER_POWER_MW: f32 = 0.15;
pub const COAL_FUEL_VALUE_MJ: f32 = 4.0;
pub const COAL_BURN_PER_SEC: f32 = BURNER_MINER_POWER_MW / COAL_FUEL_VALUE_MJ;

pub const BASE_MINING_TIME: f32 = 0.3;
pub const BURNER_MINING_SPEED: f32 = 0.25;
pub const BURNER_ORE_PER_SEC: f32 = BURNER_MINING_SPEED / BASE_MINING_TIME;

// endregion

// ============================================================================================== //
// region: BurnerMinerGroup
// ============================================================================================== //

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BurnerMinerGroup {
	pub count: u32,
	pub coal_stored: f32,
	pub mining_progress: f32,
}

impl BurnerMinerGroup {
	pub fn max_coal_capacity(&self) -> f32 {
		(self.count as f32) * FUEL_CAPACITY_PER_MINER
	}

	pub fn space_remaining(&self) -> f32 {
		(self.max_coal_capacity() - self.coal_stored).max(0.0)
	}

	pub fn add_miner(&mut self) -> bool {
		if self.count >= MAX_BURNER_MINERS_PER_ORE {
			return false;
		}
		self.count += 1;
		true
	}

	pub fn remove_miner(&mut self) -> bool {
		if self.count == 0 {
			return false;
		}
		self.count -= 1;
		self.coal_stored = self.coal_stored.min(self.max_coal_capacity());
		true
	}

	/// Advances fuel burn and ore production for `dt` seconds.
	/// Returns how many whole ore items were produced during this step.
	pub fn step(&mut self, dt: f32, ore: &Item, inventory: &mut Inventory) -> f32 {
		if self.count == 0 || self.coal_stored <= 0.0 || dt <= 0.0 || !dt.is_finite() {
			return 0.0;
		}

		let total_burn_rate = (self.count as f32) * COAL_BURN_PER_SEC;
		if total_burn_rate <= 0.0 {
			return 0.0;
		}

		let max_burn_time = self.coal_stored / total_burn_rate;
		let active_dt = dt.min(max_burn_time);

		self.coal_stored = (self.coal_stored - total_burn_rate * active_dt).max(0.0);
		if self.coal_stored < 1e-6 {
			self.coal_stored = 0.0;
		}

		self.mining_progress += (self.count as f32) * BURNER_ORE_PER_SEC * active_dt;
		let whole_ore = self.mining_progress.floor();
		if whole_ore >= 1.0 {
			self.mining_progress -= whole_ore;
			inventory.add(ore, whole_ore);
			whole_ore
		} else {
			0.0
		}
	}
}

// endregion

// ============================================================================================== //
// region: BurnerMinerSystem
// ============================================================================================== //

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BurnerMinerSystem {
	/// Keyed by target ore `Item` (e.g. coal, stone, iron-ore, copper-ore)
	pub groups: HashMap<Item, BurnerMinerGroup>,
}

impl BurnerMinerSystem {
	pub fn group(&self, ore: &Item) -> Option<&BurnerMinerGroup> {
		self.groups.get(ore)
	}

	pub fn group_mut(&mut self, ore: &Item) -> &mut BurnerMinerGroup {
		self.groups.entry(ore.clone()).or_default()
	}

	pub fn add_miner(&mut self, ore: &Item) -> bool {
		self.group_mut(ore).add_miner()
	}

	pub fn remove_miner(&mut self, ore: &Item) -> bool {
		self.group_mut(ore).remove_miner()
	}

	/// Transfers as much coal from `inventory` into the `ore` miner group as fits
	/// (up to `FUEL_CAPACITY_PER_MINER` per assigned miner). Returns coal fed.
	pub fn feed_coal(&mut self, ore: &Item, inventory: &mut Inventory) -> f32 {
		let space = self.group_mut(ore).space_remaining();
		if space <= 0.0 {
			return 0.0;
		}

		let coal_item = Item::new("coal", ItemType::NONE);
		let available_coal = inventory.get(&coal_item).unwrap_or(0.0).max(0.0);
		let to_transfer = available_coal.min(space);
		if to_transfer <= 0.0 {
			return 0.0;
		}

		if let Some(inv_coal) = inventory.by_item.get_mut(&coal_item) {
			*inv_coal = (*inv_coal - to_transfer).max(0.0);
		}

		self.group_mut(ore).coal_stored += to_transfer;
		to_transfer
	}

	/// Steps all burner miner groups for `dt` seconds.
	pub fn step(&mut self, dt: f32, inventory: &mut Inventory) {
		if dt <= 0.0 || !dt.is_finite() {
			return;
		}

		for (ore, group) in self.groups.iter_mut() {
			group.step(dt, ore, inventory);
		}
	}
}

// endregion

// ============================================================================================== //