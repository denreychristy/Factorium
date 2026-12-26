// Factorium - crates/core/src/lib.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use serde::{Deserialize, Serialize};

pub mod inventory;
pub mod item;
pub mod rng;

use inventory::*;
use item::*;
use rng::*;

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: struct GameState
// ============================================================================================== //

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GameState {
	// Game Metrics
	pub current_game_time: f64,
	pub rng: DeterministicRng,

	// Player
	pub inventory: Inventory,

	// Other
}

impl Default for GameState {
	fn default() -> Self {
		Self::new(0)
	}
}

impl GameState {
	pub fn new(seed: u64) -> Self {
		Self {
			current_game_time: 0.0,
			rng: DeterministicRng::new(seed),
			inventory: Inventory::new(),
		}
	}

	pub fn update(&mut self, delta_time: f64) {
		self.current_game_time += delta_time;

		self.inventory.update(self.current_game_time, &mut self.rng);
	}

	pub fn get_inventory_quantity(&self, item: &Item) -> f64 {
		self.inventory.get_quantity(&item)
	}

	pub fn add_item_to_hand_craft_queue(&mut self, item: &Item) {
		self.inventory.add_item_to_hand_craft_queue(item, self.current_game_time);
	}
	
	pub fn hand_craft_queue_length(&self) -> usize {
		self.inventory.length()
	}

	pub fn hand_craft_queue_count_for(&self, item: &Item) -> usize {
        self.inventory
            .hand_craft_queue
            .iter()
            .filter(
				|task|
				task.item == *item
			)
            .count()
    }

	pub fn active_craft_progress(&mut self, item: &Item) -> Option<f64> {
		let front = self.inventory.hand_craft_queue.front()?;
		if &front.item != item { return None; };

		let elapsed = (self.current_game_time - front.start_time).max(0.0);
		Some((elapsed / front.item.time()).clamp(0.0, 1.0))
	}
}

// endregion

// ============================================================================================== //