use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use futures_util::{SinkExt, StreamExt};

#[tokio::main]
async fn main() {
    let url = "ws://127.0.0.1:3000/ws";
    
    println!("Connecting to {}", url);
    
    let (ws_stream, _) = connect_async(url).await.expect("Failed to connect");
    
    println!("Connected!");
    
    let (mut write, mut read) = ws_stream.split();
    
    println!("\n--- Sending text message ---");
    write.send(Message::Text("Hello, server!".to_string().into())).await.unwrap();
    
    if let Some(msg) = read.next().await {
        let msg = msg.unwrap();
        println!("Received: {:?}", msg);
    }
    
    println!("\n--- Sending another text message ---");
    write.send(Message::Text("How are you?".to_string().into())).await.unwrap();
    
    if let Some(msg) = read.next().await {
        let msg = msg.unwrap();
        println!("Received: {:?}", msg);
    }
    
    println!("\n--- Sending binary message (server ignores this) ---");
    write.send(Message::Binary(vec![1, 2, 3, 4].into())).await.unwrap();
    
    println!("Binary sent - server won't respond to this");
    
    println!("\n--- Sending ping (server ignores this) ---");
    write.send(Message::Ping(vec![].into())).await.unwrap();
    
    println!("Ping sent - server won't respond to this");
    
    println!("\n--- Sending close message ---");
    write.send(Message::Close(None)).await.unwrap();
    
    println!("Connection closed!");
}