// Factorium - crates/web/src/main.rs

// ============================================================================================== //
// region: Imports
// ============================================================================================== //

use std::time::Duration;

use leptos::{
	prelude::*,
	//logging::log,
};

use factorium_core::{
	GameState,
	item::Item,
};

// endregion

// ============================================================================================== //
// region: Constants
// ============================================================================================== //

const TICK_INTERVAL_MS: u64 = 50;
const MAX_DELTA_TIME_SECS: f64 = 60.0 * 60.0; // 1 hour
const NATURAL_RESOURCES: &[Item] = &[
	Item::Wood, Item::Rock, Item::Coal, Item::Stone, Item::IronOre, Item::CopperOre,
];

// endregion

// ============================================================================================== //
// region: function ResourceCard
// ============================================================================================== //

#[component]
fn ResourceCard(state: RwSignal<GameState>, item: &'static Item) -> impl IntoView {
	let is_collapsed = RwSignal::new(false);
	let qty = Memo::new(move |_| state.get().get_inventory_quantity(item));
	let rate = Memo::new(move |_| state.get().inventory.get_rate(item));
	let show_metrics = !matches!(*item, Item::Rock);
	let drops_hint = item.drops_hint();

	let craft_progress = Memo::new(move |_| state.get().active_craft_progress(item));
	let is_crafting = Memo::new(move |_| craft_progress.get().is_some());
	let progress_pct = move || craft_progress.get().unwrap_or(0.0) * 100.0;
	let queued_count = Memo::new(move |_| state.get().hand_craft_queue_count_for(item));
	let is_queued = Memo::new(move |_| queued_count.get() > 0);

	let toggle_collapse = move |_| {
		is_collapsed.update(|c| *c = !*c);
	};

	let add_item_to_hand_craft_queue = move |_| {
		state.update(|s| {
			s.add_item_to_hand_craft_queue(item);
		});
	};

	view! {
		<div class="card" class:collapsed=move || is_collapsed.get()>
			<button
				class="card-header"
				type="button"
				aria-expanded=move || (!is_collapsed.get()).to_string()
				on:click=toggle_collapse
			>
				<div class="resource-summary">
					<span class="label">{item.label()}</span>

					<Show when=move || show_metrics>
						<strong class="value">{move || format!("{:.0}", qty.get())}</strong>
						<span class="rate">{move || format!("{:.1}/s", rate.get())}</span>
					</Show>
				</div>
				<span class="chevron">{move || if is_collapsed.get() { "▸" } else { "▾" }}</span>
			</button>

			<Show when=move || !is_collapsed.get()>
				<div class="card-body">
					{drops_hint.map(|hint| view! { <p class="subtext">{hint}</p> })}
					<button
						class="craft-btn"
						class:crafting=move || is_crafting.get()
						style=move || format!("--craft-progress: {:.1}%;", progress_pct())
						type="button"
						on:click=add_item_to_hand_craft_queue
					>
						{item.action_label()}
						<Show when=move || is_queued.get()>
							<span class="craft-badge">{move || format!("×{}", queued_count.get())}</span>
						</Show>
					</button>
				</div>
			</Show>
		</div>
	}
}

// endregion

// ============================================================================================== //
// region: function App
// ============================================================================================== //

#[component]
fn App() -> impl IntoView {
	let state = RwSignal::new(GameState::default());
	let last_ms = StoredValue::new(js_sys::Date::now());

	let handle = set_interval_with_handle(
		move || {
			let now_ms = js_sys::Date::now();
			let delta_time = ((now_ms - last_ms.get_value()) / 1000.0)
				.clamp(0.0, MAX_DELTA_TIME_SECS);
			last_ms.set_value(now_ms);

			state.update(|s| s.update(delta_time));
		},
		Duration::from_millis(TICK_INTERVAL_MS),
	)
	.expect("failed to start game loop interval");

	on_cleanup(move || handle.clear());

	view! {
		<main class="app">
			<header class="topbar">
				<h1>"Factorium"</h1>
			</header>

			<section class="natural-resources">
				{NATURAL_RESOURCES
					.iter()
					.map(|item| view! { <ResourceCard state=state item=item /> })
					.collect_view()}
			</section>
		</main>
	}
}

// endregion

// ============================================================================================== //
// region: function main
// ============================================================================================== //

fn main() {
	console_error_panic_hook::set_once();
	mount_to_body(App);
}

// endregion

// ============================================================================================== //