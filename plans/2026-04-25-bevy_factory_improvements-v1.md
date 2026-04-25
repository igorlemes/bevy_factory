# Bevy Factory Plugin — Foundation Improvement Plan

## Executive Summary

The current foundation is well-structured with good module separation, but several gaps exist relative to the specification's core goals: **determinism**, **high-performance belt logistics**, and **future rollback/time-travel support**. This plan prioritizes fixes that prevent silent non-determinism, followed by architectural enhancements that make the plugin production-ready.

---

## Critical Issues (Determinism & Correctness)

### 1. Non-deterministic `Inventory::pop_any()`

**Source:** `src/components/inventory.rs:47-53`

`pop_any()` iterates `HashMap::keys()`, whose order is pseudo-random and platform-dependent. If two items exist in an inventory, the one popped by an inserter can vary across runs, breaking deterministic replay.

**Rationale:** The spec explicitly requires deterministic logic for future rollback. This is the most severe hidden bug.

**Fix:** Replace `HashMap` with an order-preserving structure (e.g., `bevy::utils::HashMap` with deterministic hasher, or `IndexMap`, or a `SmallVec`-backed slot array). Alternatively, track a deterministic priority (e.g., lowest `item_id` first).

---

### 2. `f32` Belt Progress Is a Determinism Hazard

**Source:** `src/systems/belt.rs:5-6`

`BELT_SPEED_DELTA` and `MIN_ITEM_SPACING` are `f32` constants. Accumulating `f32` progress across thousands of ticks can produce different results on different CPUs/compilers due to varying SIMD paths and rounding modes.

**Rationale:** Factorio-style simulations typically use integer "sub-tick" precision (e.g., 1/256 of a tile) or fixed-point to guarantee identical state across all platforms.

**Fix:** Store progress as a rational or fixed-point integer (e.g., `u16` where `65536 = 1.0 tile`). Convert to `f32` only at render time. Belt speed becomes an integer increment per tick.

---

### 3. Factory Simulation Is Frame-rate Dependent

**Source:** `src/plugin.rs:46-48`

The `FactorySchedule` is driven by `Update`, meaning simulation speed scales with FPS. At 30 FPS the factory runs at half speed compared to 60 FPS.

**Rationale:** The spec states "simulation must be driven by a fixed `SimulationTick` resource, not wall-clock `Time<Real>`". The current implementation conflates render frames with simulation ticks.

**Fix:** Remove the `Update` runner. Instead:
- Option A: Register systems into `FixedUpdate` and decouple from `Update` entirely.
- Option B: Add a configurable "ticks per second" resource and a manual step API for headless/rollback use.
- Option C: Keep the `Update` runner but accumulate delta time and step multiple `FactorySchedule` runs per frame to catch up.

---

### 4. Inserter System Has Ambiguous Queries

**Source:** `src/systems/inserter.rs:7-9`

`process_inserters` holds three separate mutable queries: `Query<&mut Inserter>`, `Query<&mut Inventory>`, `Query<&mut BeltSegment>`. Bevy 0.18's schedule builder will flag ambiguities because `Inventory` and `BeltSegment` could theoretically coexist on the same entity (even if they don't in practice).

**Rationale:** Clean scheduling prevents future ambiguity warnings and makes the system graph explicit.

**Fix:** Use `ParamSet` to group the queries, or add `.ambiguous_with_all()` if the design intent is truly that they never overlap. Better yet, model the inserter as a state machine with explicit `InserterState` enum to clarify the grab/place/cooldown phases.

---

## High-Priority Enhancements (Architecture & Ergonomics)

### 5. Add Newtype Wrappers for IDs

**Source:** `src/resources/item_registry.rs`, `src/resources/recipe_registry.rs`

Raw `u32` for `ItemId` and `RecipeId` allows accidental cross-assignment (e.g., assigning a recipe ID where an item ID is expected).

**Fix:** Introduce `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] struct ItemId(pub u32);` and `RecipeId(pub u32)`. This is zero-cost and catches bugs at compile time.

---

### 6. Emit Events for State Changes

**Source:** All system files.

Currently, state transitions (assembler finished, item transferred, belt jammed) are invisible to the rest of the app. This tightly couples debugging, rendering, and save/load logic to the internals.

**Fix:** Add ECS `Event` types:
- `AssemblerCompleted { entity: Entity, recipe_id: RecipeId }`
- `ItemTransferred { from: Entity, to: Entity, item_id: ItemId }`
- `BeltOverflow { entity: Entity }`

Systems should `EventWriter<T>` these. This enables decoupled rendering (spawn particles on transfer), audio, and external logging.

---

### 7. Derive `Reflect` on All Components and Resources

