// Factorium - crates/sim/src/queue.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use serde::{Deserialize, Serialize};

use crate::inventory::{Item};

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: enum ActionKind
// ============================================================================================== //

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionKind {
	Mine {
		item: Item,
		amount: f32,
	},
	Craft {
		output_item: Item,
		amount: f32,
	},
	NaturalResource {
		resource_id: String,
		label: String,
		target_name: String,
	},
}

// endregion

// ============================================================================================== //
// region: struct QueuedAction
// ============================================================================================== //

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedAction {
    pub kind: ActionKind,
    pub elapsed: f32,
    pub duration: f32,
}

impl QueuedAction {
    pub fn new_mine(item: Item) -> Self {
        Self {
            kind: ActionKind::Mine { item, amount: 1.0 },
            elapsed: 0.0,
            duration: 1.0,
        }
    }

    pub fn new_craft(output_item: Item, duration: f32, produces: f32) -> Self {
        Self {
            kind: ActionKind::Craft {
                output_item,
                amount: produces,
            },
            elapsed: 0.0,
            duration: duration.max(0.01),
        }
    }
}

// endregion

// ============================================================================================== //