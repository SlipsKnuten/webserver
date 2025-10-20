let ws;
let wasm;

function connectWebSocket() {
    ws = new WebSocket('ws://127.0.0.1:3000/ws');
    
    ws.onopen = () => {
        addMessage('Connected to WebSocket!');
    };
    
    ws.onmessage = (event) => {
        addMessage(`Server: ${event.data}`);
    };
    
    ws.onerror = (error) => {
        addMessage('WebSocket error!');
    };
    
    ws.onclose = () => {
        addMessage('Disconnected from WebSocket');
    };
}

function addMessage(text) {
    const messagesDiv = document.getElementById('messages');
    const messageDiv = document.createElement('div');
    messageDiv.className = 'message';
    messageDiv.textContent = text;
    messagesDiv.appendChild(messageDiv);
}

async function loadWasm() {
    try {
        const wasmModule = await import('./pkg/wasm_module.js');
        // Initialize the WASM - this loads the .wasm binary
        await wasmModule.default();
        wasm = wasmModule;
        console.log('WASM loaded and initialized successfully');
    } catch (err) {
        console.error('Failed to load WASM:', err);
        document.getElementById('wasmResult').textContent =
            'WASM not loaded yet. Build it first!';
    }
}

document.getElementById('sendBtn').addEventListener('click', () => {
    const input = document.getElementById('messageInput');
    const message = input.value;
    if (message && ws && ws.readyState === WebSocket.OPEN) {
        ws.send(message);
        addMessage(`You: ${message}`);
        input.value = '';
    }
});

document.getElementById('messageInput').addEventListener('keypress', (e) => {
    if (e.key === 'Enter') {
        document.getElementById('sendBtn').click();
    }
});

document.getElementById('wasmBtn').addEventListener('click', () => {
    if (wasm) {
        const result = wasm.greet('Developer');
        document.getElementById('wasmResult').textContent = result;
        console.log('🔥 Hot reload test: WASM function called!');
    } else {
        document.getElementById('wasmResult').textContent =
            'WASM not loaded. Build the WASM module first!';
    }
});

connectWebSocket();
loadWasm();