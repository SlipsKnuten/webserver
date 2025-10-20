# WebServer

Rust-based web server with WebSocket and WASM support.

## Setup

Install development tools:

```bash
cargo install cargo-watch
cargo install wasm-pack
```

## Run with Hot Reload

Open two terminals and run:

**Terminal 1:**
```bash
cargo watch -x "run --bin server"
```

**Terminal 2:**
```bash
cd wasm
cargo watch -s "wasm-pack build --target web --dev && xcopy /E /I /Y pkg ..\\static\\pkg"
```

Server runs on `http://127.0.0.1:3000`

Edit any file, save, and refresh your browser to see changes.
