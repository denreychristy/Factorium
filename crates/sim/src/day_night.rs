// Factorium - Factorio Day / Night Cycle (420s = 25,200 ticks at 60 UPS)

use serde::{Deserialize, Serialize};

pub const DAY_CYCLE_SECONDS: f64 = 420.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayNightCycle {
	/// Time of day in [0.0, 1.0), where 0.0 is noon (midday)
	pub time_of_day: f64,
}

impl Default for DayNightCycle {
	fn default() -> Self {
		Self { time_of_day: 0.0 }
	}
}

impl DayNightCycle {
	pub fn step(&mut self, dt_seconds: f64) {
		if dt_seconds <= 0.0 || !dt_seconds.is_finite() {
			return;
		}
		let delta = (dt_seconds % DAY_CYCLE_SECONDS) / DAY_CYCLE_SECONDS;
		self.time_of_day = (self.time_of_day + delta) % 1.0;
	}
}