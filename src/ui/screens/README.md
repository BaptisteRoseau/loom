# ui/screens

Full-area components that occupy the entire terminal. Pushed onto and popped from the compositor stack.

## Adding a screen

1. Create `your_screen.rs` implementing `Component`.
2. Re-export from `mod.rs`: `mod your_screen; pub use your_screen::YourScreen;`
3. Add a `Route` variant in `src/action.rs` and handle it in `app.rs`.

## Rules

- One file per screen.
- Screens own their state. Pass only what child widgets need via struct fields.
- No cross-screen references. Coordination goes through `Action`.