**Source:** All component/resource files.

`#[derive(Component, Debug, Clone)]` is present, but `Reflect` is missing. Bevy's reflection system is required for:
- Scene serialization / save games
- Inspector UIs
- Scripting integrations

**Fix:** Add `#[derive(Reflect)]` and `#[reflect(Component)]` / `#[reflect(Resource)]`. Register types in `FactoryPlugin::build()`.

---

### 8. Add Belt Capacity Based on Physical Length

**Source:** `src/components/belt.rs:7-11`

`BeltSegment` stores `length: f32` but capacity is hardcoded via `MIN_ITEM_SPACING` in the belt system. A 10-unit belt and a 1-unit belt both use the same arbitrary spacing logic.

**Fix:** Calculate max items as `floor(length / MIN_ITEM_SPACING)`. Store `max_items` on `BeltSegment` or derive it on-the-fly. This makes belt density a function of physical design.

---

### 9. Add Configurable Belt Speed per Segment

**Source:** `src/systems/belt.rs:5`

`BELT_SPEED_DELTA` is a global constant. Different belt tiers (yellow, red, blue) cannot exist.

**Fix:** Add `speed: f32` (or fixed-point equivalent) to `BeltSegment`. The system uses `belt.speed` instead of a constant.

---

## Medium-Priority Improvements (Testing & Tooling)

### 10. Expand Test Coverage

Current tests cover assembler output and inserter inventory-to-belt transfer. Missing:
- Belt-to-belt item handoff
- Inserter belt-to-inventory transfer
- Assembler state machine transitions (`MissingInput` → `Working` → `OutputFull`)
- Inserter cooldown behavior (exact tick counts)
- Multiple inserters racing for the same source
- Belt overflow / jam behavior

**Fix:** Add at least one test per system that asserts exact tick-by-tick state.

---

### 11. Introduce a `FactoryBuilder` API

Setting up entities manually in tests and gameplay is verbose:

```rust
world.spawn((Inventory::new(100), Assembler { ... }));
world.spawn((BeltSegment::new(1.0), Inserter { ... }));
```

**Fix:** Provide a builder/helper module:

```rust
FactoryBuilder::new(&mut commands)
    .assembler(recipe_id)
    .with_inventory(100)
    .inserter_to(belt_entity)
    .spawn();
```

This reduces boilerplate and prevents invalid configurations (e.g., inserter with no source).

---

### 12. Add Logging / Tracing Integration

**Source:** All system files.

Systems silently no-op on missing recipes, invalid entities, or failed transfers. In a complex factory, "why did this assembler stop?" is hard to diagnose.

**Fix:** Add `tracing::debug!` or `info!` logs at key decision points (state transitions, failed transfers, missing recipes). Gate behind compile-time features if concerned about release overhead.

---

## Recommended Implementation Order

| Priority | Task | Rationale |
|----------|------|-----------|
| P0 | Fix `Inventory::pop_any()` determinism | Silent bug that invalidates replay |
| P0 | Replace `f32` belt progress with fixed-point | Cross-platform determinism |
| P0 | Decouple simulation from `Update` frame rate | Core spec requirement |
| P1 | Add `Reflect` derives | Unlocks save/load and tooling |
| P1 | Add newtype IDs | Compile-time safety, zero cost |
| P1 | Add ECS events | Decouples rendering/debugging |
| P2 | Expand tests | Prevents regressions |
| P2 | Belt capacity + configurable speed | Gameplay feature parity |
| P3 | Inserter `ParamSet` / state machine | Cleaner architecture |
| P3 | Builder API | Developer ergonomics |
| P3 | Logging | Observability |

---

## Alternative Approaches

### Deterministic Inventory: `IndexMap` vs. `SmallVec<Slot>`

- **`IndexMap`**: Minimal change, preserves current API, deterministic iteration. Slightly slower than `HashMap`.
- **`SmallVec<Slot>`**: Best performance for small inventories (most assemblers/inserters have <10 item types). Requires a `Slot { item_id, count }` struct. More code but optimal cache layout.

### Fixed-Tick Scheduling: `FixedUpdate` vs. Manual Step

- **`FixedUpdate`**: Simplest, leverages Bevy's built-in accumulator. Loses manual control.
- **Manual step API**: Best for headless servers, rollback, and save-scumming. Requires the user to call `app.world.run_schedule(FactorySchedule)` explicitly. Can be wrapped in a `FactoryStepPlugin` that drives it from `FixedUpdate` by default.

**Recommendation:** Use manual step internally, but provide a `FactoryAutoStepPlugin` that connects it to `FixedUpdate` for convenience. This gives maximum flexibility.
