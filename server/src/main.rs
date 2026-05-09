mod connexion;

use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use crate::connexion::ServerSetupPlugin;

fn main() {
    let mut app = create_app();
    app.add_plugins((ServerSetupPlugin, LogPlugin::default()));

    app.run();
}

fn create_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin::default()));

    app
}
