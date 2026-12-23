// * Definition of the scene's background environment.

use godot::{
    builtin::Color,
    classes::{Environment, IWorldEnvironment, WorldEnvironment, environment::BgMode},
    obj::{Base, Gd, NewGd, WithBaseField},
    register::{GodotClass, godot_api},
};

// ===== Definitions ===========================================================

/// Field definition of [`BackgroundEnvironment`].
#[derive(GodotClass)]
#[class(base = WorldEnvironment, tool)]
pub struct BackgroundEnvironment {
    #[base]
    base: Base<WorldEnvironment>,
}

// ===== Implementations =======================================================

/// Godot interface implementation for [`BackgroundEnvironment`].
#[godot_api]
impl IWorldEnvironment for BackgroundEnvironment {
    /// Called when [`BackgroundEnvironment`] is created.
    ///
    fn init(base: Base<WorldEnvironment>) -> Self {
        Self { base }
    }

    /// Called when [`BackgroundEnvironment`] is ready in the scene.
    ///
    fn ready(&mut self) {
        // Create the flat-color environment.
        let mut environment: Gd<Environment> = Environment::new_gd();
        environment.set_background(BgMode::COLOR);
        environment.set_bg_color(Color::BLACK);

        self.base_mut().set_environment(&environment);
    }
}
