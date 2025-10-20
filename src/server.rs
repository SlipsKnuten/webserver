use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade}, http::response, response::IntoResponse, routing::get, Router
};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(home)).route("/ws", get(websocket_handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn home() -> &'static str {
    "WebSocket server is running! Connect to ws://127.0.0.1:3000/ws"
}

async fn websocket_handler(ws: WebSocketUpgrade) -> impl IntoResponse{
    ws.on_upgrade(handle_websocket)
}

async fn handle_websocket(mut socket: WebSocket){
    while let Some(msg) = socket.recv().await {
        let msg = if let Ok(msg) = msg {
            msg
        }
        else {
            return;
        };
        match msg {
            Message::Text(text) => {
                let response = format!("You said: {}", text);
                if socket.send(Message::Text(response.into())).await.is_err() {
                    return;
                }
            }
            Message::Close(_) => {
                return;
            }
            _ => {}   
        }
    }
}