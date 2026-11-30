
use wasm_bindgen::prelude::*;

use factorium_sim::FactoryState;
use factorium_sim::inventory::{Item, ItemType};
use factorium_sim::queue::{ActionKind};

#[wasm_bindgen]
pub struct GameEngine {
	state: FactoryState,
}

#[wasm_bindgen]
impl GameEngine {
	#[wasm_bindgen(constructor)]
	pub fn new() -> Self {
		console_error_panic_hook::set_once();
		
		Self {
			state: FactoryState::new(),
		}
	}

	pub fn step(&mut self, dt_seconds: f64) {
		self.state.step(dt_seconds);
	}

	pub fn get_state(&self) -> Result<JsValue, JsValue> {
		serde_wasm_bindgen::to_value(&self.state).map_err(|e| JsValue::from_str(&e.to_string()))
	}

	pub fn save_json(&self) -> Result<String, JsValue> {
		serde_json::to_string(&self.state).map_err(|e| JsValue::from_str(&e.to_string()))
	}

	pub fn load_json(&mut self, json: &str) -> Result<(), JsValue> {
		self.state =
			serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
		Ok(())
	}

	fn resolve_item(&self, item_id: &str) -> Item {
		self.state
			.recipe_book
			.all_items
			.iter()
			.find(|item| item.id == item_id)
			.cloned()
			.unwrap_or_else(|| Item::new(item_id, ItemType::NONE))
	}

	pub fn item_quantity_text(&self, item_id: &str) -> String {
		let item = self.resolve_item(item_id);
		self.state.inventory.get_scientific_notation_string(&item)
	}

	// Player actions
	pub fn mine_item(&mut self, item_id: &str) {
        let item = self.resolve_item(item_id);
        self.state.enqueue_mine(item);
    }

    pub fn craft_item(&mut self, item_id: &str) -> bool {
        let item = self.resolve_item(item_id);
        self.state.enqueue_craft(&item)
    }

    pub fn queue_len(&self) -> usize {
        self.state.action_queue.len()
    }

    pub fn active_action_status(&self) -> String {
        let Some(front) = self.state.action_queue.front() else {
            return "Idle (0 queued)".to_string();
        };

        let label = match &front.kind {
            ActionKind::Mine { item, .. } => format!("Mining {}", item.id),
            ActionKind::Craft { output_item, .. } => {
                format!("Crafting {}", output_item.id)
            },
			ActionKind::NaturalResource {
				label,
				target_name,
				..
			} => format!("{label} {target_name}"),
        };

        let pct = ((front.elapsed / front.duration).clamp(0.0, 1.0) * 100.0).round() as u32;
        format!("{label} ({pct}%) — {} in queue", self.state.action_queue.len())
    }

	// Natural Resources
	pub fn trigger_natural_resource(&mut self, resource_id: &str) -> bool {
		self.state.enqueue_natural_resource(resource_id)
	}

	// Miners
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
}