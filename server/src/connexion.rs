use std::net::{SocketAddr, UdpSocket};
use std::time::SystemTime;
use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon::RepliconPlugins;
use bevy_replicon_renet2::renet2::{ConnectionConfig, RenetServer};
use bevy_replicon_renet2::netcode::{NativeSocket, NetcodeServerTransport, ServerAuthentication, ServerSetupConfig};
use bevy_replicon_renet2::{RenetChannelsExt, RepliconRenetPlugins};
use common::SERVER_ADDR;

pub struct ServerSetupPlugin;

impl Plugin for ServerSetupPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins((RepliconPlugins, RepliconRenetPlugins))
            .add_systems(Startup, Self::setup)
        ;
    }
}

impl ServerSetupPlugin {
    fn setup(mut commands: Commands, channels: Res<RepliconChannels>) {
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();

        let server = RenetServer::new(ConnectionConfig::from_channels(
            channels.server_configs(),
            channels.client_configs()
        ));
        let server_addr = SocketAddr::from(SERVER_ADDR);
        let socket = UdpSocket::bind(server_addr).unwrap();
        let server_config = ServerSetupConfig {
            current_time,
            max_clients: 64,
            protocol_id: 0,
            socket_addresses: vec![vec![server_addr]],
            authentication: ServerAuthentication::Unsecure,
        };
        let transport = NetcodeServerTransport::new(server_config, NativeSocket::new(socket).unwrap()).unwrap();

        commands.insert_resource(server);
        commands.insert_resource(transport);
    }
}

#[test]
fn test_server_initialization() {
    use crate::create_app;

    let mut app = create_app();
    app.add_plugins(ServerSetupPlugin);
    app.update();

    let has_renet_server_resource = app.world_mut().get_resource::<RenetServer>();
    assert!(has_renet_server_resource.is_some(), "The RenetServer resource is missing.");

    let has_netcode_server_transport_resource = app.world_mut().get_resource::<NetcodeServerTransport>();
    assert!(has_netcode_server_transport_resource.is_some(), "The NetcodeServerTransport resource is missing.");
}
