// Factorium - crates/sim/src/lib.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub mod inventory;
pub mod miners;
pub mod natural_resources;
pub mod queue;
pub mod utils;

use inventory::{Inventory, Item, ItemType, RecipeBook};
use miners::{BurnerMinerSystem};
use natural_resources::{NaturalResourceSystem};
use queue::{ActionKind, QueuedAction};

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: struct FactoryState
// ============================================================================================== //

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FactoryState {
	pub recipe_book: RecipeBook,
	pub inventory: Inventory,
	pub action_queue: VecDeque<QueuedAction>,

	pub natural_resources: NaturalResourceSystem,

	pub burner_miners: BurnerMinerSystem,

	/// Seconds elapsed since last update (for offline/catch-up ticks)
	pub accumulated_seconds: f64
}

impl Default for FactoryState {
	fn default() -> Self {
		let recipe_book: RecipeBook = RecipeBook::from_embedded_json().unwrap();
		let mut inventory = Inventory::from_recipe_book(&recipe_book);
		let natural_resources = NaturalResourceSystem::new();
		natural_resources.seed_initial_inventory(&mut inventory);

		Self {
			inventory,
			recipe_book,
			action_queue: VecDeque::new(),

			natural_resources,

			burner_miners: BurnerMinerSystem::default(),

			accumulated_seconds: 0.0,
		}
	}
}

impl FactoryState {
	pub fn new() -> Self {
		Self::default()
	}

	/// Advance simulation by `dt_seconds` (clamped for safety).
	pub fn step(&mut self, dt_seconds: f64) {
		if dt_seconds <= 0.0 {
			return;
		}
		// Cap single-step jump (e.g. 24h) or handle offline catch-up explicitly
		let dt = dt_seconds.min(86_400.0);

		self.accumulated_seconds += dt;
		self.burner_miners.step(dt as f32, &mut self.inventory);
		self.step_queue(dt);
	}

	pub fn enqueue_natural_resource(&mut self, resource_id: &str) -> bool {
		let Some(def) = self.natural_resources.get(resource_id).cloned() else {
			return false;
		};

		let book_ref = &self.recipe_book;
		let resolver = |id: &str| {
			book_ref
				.all_items
				.iter()
				.find(|item| item.id == id)
				.cloned()
				.unwrap_or_else(|| Item::new(id, ItemType::NONE))
		};

		if !self
			.natural_resources
			.try_consume_resource(&def.id, 1.0, &mut self.inventory, resolver)
		{
			return false;
		}

		self.action_queue.push_back(QueuedAction {
			kind: ActionKind::NaturalResource {
				resource_id: def.id,
				label: def.action_label,
				target_name: def.name,
			},
			elapsed: 0.0,
			duration: def.duration,
		});
		true
	}

	pub fn enqueue_mine(&mut self, item: Item) {
		self.action_queue.push_back(QueuedAction::new_mine(item));
	}

	/// Enqueues a craft action if a recipe exists for `item`.
	/// (Consume ingredients here or when starting if you want to enforce recipe costs.)
	pub fn enqueue_craft(&mut self, item: &Item) -> bool {
		let Some(recipe) = self.recipe_book.get(item) else {
			return false;
		};

		// Optional: verify & deduct ingredients from self.inventory before enqueueing
		for (req_item, req_amount) in &recipe.requires {
			let have = self.inventory.get(req_item).unwrap_or(0.0);
			if have < *req_amount {
				return false;
			}
		}
		for (req_item, req_amount) in &recipe.requires {
			let current = self.inventory.by_item.entry(req_item.clone()).or_insert(0.0);
			*current -= *req_amount;
		}

		self.action_queue.push_back(QueuedAction::new_craft(
			recipe.output_item.clone(),
			recipe.time,
			recipe.produces,
		));
		true
	}

	pub fn step_queue(&mut self, dt_seconds: f64) {
		let mut remaining_dt = dt_seconds.max(0.0) as f32;

		while remaining_dt > 0.0 {
			let Some(front) = self.action_queue.front_mut() else {
				break;
			};

			let time_left = (front.duration - front.elapsed).max(0.0);
			if remaining_dt < time_left {
				front.elapsed += remaining_dt;
				remaining_dt = 0.0;
			} else {
				// Action finishes during this tick; carry leftover time into the next action
				remaining_dt -= time_left;
				let completed = self.action_queue.pop_front().unwrap();
				match completed.kind {
					ActionKind::NaturalResource { resource_id, .. } => {
						let book_ref = &self.recipe_book;
						self.natural_resources.grant_yields(
							&resource_id,
							&mut self.inventory,
							|id| {
								book_ref
									.all_items
									.iter()
									.find(|item| item.id == id)
									.cloned()
									.unwrap_or_else(|| Item::new(id, ItemType::NONE))
							},
						);
					}

					ActionKind::Mine { item, amount } => {
						self.inventory.add(&item, amount);
					}

					ActionKind::Craft { output_item, amount } => {
						self.inventory.add(&output_item, amount);
					}
				}
			}
		}
	}

	// Miners
	pub fn add_burner_miner(&mut self, ore: &Item) -> bool {
		self.burner_miners.add_miner(ore)
	}

	pub fn remove_burner_miner(&mut self, ore: &Item) -> bool {
		self.burner_miners.remove_miner(ore)
	}

	pub fn feed_burner_miners(&mut self, ore: &Item) -> f32 {
		self.burner_miners.feed_coal(ore, &mut self.inventory)
	}
}

// endregion

// ============================================================================================== //