// Factorium - crates/sim/src/lib.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub mod building_space;
pub mod day_night;
pub mod feed_automation;
pub mod furnaces;
pub mod inventory;
pub mod miners;
pub mod natural_resources;
pub mod queue;
pub mod storage;
pub mod utils;

use building_space::BuildingSpaceSystem;
use day_night::DayNightCycle;
use feed_automation::FeedAutomationSystem;
use furnaces::StoneFurnaceSystem;
use inventory::{Inventory, Item, ItemType, RecipeBook};
use miners::BurnerMinerSystem;
use natural_resources::NaturalResourceSystem;
use queue::{ActionKind, QueuedAction};
use storage::StorageSystem;

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

pub const MACHINE_TILE_FOOTPRINT: u32 = 4;

// endregion

// ============================================================================================== //
// region: struct FactoryState
// ============================================================================================== //

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FactoryState {
	pub recipe_book: RecipeBook,
	pub inventory: Inventory,
	pub action_queue: VecDeque<QueuedAction>,
	pub burner_miners: BurnerMinerSystem,
	pub stone_furnaces: StoneFurnaceSystem,
	pub natural_resources: NaturalResourceSystem,
	pub building_space: BuildingSpaceSystem,
	pub feed_automation: FeedAutomationSystem,
	pub storage: StorageSystem,
	pub day_night: DayNightCycle,

	/// Seconds elapsed since last update (for offline/catch-up ticks)
	pub accumulated_seconds: f64,
}

impl Default for FactoryState {
	fn default() -> Self {
		let recipe_book: RecipeBook = RecipeBook::from_embedded_json().unwrap();
		let mut inventory = Inventory::from_recipe_book(&recipe_book);
		let natural_resources = NaturalResourceSystem::new();
		let mut building_space = BuildingSpaceSystem::new();
		let storage = StorageSystem::new();

		let resolver = |id: &str| {
			recipe_book
				.all_items
				.iter()
				.find(|item| item.id == id)
				.cloned()
				.unwrap_or_else(|| Item::new(id, ItemType::NONE))
		};
		building_space.generate_initial_map(&mut inventory, resolver);

		Self {
			inventory,
			recipe_book,
			action_queue: VecDeque::new(),
			burner_miners: BurnerMinerSystem::default(),
			stone_furnaces: StoneFurnaceSystem::default(),
			natural_resources,
			building_space,
			feed_automation: FeedAutomationSystem::default(),
			storage,
			day_night: DayNightCycle::default(),
			accumulated_seconds: 0.0,
		}
	}
}

impl FactoryState {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn resolve_item_by_id(&self, item_id: &str) -> Item {
		self.recipe_book
			.all_items
			.iter()
			.find(|item| item.id == item_id)
			.cloned()
			.unwrap_or_else(|| Item::new(item_id, ItemType::NONE))
	}

	fn collect_known_items(&self) -> Vec<Item> {
		self.recipe_book.all_items.iter().cloned().collect()
	}

	fn resolve_from_slice(items: &[Item], id: &str) -> Item {
		items
			.iter()
			.find(|item| item.id == id)
			.cloned()
			.unwrap_or_else(|| Item::new(id, ItemType::NONE))
	}

	/// Advance simulation by `dt_seconds` (clamped for safety).
	pub fn step(&mut self, dt_seconds: f64) {
		if dt_seconds <= 0.0 || !dt_seconds.is_finite() {
			return;
		}
		let dt = dt_seconds.min(86_400.0);
		let dt_f32 = dt as f32;

		self.accumulated_seconds += dt;
		self.day_night.step(dt);

		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);

