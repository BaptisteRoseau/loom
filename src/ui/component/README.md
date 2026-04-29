# ui/component

Defines the `Component` trait and `EventResult` — the two types every UI element in loom implements.

## Adding new types

All new types go in a new file at this level (e.g. `focus.rs`). Re-export from `mod.rs`.

## Rules

- `mod.rs` is re-exports only.
- `base.rs` owns the trait and enum. Do not split them.
- Do not put concrete component implementations here; those belong in `screens/`, `panels/`, or `widgets/`.
