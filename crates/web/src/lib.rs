use factorium_sim::inventory::{Item, ItemType};
use factorium_sim::FactoryState;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct CatalogItemDto {
	id: String,
	name: String,
	category: Option<String>,
	item_type: String,
	has_recipe: bool,
}

#[wasm_bindgen]
pub struct GameEngine {
	state: FactoryState,
}

#[wasm_bindgen]
impl GameEngine {
	#[wasm_bindgen(constructor)]
	pub fn new() -> Self {
		Self {
			state: FactoryState::new(),
		}
	}

	fn resolve_item(&self, item_id: &str) -> Item {
		self.state.resolve_item_by_id(item_id)
	}

	pub fn step(&mut self, dt_seconds: f64) {
		self.state.step(dt_seconds);
	}

	pub fn catalog_items_json(&self) -> String {
		let mut items: Vec<CatalogItemDto> = self
			.state
			.recipe_book
			.by_output
			.values()
			.map(|recipe| {
				let item_type_str = match recipe.output_item.item_type {
					ItemType::MACHINERY => "Machinery",
					ItemType::NONE => "None",
				};
				CatalogItemDto {
					id: recipe.output_item.id.clone(),
					name: recipe.name.clone(),
					category: recipe.category.clone(),
					item_type: item_type_str.to_string(),
					has_recipe: !recipe.requires.is_empty(),
				}
			})
			.collect();
		items.sort_by(|a, b| a.name.cmp(&b.name));
		serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string())
	}

	pub fn item_quantity_text(&self, item_id: &str) -> String {
		let item = self.resolve_item(item_id);
		let qty = self.state.inventory.get(&item).unwrap_or(0.0);
		if (qty - qty.round()).abs() < 1e-4 {
			format!("{}", qty.round() as i64)
		} else {
			format!("{:.2}", qty)
		}
	}

	pub fn item_capacity(&self, item_id: &str) -> u32 {
		self.state.storage.max_capacity(item_id).round() as u32
	}

	pub fn mine_item(&mut self, item_id: &str) {
		let item = self.resolve_item(item_id);
		self.state.enqueue_mine(item);
	}

	pub fn can_craft_item(&self, item_id: &str) -> bool {
		let item = self.resolve_item(item_id);
		self.state.can_craft(&item)
	}

	pub fn craft_item(&mut self, item_id: &str) -> bool {
		let item = self.resolve_item(item_id);
		self.state.enqueue_craft(&item)
	}

	pub fn trigger_natural_resource(&mut self, resource_id: &str) -> bool {
		self.state.enqueue_natural_resource(resource_id)
	}

	pub fn queue_len(&self) -> usize {
		self.state.action_queue.len()
	}

	pub fn active_action_status(&self) -> String {
		let Some(front) = self.state.action_queue.front() else {
			return "Idle (0 queued)".to_string();
		};

		let pct = ((front.elapsed / front.duration).clamp(0.0, 1.0) * 100.0).round() as u32;
		format!(
			"Action in progress ({pct}%) — {} in queue",
			self.state.action_queue.len()
		)
	}

	// Burner Miners
	pub fn can_add_burner_miner(&self, _ore_id: &str) -> bool {
		self.state.can_add_burner_miner()
	}

	pub fn add_burner_miner(&mut self, ore_id: &str) -> bool {
		let ore = self.resolve_item(ore_id);
		self.state.add_burner_miner(&ore)
	}

	pub fn remove_burner_miner(&mut self, ore_id: &str) -> bool {
		let ore = self.resolve_item(ore_id);
		self.state.remove_burner_miner(&ore)
	}

	pub fn feed_burner_miners(&mut self, ore_id: &str) -> f32 {
		let ore = self.resolve_item(ore_id);
		self.state.feed_burner_miners(&ore)
	}

	pub fn burner_miner_count(&self, ore_id: &str) -> u32 {
		let ore = self.resolve_item(ore_id);
		self.state
			.burner_miners
			.group(&ore)
			.map(|g| g.count)
			.unwrap_or(0)
	}

	pub fn burner_miner_fuel_text(&self, ore_id: &str) -> String {
		let ore = self.resolve_item(ore_id);
		match self.state.burner_miners.group(&ore) {
			Some(g) => format!("{:.0}/{:.0} coal", g.coal_stored, g.max_coal_capacity()),
			None => "0/0 coal".to_string(),
		}
	}

	// Stone Furnaces
	pub fn can_add_stone_furnace(&self, product_id: &str) -> bool {
		self.state.can_add_stone_furnace(product_id)
	}

	pub fn add_stone_furnace(&mut self, product_id: &str) -> bool {
		self.state.add_stone_furnace(product_id)
	}

	pub fn remove_stone_furnace(&mut self, product_id: &str) -> bool {
		self.state.remove_stone_furnace(product_id)
	}

	pub fn feed_stone_furnaces(&mut self, product_id: &str) -> f32 {
		self.state.feed_stone_furnaces(product_id)
	}

	pub fn stone_furnace_count(&self, product_id: &str) -> u32 {
		self.state
			.stone_furnaces
			.group(product_id)
			.map(|g| g.count)
			.unwrap_or(0)
	}

	pub fn stone_furnace_fuel_text(&self, product_id: &str) -> String {
		let input_label = match product_id {
			"stone-brick" => "stone",
			"iron-plate" => "iron ore",
			"copper-plate" => "copper ore",
			"steel-plate" => "iron plate",
			_ => "input",
		};
		match self.state.stone_furnaces.group(product_id) {
			Some(g) => format!(
				"{:.0}/{:.0} coal | {:.0}/{:.0} {}",
				g.coal_stored,
				g.max_coal_capacity(),
				g.input_stored,
				g.max_input_capacity(),
				input_label
			),
			None => format!("0/0 coal | 0/0 {}", input_label),
		}
	}

	// Building Space & Radars
	pub fn building_space(&self) -> u32 {
		self.state.building_space.available_tiles
	}

	pub fn can_place_radar(&self) -> bool {
		self.state.can_place_radar()
	}

	pub fn place_radar(&mut self) -> bool {
		self.state.place_radar()
	}

	pub fn remove_radar(&mut self) -> bool {
		self.state.remove_radar()
	}

	pub fn radar_count(&self) -> u32 {
		self.state.building_space.placed_radars
	}

	pub fn radar_status_text(&self) -> String {
		self.state.building_space.status_text()
	}

	// Storage Chests
	pub fn can_place_chest(&self, chest_id: &str) -> bool {
		self.state.can_place_chest(chest_id)
	}

	pub fn place_chest(&mut self, chest_id: &str) -> bool {
		self.state.place_chest(chest_id)
	}

	pub fn remove_chest(&mut self, chest_id: &str) -> bool {
		self.state.remove_chest(chest_id)
	}

	pub fn chest_count(&self, chest_id: &str) -> u32 {
		self.state.storage.chest_count(chest_id)
	}

	// Feed Automation
	pub fn can_add_feed_logistics(&self, _row_id: &str, loader_id: &str) -> bool {
		self.state.can_add_feed_logistics(loader_id)
	}

	pub fn add_feed_logistics(&mut self, row_id: &str, loader_id: &str) -> bool {
		self.state.add_feed_logistics(row_id, loader_id)
	}

	pub fn remove_feed_logistics(&mut self, row_id: &str, loader_id: &str) -> bool {
		self.state.remove_feed_logistics(row_id, loader_id)
	}

	pub fn feed_logistics_count(&self, row_id: &str, loader_id: &str) -> u32 {
		self.state.feed_automation.count(row_id, loader_id)
	}

	// Day / Night Cycle
	pub fn time_of_day(&self) -> f64 {
		self.state.day_night.time_of_day
	}
}