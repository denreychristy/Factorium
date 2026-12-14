// Factorium - Building Space & Radars

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::inventory::{Inventory, Item, ItemType};

pub const INITIAL_MAP_TILES: u32 = 100 * 100; // 10,000 tiles
pub const RADAR_TILE_FOOTPRINT: u32 = 4;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingSpaceSystem {
	pub available_tiles: u32,
	pub footprints: HashMap<String, u32>,
	pub placed_radars: u32,
	/// Remaining seconds until the next radar discovery finishes (0.0 when scanning 1s/tile)
	pub radar_cooldown_remaining: f32,
	pub last_radar_finding: String,
	pub rng_state: u64,
}

impl Default for BuildingSpaceSystem {
	fn default() -> Self {
		Self::new()
	}
}

impl BuildingSpaceSystem {
	pub fn new() -> Self {
		let mut footprints = HashMap::new();
		footprints.insert("trees".to_string(), 4);
		footprints.insert("dead-trees".to_string(), 10);
		footprints.insert("big-rocks".to_string(), 9);
		footprints.insert("huge-rocks".to_string(), 25);
		footprints.insert("big-sandy-rocks".to_string(), 16);
		footprints.insert("water".to_string(), 1);
		footprints.insert("burner-mining-drill".to_string(), 4);
		footprints.insert("stone-furnace".to_string(), 4);
		footprints.insert("radar".to_string(), RADAR_TILE_FOOTPRINT);
		footprints.insert("transport-belt".to_string(), 1);
		footprints.insert("inserter".to_string(), 1);
		footprints.insert("rail".to_string(), 4);

		Self {
			available_tiles: INITIAL_MAP_TILES,
			footprints,
			placed_radars: 0,
			radar_cooldown_remaining: 0.0,
			last_radar_finding: "Idle".to_string(),
			rng_state: 0xD1B5_4A32_1984_2026,
		}
	}

	pub fn footprint(&self, id: &str) -> u32 {
		self.footprints.get(id).copied().unwrap_or(1)
	}

	fn next_u64(&mut self) -> u64 {
		let mut x = self.rng_state;
		x ^= x << 13;
		x ^= x >> 7;
		x ^= x << 17;
		self.rng_state = x;
		x
	}

	/// Generates natural resource counts on a new game so `available_tiles`
	/// (`building-space`) ends as close to `0` as possible.
	pub fn generate_initial_map(
		&mut self,
		inventory: &mut Inventory,
		resolve_item: impl Fn(&str) -> Item + Copy,
	) {
		let pool_ids = [
			"huge-rocks",      // 25
			"big-sandy-rocks", // 16
			"dead-trees",      // 10
			"big-rocks",       // 9
			"trees",           // 4
			"water",           // 1
		];

		let mut counts: HashMap<String, f32> = HashMap::new();
		for id in pool_ids {
			counts.insert(id.to_string(), 0.0);
		}

		let mut remaining = INITIAL_MAP_TILES;

		// Randomly pick from natural resources that fit in `remaining`
		while remaining > 0 {
			let fitting: Vec<&str> = pool_ids
				.iter()
				.copied()
				.filter(|id| self.footprint(id) <= remaining)
				.collect();

			if fitting.is_empty() {
				break;
			}

			let idx = (self.next_u64() as usize) % fitting.len();
			let chosen = fitting[idx];
			let cost = self.footprint(chosen);
			remaining -= cost;
			*counts.entry(chosen.to_string()).or_insert(0.0) += 1.0;
		}

		// Any 1..3 tile remainder can be filled with `water` (1 tile) to reach 0
		if remaining > 0 && self.footprint("water") == 1 {
			let water_count = remaining;
			remaining = 0;
			*counts.entry("water".to_string()).or_insert(0.0) += water_count as f32;
		}

		self.available_tiles = remaining;

		for (id, qty) in counts {
			let item = resolve_item(&id);
			inventory.by_item.insert(item, qty);
		}
		inventory.by_item.insert(
			Item::new("wood", ItemType::NONE),
			inventory.get(&Item::new("wood", ItemType::NONE)).unwrap_or(0.0),
		);
	}

	pub fn can_allocate(&self, tiles: u32) -> bool {
		self.available_tiles >= tiles
	}

	pub fn allocate(&mut self, tiles: u32) -> bool {
		if self.available_tiles < tiles {
			return false;
		}
		self.available_tiles -= tiles;
		true
	}

