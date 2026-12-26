// Factorium - crates/core/src/inventory.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use std::collections::{
	HashMap,
	VecDeque,
};

use serde::{
	Deserialize,
	Serialize
};

use crate::{item::*, rng::DeterministicRng};

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: struct HandCraftTask
// ============================================================================================== //

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct HandCraftTask {
	pub item: Item,
	pub start_time: f64,
}

// endregion

// ============================================================================================== //
// region: struct Inventory
// ============================================================================================== //

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Inventory {
	pub map: HashMap<Item, f64>,
	pub history: VecDeque<HashMap<Item, f64>>,
	pub last_history_update_time: f64,
	pub hand_craft_queue: VecDeque<HandCraftTask>,
}

impl Inventory {
	// ================================================== //
	// region: Constructors
	// ================================================== //

	pub fn new() -> Self {
		Inventory {
			map: HashMap::new(),
			history: VecDeque::with_capacity(30),
			last_history_update_time: 0.0,
			hand_craft_queue: VecDeque::new(),
		}
	}

	// endregion

	// ================================================== //
	// region: Get
	// ================================================== //

	pub fn get_quantity(&self, item: &Item) -> f64 {
		*self.map.get(item).unwrap_or(&0.0)
	}

	pub fn get_rate(&self, item: &Item) -> f64 {
		let option_history = self.history.front();
		
		if let Some(history) = option_history {
			let option_value = history.get(item);
			if let Some(value) = option_value {
				return value / 30.0;
			}
			return 0.0
		}
		
		0.0

	}

	pub fn length(&self) -> usize {
		self.map.len()
	}

	// endregion

	// ================================================== //
	// region: Set
	// ================================================== //

	pub fn add(&mut self, item: &Item, amount: f64) {
		if let Some(current_amount) = self.map.get_mut(item) {
			*current_amount += amount;
		}
		else {
			self.map.insert(*item, amount);
		}
	}

	pub fn add_item_products(&mut self, item: &Item, rng: &mut DeterministicRng) {
		for (product, amount) in &item.products(rng) {
			self.add(product, *amount)
		}
	}

	pub fn remove(&mut self, item: &Item, amount: f64) -> bool {
		if let Some(current_amount) = self.map.get_mut(item) {
			if *current_amount < amount { return false; }

			*current_amount -= amount;
			return true;
		}
		
		false
	}

	pub fn remove_item_ingredients(&mut self, item: &Item) -> bool {
		// Check available quantity for all ingredients first, return false if any item quantity is
		// insufficient.
		for (ingredient, amount) in item.ingredients() {
			if self.get_quantity(&ingredient) < amount { return false; }
		}

		// Otherwise, remove items
		for (ingredient, amount) in item.ingredients() {
			if let Some(current_amount) = self.map.get_mut(&ingredient) {
				*current_amount -= amount;
			}
		}

		true
	}

	pub fn craft_item(&mut self, item: &Item, rng: &mut DeterministicRng) -> bool {
		if !self.remove_item_ingredients(item) { return false; }

		self.add_item_products(item, rng);

		true
	}

	pub fn add_item_to_hand_craft_queue(
		&mut self,
		item: &Item,
		current_game_time: f64,
	) {
		if !self.remove_item_ingredients(item) {
			return;
		}
	
		let start_time = match self.hand_craft_queue.back() {
			Some(last_task) => last_task.start_time + last_task.item.time(),
			None => current_game_time,
		};
	
		self.hand_craft_queue.push_back(HandCraftTask {
			item: item.to_owned(),
			start_time,
		});
	}

	// endregion

	// ================================================== //

	pub fn update_history(&mut self, current_game_time: f64) {
		let elapsed_time = current_game_time - self.last_history_update_time;
		if (elapsed_time < 1.0) { return; }

		self.history.push_front(self.map.clone());
		self.last_history_update_time = current_game_time - (elapsed_time - 1.0);
	}

	pub fn check_hand_craft_queue(&mut self, current_game_time: f64, rng: &mut DeterministicRng) {
		let Some(current_task) = self.hand_craft_queue.front() else { return; };
		let time_since_task_started = current_game_time - current_task.start_time;
		let time_since_task_completed = time_since_task_started - current_task.item.time();

		if time_since_task_completed < 0.0 { return; }

		let item = current_task.item.clone();
		self.add_item_products(&item, rng);
		self.hand_craft_queue.pop_front();
		
		let Some(next_task) = self.hand_craft_queue.front_mut() else { return; };
		next_task.start_time = current_game_time - time_since_task_completed;
	}

	pub fn update(&mut self, current_game_time: f64, rng: &mut DeterministicRng) {
		self.update_history(current_game_time);
		self.check_hand_craft_queue(current_game_time, rng);
	}
}

// endregion

// ============================================================================================== //