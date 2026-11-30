// Factorium - crates/sim/src/utils.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

// endregion

// ============================================================================================== //
// region: fn format_standard_number
// ============================================================================================== //

pub fn format_standard_number(value: f32) -> String {
	if !value.is_finite() {
		return value.to_string();
	}

	// Format cleanly without ugly float noise (e.g. 1.231 instead of 1.2309999)
	let rounded = (value * 1000.0).round() / 1000.0;
	let raw = if (rounded.fract()).abs() < 1e-6 {
		format!("{}", rounded.trunc() as i64)
	} else {
		let s = format!("{:.3}", rounded);
		s.trim_end_matches('0').trim_end_matches('.').to_string()
	};

	let (neg, unsigned) = if let Some(rest) = raw.strip_prefix('-') {
		("-", rest)
	} else {
		("", raw.as_str())
	};

	let (int_part, frac_part) = match unsigned.split_once('.') {
		Some((i, f)) => (i, Some(f)),
		None => (unsigned, None),
	};

	let mut int_with_commas = String::with_capacity(int_part.len() + int_part.len() / 3);
	for (idx, ch) in int_part.chars().enumerate() {
		if idx > 0 && (int_part.len() - idx) % 3 == 0 {
			int_with_commas.push(',');
		}
		int_with_commas.push(ch);
	}

	match frac_part {
		Some(f) if !f.is_empty() => format!("{neg}{int_with_commas}.{f}"),
		_ => format!("{neg}{int_with_commas}"),
	}
}

// endregion

// ============================================================================================== //