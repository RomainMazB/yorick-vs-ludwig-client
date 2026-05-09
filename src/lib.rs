pub mod character;

use std::net::{Ipv4Addr, SocketAddrV4};

pub const SERVER_ADDR: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 5000);
