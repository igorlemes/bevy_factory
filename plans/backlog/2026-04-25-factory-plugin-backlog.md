# Factory Plugin Backlog

> Generated on 2026-04-25. This document tracks what is still needed to make `bevy_factory` a complete, playable factory-logic plugin.

---

## Critical Gaps (P0 — Required for Any Playable Factory)

| # | Feature | Rationale |
|---|---------|-----------|
| 1 | **Power / Energy System** | Assemblers, inserters, and belts in most factory games require electricity. Without it, there is no resource scarcity loop. Needs: `PowerConsumer`, `PowerProducer`, `PowerNetwork`, `Battery` components. |
| 2 | **Building Grid & Spatial Index** | Everything currently floats in entity space with no `(x, y)` position. A `GridPosition` component and a spatial hash (or `bevy_spatial`) are needed for queries like "what building is at tile (5, 3)?" |
| 3 | **Direction / Rotation** | Belts, inserters, and assemblers must face a direction. `Inserter` needs a `Direction` enum (N/S/E/W) to know which side to grab from / insert into. |
| 4 | **Splitters & Underground Belts** | Belt logistics without splitters is just a straight line. A `Splitter` component with `input_priority`, `filter`, and `output_ratio` is essential. |
| 5 | **Chests / Dedicated Storage** | `Inventory` is just a component. `Container` buildings with configurable slot limits, filter slots, and requester/provider logistics modes are needed. |
| 6 | **Miner / Resource Patch** | Factory inputs must come from somewhere. A `Miner` component that drains a `ResourcePatch` (iron ore, coal) into an attached belt or inventory. |
| 7 | **Furnace / Smelter** | Distinct from `Assembler` because it typically has 1 input -> 1 output, no recipe selection, and often different power/speed characteristics. |
| 8 | **Fluid System (Separate from Items)** | Fluids cannot use `BeltSegment` because they do not have discrete item positions. Needs `Pipe`, `PipeNetwork`, `FluidTank`, `Pump` with pressure/volume simulation. |

---

## Important Gaps (P1 — Needed for Depth)

| # | Feature | Rationale |
|---|---------|-----------|
| 9 | **Inserter Filters & Stack Size** | Inserters should be able to whitelist/blacklist `ItemId`s and transfer more than 1 item at a time (stack inserters). |
| 10 | **Circuit Network** | Red/green wires connecting combinators to enable conditional logic (e.g., "only insert if chest has < 100 items"). |
| 11 | **Item Stack Size Enforcement** | `ItemMetadata.stack_size` exists but is never checked. `Inventory.add()` should reject exceeding stack size per slot. |
| 12 | **Power Pole & Network Graph** | Power distribution requires connecting buildings into an undirected graph. `PowerPole` with `connected_to: Vec<Entity>`. |
| 13 | **Blueprint / Serialization API** | Save/load building layouts. With `Reflect` already registered, this is mostly about defining a serializable `Blueprint` resource. |
| 14 | **Underground Belt Pairs** | `UndergroundBelt` needs a paired `exit` entity and a max distance check during placement. |

---

## Polish Gaps (P2 — Quality of Life)

| # | Feature | Rationale |
|---|---------|-----------|
| 15 | **Belt Lane System** | Factorio belts have left/right lanes. Items can be side-loaded. Requires `BeltSegment` to track `left_lane: VecDeque<...>` and `right_lane: VecDeque<...>`. |
| 16 | **Building Footprints** | Assemblers are 3x3, furnaces 2x2, etc. `GridPosition` alone is not enough; you need `Footprint { width: u8, height: u8 }`. |
| 17 | **Recipe Unlocking / Technology** | A `TechnologyTree` resource gating recipes behind research. |
| 18 | **Pollution / Environmental** | Optional for some games, but core to Factorio's loop. |

---

## Variable-Length Items on Belts

### Short Answer
Yes, it is possible. **Recommendation:** Do not do it unless the game design specifically demands it.

### Why It Is Technically Possible
If items of different lengths are required (e.g., a "steel beam" is 2x the length of an "iron gear"):

1. **Store length per item in `ItemMetadata`**
   ```rust
   pub struct ItemMetadata {
       pub name: String,
       pub stack_size: u16,
       pub belt_length: FixedProgress,  // NEW: physical space occupied on belt
   }
   ```

2. **Change `BeltSegment` buffer to store length**
   ```rust
   pub buffer: VecDeque<(ItemId, FixedProgress, FixedProgress)>, // (id, progress, length)
   ```

3. **Update `can_accept` to check dynamic spacing**
   ```rust
   pub fn can_accept(&self, item_length: FixedProgress) -> bool {
       self.buffer.is_empty() || self.buffer.back().map_or(true, |(_, p, len)| {
           *p > item_length + len  // gap must fit the new item's length
       })
   }
   ```

4. **Update belt advance logic**
   Items can no longer advance by a uniform `speed`. The front item moves by `speed`, but trailing items must stop before colliding with the item ahead:
   ```rust
   // pseudo-code
   for i in (0..belt.buffer.len()).rev() {
       let (id, progress, length) = belt.buffer[i];
       let max_progress = if i == 0 { FIXED_ONE } else {
           belt.buffer[i-1].1 - belt.buffer[i-1].2  // stop before previous item
       };
       belt.buffer[i].1 = (progress + speed).min(max_progress);
   }
   ```

### Why Most Factory Games Do Not Do This

| Problem | Explanation |
|---------|-------------|
| **Player Predictability** | Players cannot eyeball belt capacity if items have different sizes. "How many steel beams fit on this belt?" becomes a calculation problem. |
| **Determinism Complexity** | Variable lengths make belt jam resolution order-dependent in ways that are hard to debug. |
| **Splitters Become NP-Hard** | A splitter must now solve a 1D bin-packing problem to distribute mixed-length items evenly. |
| **Lane Balancing Breaks** | Side-loading and lane balancing assume uniform spacing. |

### What Factorio Actually Does
Factorio uses **uniform item spacing** (8 items per tile on yellow belt). All items -- whether iron ore or rocket silos -- occupy the same belt slot. The "size" of an item is purely a visual / inventory concept.

### Recommendation
Keep belts uniform. If larger items should move "slower" or feel heavier, model that as **belt speed penalties** (e.g., "heavy items reduce belt speed by 20%") rather than physical length changes. This preserves player intuition while adding mechanical depth.

If variable lengths are absolutely required, implement them as a **separate `LongItemBelt` component** so standard `BeltSegment` stays fast and simple.

---

## Recommended Next Implementation Steps

Tackle these in order of impact:

- [ ] Add `GridPosition` component and spatial index -- everything else depends on knowing where things are.
- [ ] Add `Direction` to `Inserter` and `BeltSegment` -- enables proper insertion-side logic.
- [ ] Implement `PowerConsumer` + `PowerProducer` + `PowerNetwork` -- gate `Assembler` and `Inserter` operation on power availability.
- [ ] Add `Miner` + `ResourcePatch` -- closes the input loop; factories can now be self-sustaining.
- [ ] Add `Splitter` component and system -- makes belt logistics non-trivial.
- [ ] Implement `Container` (Chest) with filter slots -- enables buffer stocking and logistics.
- [ ] Enforce `stack_size` in `Inventory::add()` -- prevents inventory overflow bugs.
