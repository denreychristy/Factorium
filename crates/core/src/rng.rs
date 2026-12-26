// Factoriu - crates/core/src/rng.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use serde::{Deserialize, Serialize};

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: struct DeterministRng
// ============================================================================================== //

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DeterministicRng {
	state: u64,
}

impl DeterministicRng {
	pub const fn new(seed: u64) -> Self {
		Self {
			state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed },
		}
	}

	pub fn next_u64(&mut self) -> u64 {
		// SplitMix64: good statistical quality and safe from zero-lockup
		self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
		let mut z = self.state;
		z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
		z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
		z ^ (z >> 31)
	}

	pub fn next_f64(&mut self) -> f64 {
		// Uniform in [0, 1) using top 53 bits
		(self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64))
	}

	pub fn random_range_usize(&mut self, lower_bound_inclusive: usize, upper_bound_inclusive: usize) -> usize {
		let interval_range: usize = upper_bound_inclusive - lower_bound_inclusive;
		let value_above_lbi: usize = self.next_u64() as usize % interval_range;
		let value: usize = lower_bound_inclusive + value_above_lbi;
		
		value
	}

	pub fn random_range_f64(&mut self, lower_bound_inclusive: f64, upper_bound_inclusive: f64) -> f64 {
		let interval_range: f64 = upper_bound_inclusive - lower_bound_inclusive;
		let value_above_lbi: f64 = self.next_f64() % interval_range;
		let value: f64 = lower_bound_inclusive + value_above_lbi;

		value

	}

	pub fn chance(&mut self, probability: f64) -> bool {
		self.next_f64() < probability
	}
}

// endregion

// ============================================================================================== //