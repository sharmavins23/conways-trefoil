// * Library entrypoint.

use godot::prelude::{ExtensionLibrary, gdextension};

mod scene;
mod utils;

// ===== Definitions ===========================================================

/// Definition of the [`ExtensionLibrary`] loading our scripts into Godot.
struct RustExtensionLibrary;

// ===== Implementations =======================================================

/// Implementation of the [`ExtensionLibrary`] loading our scripts into Godot.
#[gdextension]
unsafe impl ExtensionLibrary for RustExtensionLibrary {}