	pub fn free(&mut self, tiles: u32) {
		self.available_tiles = self.available_tiles.saturating_add(tiles);
	}

	pub fn place_radar(&mut self, inventory: &mut Inventory, resolve_item: impl Fn(&str) -> Item) -> bool {
		let radar_item = resolve_item("radar");
		if inventory.get(&radar_item).unwrap_or(0.0) < 1.0 {
			return false;
		}
		if !self.allocate(RADAR_TILE_FOOTPRINT) {
			return false;
		}
		if let Some(v) = inventory.by_item.get_mut(&radar_item) {
			*v = (*v - 1.0).max(0.0);
		}
		self.placed_radars += 1;
		if self.last_radar_finding == "Idle" {
			self.last_radar_finding = "Scanning (1 tile/s)".to_string();
		}
		true
	}

	pub fn remove_radar(&mut self, inventory: &mut Inventory, resolve_item: impl Fn(&str) -> Item) -> bool {
		if self.placed_radars == 0 {
			return false;
		}
		self.placed_radars -= 1;
		self.free(RADAR_TILE_FOOTPRINT);
		let radar_item = resolve_item("radar");
		inventory.add(&radar_item, 1.0);
		if self.placed_radars == 0 {
			self.radar_cooldown_remaining = 0.0;
			self.last_radar_finding = "Idle".to_string();
		}
		true
	}

	/// Advances radar scanning (`1` tile/sec per radar). When a discovery occurs,
	/// waits `N` seconds (where `N` is that feature's tile footprint) before discovering again.
	pub fn step(
		&mut self,
		dt: f32,
		inventory: &mut Inventory,
		resolve_item: impl Fn(&str) -> Item + Copy,
	) {
		if self.placed_radars == 0 || dt <= 0.0 || !dt.is_finite() {
			return;
		}

		// Scale scan rate by active radars (1 tile/sec per radar)
		let mut remaining_scan_budget = dt * (self.placed_radars as f32);

		while remaining_scan_budget > 0.0 {
			if self.radar_cooldown_remaining > 0.0 {
				if remaining_scan_budget < self.radar_cooldown_remaining {
					self.radar_cooldown_remaining -= remaining_scan_budget;
					remaining_scan_budget = 0.0;
				} else {
					remaining_scan_budget -= self.radar_cooldown_remaining;
					self.radar_cooldown_remaining = 0.0;
				}
				continue;
			}

			// 1 second of scanning discovers 1 tile
			if remaining_scan_budget < 1.0 {
				break;
			}
			remaining_scan_budget -= 1.0;

			// Roll between Building Space or a Natural Resource
			let roll = (self.next_u64() % 7) as usize;
			match roll {
				0 => {
					self.available_tiles += 1;
					self.radar_cooldown_remaining = 1.0;
					self.last_radar_finding = "Discovered +1 Building Space (1s wait)".to_string();
				}
				1 => self.record_resource_discovery("trees", "Trees", 4, inventory, resolve_item),
				2 => self.record_resource_discovery("dead-trees", "Dead Trees", 10, inventory, resolve_item),
				3 => self.record_resource_discovery("big-rocks", "Big Rocks", 9, inventory, resolve_item),
				4 => self.record_resource_discovery("huge-rocks", "Huge Rocks", 25, inventory, resolve_item),
				5 => self.record_resource_discovery("big-sandy-rocks", "Big Sandy Rocks", 16, inventory, resolve_item),
				_ => self.record_resource_discovery("water", "Water", 1, inventory, resolve_item),
			}
		}
	}

	fn record_resource_discovery(
		&mut self,
		id: &str,
		label: &str,
		tiles: u32,
		inventory: &mut Inventory,
		resolve_item: impl Fn(&str) -> Item,
	) {
		let item = resolve_item(id);
		inventory.add(&item, 1.0);
		self.radar_cooldown_remaining = tiles as f32;
		self.last_radar_finding = format!("Discovered +1 {label} ({tiles}s cooldown)");
	}

	pub fn status_text(&self) -> String {
		if self.placed_radars == 0 {
			return "No radars placed".to_string();
		}
		if self.radar_cooldown_remaining > 0.0 {
			format!(
				"{} — {:.1}s left",
				self.last_radar_finding, self.radar_cooldown_remaining
			)
		} else {
			format!("{} ({} active)", self.last_radar_finding, self.placed_radars)
		}
	}
}