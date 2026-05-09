use bevy::prelude::*;
use bevy_replicon_renet2::renet2::{ClientId, ServerEvent};
use serde::{Deserialize, Serialize};

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(
                PreUpdate,
                Self::handle_server_events
            )
            .add_observer(Self::on_player_logs_in)
            .add_observer(Self::on_player_logs_out)
        ;
    }
}

impl EventsPlugin {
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

    fn on_player_logs_in(player_logs_in: On<PlayerLogsIn>) {
        debug!("Client connected: {:?}", player_logs_in.0)
    }

    fn on_player_logs_out(player_logs_out: On<PlayerLogsOut>) {
        debug!("Client disconnected: {:?}", player_logs_out.0)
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
        .add_systems(PreUpdate, EventsPlugin::handle_server_events)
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
fn test_player_logs_out_event_dispatching() {
    use crate::create_app;

    #[derive(Component)]
    struct Marker(pub ClientId);

    let mut app = create_app();
    app
        .add_message::<ServerEvent>()
        .add_systems(PreUpdate, EventsPlugin::handle_server_events)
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
