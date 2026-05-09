use bevy::prelude::*;
use bevy_replicon_renet2::renet2::{ClientId, ServerEvent};
use serde::{Deserialize, Serialize};
use common::character::PlayerMarker;

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(
                PreUpdate,
                handle_server_events
            )
            .add_observer(spawn_character_on_player_logs_in)
            .add_observer(despawn_character_on_player_logs_out)
        ;
    }
}

// Reads the ServerEvent to dispatch either PlayerLogsIn or PlayerLogsOut events
// These final events will be consumed in other systems to de(spawn) the client entities
fn handle_server_events(
    mut server_events_reader: MessageReader<ServerEvent>,
    mut commands: Commands
) {
    for message in server_events_reader.read() {
        match message {
            ServerEvent::ClientConnected { client_id } => {
                commands.trigger(PlayerLogsIn(*client_id));

                debug!("Client connected: {:?}", client_id)
            }

            ServerEvent::ClientDisconnected { client_id, reason } => {
                commands.trigger(PlayerLogsOut(*client_id));

                debug!("Client disconnected: {:?} / reason: {:?}", client_id, reason)
            }
        }
    }
}

fn spawn_character_on_player_logs_in(
    player_logs_in: On<PlayerLogsIn>,
    mut commands: Commands
) {
    println!("Spawn character on player logs in");
    commands.spawn((PlayerMarker(player_logs_in.0)));
}

fn despawn_character_on_player_logs_out(
    player_logs_out: On<PlayerLogsOut>,
    players: Query<(Entity, &PlayerMarker)>,
    mut commands: Commands
) {
    for (entity, player) in players.iter() {
        if player.0 == player_logs_out.0 {
            commands.entity(entity).despawn();
            break;
        }
    }
}

#[derive(Debug, Deserialize, Event, Serialize, Copy, Clone)]
pub struct PlayerLogsIn(pub ClientId);

#[derive(Debug, Deserialize, Event, Serialize, Copy, Clone)]
pub struct PlayerLogsOut(pub ClientId);

#[test]
fn test_player_logs_in_event_dispatching() {
    use crate::create_app;

    #[derive(Component)]
    struct Marker(pub ClientId);

    let mut app = create_app();
    app
        .add_message::<ServerEvent>()
        .add_systems(PreUpdate, handle_server_events)
        .add_observer(|player_logs_in: On<PlayerLogsIn>, mut commands: Commands| {
            commands.spawn(Marker(player_logs_in.0));
        })
    ;

    let client_id = 654;
    app.world_mut().commands().write_message(ServerEvent::ClientConnected { client_id });
    app.update();
    app.update();

    let marker_spawned = app.world_mut().query::<&Marker>().iter(app.world_mut()).next();
    assert!(marker_spawned.is_some(), "Marker entity was not spawned");
    assert_eq!(marker_spawned.unwrap().0, client_id, "Marker entity was spawned with wrong client id");
}

#[test]
fn test_spawn_player_on_log_in() {
    use crate::create_app;

    let mut app = create_app();
    app.add_observer(spawn_character_on_player_logs_in);

    let client_id = 654;
    app.world_mut().commands().trigger(PlayerLogsIn(client_id));

    let player_component = app.world_mut().query::<&PlayerMarker>().iter(app.world_mut()).next();
    assert!(player_component.is_some(), "Player component was not spawned");
    assert_eq!(player_component.unwrap().0, client_id, "Player component was spawned with wrong client id");
}

#[test]
fn test_player_logs_out_event_dispatching() {
    use crate::create_app;

    #[derive(Component)]
    struct Marker(pub ClientId);

    let mut app = create_app();
    app
        .add_message::<ServerEvent>()
        .add_systems(PreUpdate, handle_server_events)
        .add_observer(|player_logs_in: On<PlayerLogsOut>, mut commands: Commands| {
            commands.spawn(Marker(player_logs_in.0));
        })
    ;

    let client_id = 654;
    app.world_mut().commands().write_message(ServerEvent::ClientConnected { client_id });
    app.update();
    app.update();

    let marker_spawned = app.world_mut().query::<&Marker>().iter(app.world_mut()).next();
    assert!(marker_spawned.is_some(), "Marker entity was not spawned");
    assert_eq!(marker_spawned.unwrap().0, client_id, "Marker entity was spawned with wrong client id");
}

#[test]
fn test_despawn_player_on_log_out() {
    use crate::create_app;

    let mut app = create_app();
    app.add_observer(despawn_character_on_player_logs_out);

    let client_id = 654;
    let player_entity = app.world_mut().commands().spawn((PlayerMarker(client_id))).id();
    app.update();
    assert!(app.world_mut().get_entity(player_entity).is_ok());

    app.world_mut().commands().trigger(PlayerLogsOut(client_id));
    app.update();

    assert!(app.world_mut().get_entity(player_entity).is_err(), "Player component was not despawned");
}
