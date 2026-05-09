use bevy::prelude::*;
use bevy_replicon_renet2::renet2::{ClientId};

#[derive(Component)]
pub struct PlayerMarker(pub ClientId);
