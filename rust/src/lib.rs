use godot::prelude::{ExtensionLibrary, gdextension};

mod keyboard_input_handler;
mod orbital_camera;
mod spotlight;
mod torus_knot;

// ===== Definitions ===========================================================

/// Definition of the [`ExtensionLibrary`] loading our scripts into Godot.
struct RustExtensionLibrary;

// ===== Implementations =======================================================

/// Implementation of the [`ExtensionLibrary`] loading our scripts into Godot.
#[gdextension]
unsafe impl ExtensionLibrary for RustExtensionLibrary {}
