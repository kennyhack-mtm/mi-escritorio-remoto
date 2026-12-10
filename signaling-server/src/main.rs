use axum::{
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, State},
    response::IntoResponse,
    routing::get,
    Router,
};
use dashmap::DashMap;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::mpsc;

type PeerMap = Arc<DashMap<String, mpsc::UnboundedSender<Message>>>;

#[derive(Serialize, Deserialize)]
struct SignalMsg {
    target_id: Option<String>,
    from_id: Option<String>,
    #[serde(rename = "type")]
    msg_type: String,
    payload: serde_json::Value,
}

#[tokio::main]
async fn main() {
    let peers: PeerMap = Arc::new(DashMap::new());
    let app = Router::new()
        .route("/ws", get(ws_handler))
        .with_state(peers);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("Servidor de señalización escuchando en ws://0.0.0.0:8080/ws");
    axum::serve(listener, app).await.unwrap();
}

async fn ws_handler(ws: WebSocketUpgrade, State(peers): State<PeerMap>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, peers))
}

async fn handle_socket(socket: WebSocket, peers: PeerMap) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
    let mut my_id: Option<String> = None;

    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(Message::Text(text))) = receiver.next().await {
        if let Ok(mut signal) = serde_json::from_str::<SignalMsg>(&text) {
            if signal.msg_type == "register" {
                if let Some(id) = signal.from_id.clone() {
                    peers.insert(id.clone(), tx.clone());
                    my_id = Some(id);
                }
            } else if let Some(target) = &signal.target_id {
                signal.from_id = my_id.clone();
                if let Some(target_tx) = peers.get(target) {
                    let _ = target_tx.send(Message::Text(serde_json::to_string(&signal).unwrap()));
                }
            }
        }
    }

    if let Some(id) = my_id {
        peers.remove(&id);
    }
    send_task.abort();
}