		self.burner_miners.step(dt_f32, &mut self.inventory);
		self.stone_furnaces
			.step(dt_f32, &self.recipe_book, &mut self.inventory, resolver);
		self.feed_automation.step(
			dt_f32,
			&self.recipe_book,
			&mut self.inventory,
			&mut self.burner_miners,
			&mut self.stone_furnaces,
			resolver,
		);
		self.building_space
			.step(dt_f32, &mut self.inventory, resolver);
		self.step_queue(dt);
		self.storage.clamp_inventory(&mut self.inventory);
	}

	pub fn enqueue_mine(&mut self, item: Item) {
		self.action_queue.push_back(QueuedAction::new_mine(item));
	}

	pub fn can_craft(&self, item: &Item) -> bool {
		let Some(recipe) = self.recipe_book.get(item) else {
			return false;
		};
		if recipe.requires.is_empty() {
			return false;
		}
		let current_out = self.inventory.get(&recipe.output_item).unwrap_or(0.0);
		let max_out = self.storage.max_capacity(&recipe.output_item.id);
		if current_out + recipe.produces > max_out {
			return false;
		}

		for (req_item, req_amount) in &recipe.requires {
			let have = self.inventory.get(req_item).unwrap_or(0.0);
			if have < *req_amount {
				return false;
			}
		}
		true
	}

	pub fn enqueue_craft(&mut self, item: &Item) -> bool {
		if !self.can_craft(item) {
			return false;
		}
		let Some(recipe) = self.recipe_book.get(item).cloned() else {
			return false;
		};

		for (req_item, req_amount) in &recipe.requires {
			let current = self.inventory.by_item.entry(req_item.clone()).or_insert(0.0);
			*current -= *req_amount;
		}

		self.action_queue.push_back(QueuedAction::new_craft(
			recipe.output_item,
			recipe.time,
			recipe.produces,
		));
		true
	}

	pub fn enqueue_natural_resource(&mut self, resource_id: &str) -> bool {
		let Some(def) = self.natural_resources.get(resource_id).cloned() else {
			return false;
		};

		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);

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

	pub fn step_queue(&mut self, dt_seconds: f64) {
		let mut remaining_dt = dt_seconds.max(0.0) as f32;
		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);

		while remaining_dt > 0.0 {
			let Some(front) = self.action_queue.front_mut() else {
				break;
			};

			let time_left = (front.duration - front.elapsed).max(0.0);
			if remaining_dt < time_left {
				front.elapsed += remaining_dt;
				remaining_dt = 0.0;
			} else {
				remaining_dt -= time_left;
				let completed = self.action_queue.pop_front().unwrap();

				match completed.kind {
					ActionKind::Mine { item, amount } => {
						self.inventory.add(&item, amount);
					}
					ActionKind::Craft { output_item, amount } => {
						self.inventory.add(&output_item, amount);
					}
					ActionKind::NaturalResource { resource_id, .. } => {
						let freed_tiles = self.building_space.footprint(&resource_id);
						self.building_space.free(freed_tiles);
						self.natural_resources
							.grant_yields(&resource_id, &mut self.inventory, resolver);
					}
				}
			}
		}
	}

	// Burner Miners
	pub fn can_add_burner_miner(&self) -> bool {
		let drill_item = self.resolve_item_by_id("burner-mining-drill");
		self.inventory.get(&drill_item).unwrap_or(0.0) >= 1.0
			&& self.building_space.can_allocate(MACHINE_TILE_FOOTPRINT)
	}

	pub fn add_burner_miner(&mut self, ore: &Item) -> bool {
		if !self.can_add_burner_miner() {
			return false;
		}
		if !self.building_space.allocate(MACHINE_TILE_FOOTPRINT) {
			return false;
		}
		let drill_item = self.resolve_item_by_id("burner-mining-drill");
		if let Some(v) = self.inventory.by_item.get_mut(&drill_item) {
			*v = (*v - 1.0).max(0.0);
		}
		self.burner_miners.group_mut(ore).count += 1;
		true
	}

	pub fn remove_burner_miner(&mut self, ore: &Item) -> bool {
		let removed = {
			let group = self.burner_miners.group_mut(ore);
			if group.count == 0 {
				false
			} else {
				group.count -= 1;
				group.coal_stored = group.coal_stored.min(group.max_coal_capacity());
				true
			}
		};
		if !removed {
			return false;
		}
		self.building_space.free(MACHINE_TILE_FOOTPRINT);
		let drill_item = self.resolve_item_by_id("burner-mining-drill");
		self.inventory.add(&drill_item, 1.0);
		self.storage.clamp_inventory(&mut self.inventory);
		true
	}

	pub fn feed_burner_miners(&mut self, ore: &Item) -> f32 {
		self.burner_miners.feed_coal(ore, &mut self.inventory)
	}

	// Stone Furnaces
	pub fn can_add_stone_furnace(&self, product_id: &str) -> bool {
		let lookup = self.resolve_item_by_id(product_id);
		if self.recipe_book.get(&lookup).is_none() {
			return false;
		}
		let furnace_item = self.resolve_item_by_id("stone-furnace");
		self.inventory.get(&furnace_item).unwrap_or(0.0) >= 1.0
			&& self.building_space.can_allocate(MACHINE_TILE_FOOTPRINT)
	}

	pub fn add_stone_furnace(&mut self, product_id: &str) -> bool {
		if !self.can_add_stone_furnace(product_id) {
			return false;
		}
		if !self.building_space.allocate(MACHINE_TILE_FOOTPRINT) {
			return false;
		}
		let furnace_item = self.resolve_item_by_id("stone-furnace");
		if let Some(v) = self.inventory.by_item.get_mut(&furnace_item) {
			*v = (*v - 1.0).max(0.0);
		}
		self.stone_furnaces.group_mut(product_id).count += 1;
		true
	}

	pub fn remove_stone_furnace(&mut self, product_id: &str) -> bool {
		let removed = {
			let group = self.stone_furnaces.group_mut(product_id);
			if group.count == 0 {
				false
			} else {
				group.count -= 1;
				group.coal_stored = group.coal_stored.min(group.max_coal_capacity());
				group.input_stored = group.input_stored.min(group.max_input_capacity());
				true
			}
		};
		if !removed {
			return false;
		}
		self.building_space.free(MACHINE_TILE_FOOTPRINT);
		let furnace_item = self.resolve_item_by_id("stone-furnace");
		self.inventory.add(&furnace_item, 1.0);
		self.storage.clamp_inventory(&mut self.inventory);
		true
	}

	pub fn feed_stone_furnaces(&mut self, product_id: &str) -> f32 {
		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);
		self.stone_furnaces
			.feed(product_id, &self.recipe_book, &mut self.inventory, resolver)
	}

	// Radars
	pub fn can_place_radar(&self) -> bool {
		let radar_item = self.resolve_item_by_id("radar");
		self.inventory.get(&radar_item).unwrap_or(0.0) >= 1.0
			&& self
				.building_space
				.can_allocate(building_space::RADAR_TILE_FOOTPRINT)
	}

	pub fn place_radar(&mut self) -> bool {
		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);
		self.building_space
			.place_radar(&mut self.inventory, resolver)
	}

	pub fn remove_radar(&mut self) -> bool {
		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);
		let ok = self
			.building_space
			.remove_radar(&mut self.inventory, resolver);
		if ok {
			self.storage.clamp_inventory(&mut self.inventory);
		}
		ok
	}

	// Storage Chests
	pub fn can_place_chest(&self, chest_id: &str) -> bool {
		if !matches!(chest_id, "wooden-chest" | "iron-chest" | "steel-chest") {
			return false;
		}
		let chest_item = self.resolve_item_by_id(chest_id);
		self.inventory.get(&chest_item).unwrap_or(0.0) >= 1.0
			&& self
				.building_space
				.can_allocate(storage::CHEST_TILE_FOOTPRINT)
	}

	pub fn place_chest(&mut self, chest_id: &str) -> bool {
		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);
		self.storage.place_chest(
			chest_id,
			&mut self.inventory,
			&mut self.building_space,
			resolver,
		)
	}

	pub fn remove_chest(&mut self, chest_id: &str) -> bool {
		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);
		let ok = self.storage.remove_chest(
			chest_id,
			&mut self.inventory,
			&mut self.building_space,
			resolver,
		);
		if ok {
			self.storage.clamp_inventory(&mut self.inventory);
		}
		ok
	}

	// Feed Automation
	pub fn can_add_feed_logistics(&self, loader_id: &str) -> bool {
		let Some(tile_cost) = FeedAutomationSystem::loader_tile_cost(loader_id) else {
			return false;
		};
		let loader_item = self.resolve_item_by_id(loader_id);
		self.inventory.get(&loader_item).unwrap_or(0.0) >= 1.0
			&& self.building_space.can_allocate(tile_cost)
	}

	pub fn add_feed_logistics(&mut self, row_id: &str, loader_id: &str) -> bool {
		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);
		self.feed_automation.add_loader(
			row_id,
			loader_id,
			&mut self.inventory,
			&mut self.building_space,
			resolver,
		)
	}

	pub fn remove_feed_logistics(&mut self, row_id: &str, loader_id: &str) -> bool {
		let known_items = self.collect_known_items();
		let resolver = |id: &str| Self::resolve_from_slice(&known_items, id);
		let ok = self.feed_automation.remove_loader(
			row_id,
			loader_id,
			&mut self.inventory,
			&mut self.building_space,
			resolver,
		);
		if ok {
			self.storage.clamp_inventory(&mut self.inventory);
		}
		ok
	}
}
// endregion
// ============================================================================================== //