use std::fmt::Debug;
use std::sync::mpsc;

use matchbox_socket::{
    Error,
    PeerId,
    WebRtcSocket, //
};

use crate::{
    constants::{
        LOBBY_NAME_REPLACER,
        MAX_PLAYERS, //
    },
    engine::{
        LetsDigForTreasure,
        PlayerId, //
    },
};

/// Communications from the WebSocket.
#[derive(Debug)]
enum WebSocketEvent {
    /// The WebSocket is ready and can be used through the `Sender`.
    Ready(mpsc::Sender<Command>),
    /// The `PeerId` given to the client by signaling server.
    ClientUuid(PeerId),
    /// The `PeerId` of the client connected.
    PeerConnected(PeerId),
    /// The `PeerId` of the client disconnected.
    PeerDisconnected(PeerId),
    /// The WebSocket is closed.
    Closed,
}

/// Communications to the WebSocket.
#[derive(Debug)]
enum Command {
    Broadcast(Vec<u8>),
}

/// App protocol version.
#[derive(Debug)]
struct Protocol(u16);
impl Protocol {
    const VERSION: u16 = 1;
}

/// The message exchange by the clients.
#[derive(Debug)]
struct Hello {
    protocol: Protocol,
    nickname: String,
}

/// The WebSocket is connected to the signaling server and is waiting for its `PeerId`.
#[derive(Debug)]
pub struct ConnectingSession {
    /// The channel to communicate with the WebSocket.
    sender: mpsc::Sender<Command>,
}
impl ConnectingSession {
    pub fn new(
        lobby_name: &str,
        signaling_server_url: &str,
    ) -> (Self, impl Future<Output = Result<(), Error>>) {
        let url = signaling_server_url.replace(LOBBY_NAME_REPLACER, lobby_name);
        let (mut socket, loop_fut) = WebRtcSocket::new_reliable(url);
        let (cmd_tx, mut cmd_rx) = mpsc::channel::<Command>();

        let session = Self { sender: cmd_tx };

        // TODO: 'add' a body to the future.
        (session, loop_fut)
    }
}

/// The clients are in the lobby.
#[derive(Debug)]
pub struct LobbySession {
    /// The channel to communicate with the WebSocket.
    sender: mpsc::Sender<Command>,
    /// The clients and their `PeerId`.
    client: Vec<(String, PeerId)>,
}
impl From<ConnectingSession> for LobbySession {
    fn from(session: ConnectingSession) -> Self {
        Self {
            sender: session.sender,
            client: Vec::with_capacity(MAX_PLAYERS),
        }
    }
}

/// The players are in game.
pub struct GameSession {
    /// The channel to communicate with the WebSocket.
    sender: mpsc::Sender<Command>,
    /// The game.
    game: Box<dyn LetsDigForTreasure>,
    /// This client ID.
    player: PlayerId,
}
impl Debug for GameSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameSession")
            .field("sender", &self.sender)
            .field("player", &self.player)
            .finish()
    }
}

///////////////////////////////////////////////////////////////////////////////////////////////////

pub enum UiCommand {
    StartGame,
    // Action(Action),
    Leave,
}

enum Phase {
    Connecting,
    Lobby,
    InGame {
        /// The game.
        game: Box<dyn LetsDigForTreasure>,
        /// This client `PlayerId`.
        player: PlayerId,
    },
    Closed,
}
