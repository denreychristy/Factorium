// Factorium - Natural Resources

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::inventory::{Inventory, Item, ItemType};

// endregion

// ============================================================================================== //
// region: Constants & Types
// ============================================================================================== //

pub const DEFAULT_NATURAL_RESOURCE_QTY: f32 = 100.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YieldRange {
	pub item_id: String,
	pub min: f32,
	pub max: f32,
}

impl YieldRange {
	pub fn fixed(item_id: &str, amount: f32) -> Self {
		Self {
			item_id: item_id.to_string(),
			min: amount,
			max: amount,
		}
	}

	pub fn range(item_id: &str, min: f32, max: f32) -> Self {
		Self {
			item_id: item_id.to_string(),
			min,
			max,
		}
	}

	pub fn roll(&self, rng_state: &mut u64) -> f32 {
		if (self.max - self.min).abs() < f32::EPSILON {
			return self.min;
		}
		// Simple xorshift64* for deterministic-free, zero-dependency Wasm/native rolls
		*rng_state ^= *rng_state << 13;
		*rng_state ^= *rng_state >> 7;
		*rng_state ^= *rng_state << 17;
		let t = ((*rng_state as f64) / (u64::MAX as f64)) as f32;
		self.min + t.clamp(0.0, 1.0) * (self.max - self.min)
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NaturalResourceDef {
	pub id: String,
	pub name: String,
	pub action_label: String,
	pub duration: f32,
	pub yields: Vec<YieldRange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NaturalResourceSystem {
	pub defs: HashMap<String, NaturalResourceDef>,
	pub rng_state: u64,
}

impl Default for NaturalResourceSystem {
	fn default() -> Self {
		Self::new()
	}
}

impl NaturalResourceSystem {
	pub fn new() -> Self {
		let list = vec![
			NaturalResourceDef {
				id: "trees".to_string(),
				name: "Trees".to_string(),
				action_label: "Clear".to_string(),
				duration: 0.55,
				yields: vec![YieldRange::fixed("wood", 4.0)],
			},
			NaturalResourceDef {
				id: "dead-trees".to_string(),
				name: "Dead Trees".to_string(),
				action_label: "Clear".to_string(),
				duration: 0.5,
				yields: vec![YieldRange::fixed("wood", 2.0)],
			},
			NaturalResourceDef {
				id: "big-rocks".to_string(),
				name: "Big Rocks".to_string(),
				action_label: "Clear".to_string(),
				duration: 2.0,
				yields: vec![YieldRange::fixed("stone", 20.0)],
			},
			NaturalResourceDef {
				id: "huge-rocks".to_string(),
				name: "Huge Rocks".to_string(),
				action_label: "Clear".to_string(),
				duration: 3.0,
				yields: vec![
					YieldRange::range("stone", 24.0, 50.0),
					YieldRange::range("coal", 24.0, 50.0),
				],
			},
			NaturalResourceDef {
				id: "big-sandy-rocks".to_string(),
				name: "Big Sandy Rocks".to_string(),
				action_label: "Clear".to_string(),
				duration: 2.0,
				yields: vec![YieldRange::range("stone", 19.0, 25.0)],
			},
			NaturalResourceDef {
				id: "water".to_string(),
				name: "Water".to_string(),
				action_label: "Fill".to_string(),
				duration: 1.0,
				// Filling water clears/fills the water space rather than producing water items
				yields: vec![],
			},
		];

		let mut defs = HashMap::with_capacity(list.len());
		for def in list {
			defs.insert(def.id.clone(), def);
		}

		Self {
			defs,
			rng_state: 0x9E37_79B9_7F4A_7C15,
		}
	}

	pub fn get(&self, id: &str) -> Option<&NaturalResourceDef> {
		self.defs.get(id)
	}

	/// Seeds each natural resource at 100 in `inventory` for a new game.
	pub fn seed_initial_inventory(&self, inventory: &mut Inventory) {
		for id in self.defs.keys() {
			let item = Item::new(id.as_str(), ItemType::NONE);
			inventory
				.by_item
				.insert(item, DEFAULT_NATURAL_RESOURCE_QTY);
		}
	}

	/// Subtracts `amount` from `resource_id` in `inventory` if at least `amount` is available.
	pub fn try_consume_resource(
		&self,
		resource_id: &str,
		amount: f32,
		inventory: &mut Inventory,
		resolve_item: impl Fn(&str) -> Item,
	) -> bool {
		let item = resolve_item(resource_id);
		let current = inventory.get(&item).unwrap_or(0.0);
		if current < amount {
			return false;
		}
		if let Some(entry) = inventory.by_item.get_mut(&item) {
			*entry = (*entry - amount).max(0.0);
		}
		true
	}

	/// Grants yields for a completed natural resource action.
	pub fn grant_yields(
		&mut self,
		resource_id: &str,
		inventory: &mut Inventory,
		resolve_item: impl Fn(&str) -> Item,
	) {
		let Some(def) = self.defs.get(resource_id).cloned() else {
			return;
		};

		for y in &def.yields {
			let rolled = y.roll(&mut self.rng_state).round();
			if rolled > 0.0 {
				let target_item = resolve_item(&y.item_id);
				inventory.add(&target_item, rolled);
			}
		}
	}
}

// endregion

// ============================================================================================== //