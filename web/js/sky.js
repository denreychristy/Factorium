const DAY_SKY = [135, 206, 235];
const DUSK_GOLD = [244, 162, 97];
const TWILIGHT = [61, 52, 139];
const NIGHT_SKY = [11, 19, 43];
const DAWN_ROSE = [242, 132, 130];

export function lerpColor(rgbA, rgbB, t) {
	const clamped = Math.max(0, Math.min(1, t));
	const r = Math.round(rgbA[0] + (rgbB[0] - rgbA[0]) * clamped);
	const g = Math.round(rgbA[1] + (rgbB[1] - rgbA[1]) * clamped);
	const b = Math.round(rgbA[2] + (rgbB[2] - rgbA[2]) * clamped);
	return `rgb(${r}, ${g}, ${b})`;
}

export function updateSkyBackground(tod, timeStatusEl) {
	let bgColor;
	let phaseLabel;
	let isDark = false;

	if (tod >= 0.25 && tod < 0.45) {
		const u = (tod - 0.25) / 0.2;
		phaseLabel = "Sunset";
		if (u < 0.45) {
			bgColor = lerpColor(DAY_SKY, DUSK_GOLD, u / 0.45);
		} else if (u < 0.8) {
			bgColor = lerpColor(DUSK_GOLD, TWILIGHT, (u - 0.45) / 0.35);
			isDark = true;
		} else {
			bgColor = lerpColor(TWILIGHT, NIGHT_SKY, (u - 0.8) / 0.2);
			isDark = true;
		}
	} else if (tod >= 0.45 && tod < 0.55) {
		phaseLabel = "Night";
		bgColor = lerpColor(NIGHT_SKY, NIGHT_SKY, 0);
		isDark = true;
	} else if (tod >= 0.55 && tod < 0.75) {
		const u = (tod - 0.55) / 0.2;
		phaseLabel = "Sunrise";
		if (u < 0.35) {
			bgColor = lerpColor(NIGHT_SKY, TWILIGHT, u / 0.35);
			isDark = true;
		} else if (u < 0.7) {
			bgColor = lerpColor(TWILIGHT, DAWN_ROSE, (u - 0.35) / 0.35);
		} else {
			bgColor = lerpColor(DAWN_ROSE, DAY_SKY, (u - 0.7) / 0.3);
		}
	} else {
		phaseLabel = "Day";
		bgColor = lerpColor(DAY_SKY, DAY_SKY, 0);
	}

	document.body.style.backgroundColor = bgColor;
	document.body.style.color = isDark ? "#f1f5f9" : "#0f172a";
	if (timeStatusEl) {
		timeStatusEl.textContent = `${phaseLabel} (${(tod * 100).toFixed(0)}%)`;
	}
}