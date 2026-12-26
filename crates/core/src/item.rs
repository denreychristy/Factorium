// Factorium - crates/core/src/items.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use serde::{Deserialize, Serialize};

use crate::rng::*;

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: enum Item
// ============================================================================================== //

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum Item {
	Wood, Rock, Coal, Stone, IronOre, CopperOre,
}

impl Item {
	pub fn label(&self) -> &str {
		match self {
			Item::Wood => "Wood",
			Item::Rock => "Rock",
			Item::Coal => "Coal",
			Item::Stone => "Stone",
			Item::IronOre => "Iron Ore",
			Item::CopperOre => "Copper Ore",
		}
	}

	pub fn action_label(&self) -> &str {
		match self {
			Item::Wood => "Clear Tree",
			Item::Rock => "Clear Rock",
			Item::Coal => "Mine Coal",
			Item::Stone => "Mine Stone",
			Item::IronOre => "Mine Iron Ore",
			Item::CopperOre => "Mine Copper Ore"
		}
	}

	pub fn ingredients(&self) -> Vec<(Self, f64)> {
		match self {
			Item::Wood => Vec::new(),
			Item::Rock => Vec::new(),
			Item::Coal => Vec::new(),
			Item::Stone => Vec::new(),
			Item::IronOre => Vec::new(),
			Item::CopperOre => Vec::new(),
		}
	}

	pub fn products(&self, rng: &mut DeterministicRng) -> Vec<(Self, f64)> {
		match self {
			Item::Wood => vec![(Item::Wood, 4.0)],
			Item::Rock => [
				(Item::Coal, rng.random_range_usize(1, 10) as f64),
				(Item::Stone, rng.random_range_usize(1, 25) as f64),
			].to_vec(),
			Item::Coal => vec![(Item::Coal, 1.0)],
			Item::Stone => vec![(Item::Stone, 1.0)],
			Item::IronOre => vec![(Item::IronOre, 1.0)],
			Item::CopperOre => vec![(Item::CopperOre, 1.0)]
		}
	}

	pub fn time(&self) -> f64 {
		match self {
			Item::Wood => 5.0,
			Item::Rock => 5.0,
			Item::Coal => 1.0,
			Item::Stone => 1.0,
			Item::IronOre => 1.0,
			Item::CopperOre => 1.0,
		}
	}

	pub fn drops_hint(&self) -> Option<&'static str> {
		match self {
			Self::Rock => Some("Drops Stone & Coal"),
			_ => None,
		}
	}
}

// endregion

// ============================================================================================== //