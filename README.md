# Hyperliquid WebSocket Client

A simple WebSocket client for testing latency between Hyperliquid DEX and HyperETH API server.

## Features

This client supports two modes:

### Mode 1: Direct Hyperliquid Connection
Connect directly to Hyperliquid's WebSocket API and subscribe to l2Book data for XPL coin.

**Metrics displayed:**
- Original message latency: `client_receive_time - dex_timestamp`

### Mode 2: HyperETH API Server Connection
Connect to HyperETH's staging API server and subscribe to ticker data for XPL coin.

**Metrics displayed:**
1. **Original message latency**: `client_receive_time - dexProcessedTimestamp`
2. **HyperETH receive diff**: `dexReceivedTimestamp - dexProcessedTimestamp`
3. **HyperETH processing time**: `hyperethTimestamp - dexReceivedTimestamp`
4. **Client-server gap**: `client_receive_time - hyperethTimestamp`
5. **Total HyperETH latency**: `hyperethTimestamp - dexProcessedTimestamp`

## Usage

### Build the client
```bash
cd test_simple_client
cargo build --release
```

### Run Mode 1 (Direct Hyperliquid)
```bash
cargo run -- 1
# or
cargo run -- direct
```

### Run Mode 2 (HyperETH API)
First, set the API key environment variable:
```bash
export HYPERETH_API_KEY=your_api_key_here
```

Then run the client:
```bash
cargo run -- 2
# or
cargo run -- hypereth
```

## Example Output

### Mode 1: Direct Hyperliquid
```
=== Mode 1: Direct Hyperliquid Connection ===
Connecting to Hyperliquid WebSocket...
Connected to wss://api.hyperliquid.xyz/ws
Subscribing to l2Book for XPL...
Waiting for messages...

✓ Subscription confirmed: ...

=== L2 Book Update for XPL ===
  Message timestamp:  1762877615772 ms
  Receive timestamp:  1762877615850 ms
  Original latency:   78 ms
  Bid/Ask levels:     20 levels
```

### Mode 2: HyperETH API
```
=== Mode 2: HyperETH API Server Connection ===
Connecting to HyperETH WebSocket...
Connected to wss://api-staging.hypereth.io/v2/hyperliquid/ws
Subscribing to ticker for XPL...
Waiting for messages...

✓ Subscription confirmed: ...

=== Ticker Update for XPL ===
  DEX processed timestamp:    1762877615772 ms
  DEX received timestamp:     1762877616103 ms
  HyperETH timestamp:         1762877616103 ms
  Client receive timestamp:   1762877616180 ms

  📊 Latency Breakdown:
  ├─ Original message latency:      408 ms  (client - dexProcessed)
  ├─ HyperETH receive diff:         331 ms  (dexReceived - dexProcessed)
  ├─ HyperETH processing time:      0 ms    (hypereth - dexReceived)
  ├─ Client-server gap:             77 ms   (client - hypereth)
  └─ Total HyperETH latency:        331 ms  (hypereth - dexProcessed)

  💰 Market Data:
  ├─ Bid: 0.28775 (36555.0 size)
  ├─ Ask: 0.28776 (600.0 size)
  ├─ Last: 0.2877
  └─ Volume: 181539.0
```

## Environment Variables

### Mode 2 (HyperETH API) - Required
- `HYPERETH_API_KEY`: API key for authenticating with HyperETH API server

Example:
```bash
export HYPERETH_API_KEY=abc
cargo run -- 2
```

**Note**: If the environment variable is not set, the client will print a warning and continue, but the connection will likely fail without a valid API key.

## Dependencies

- `tokio`: Async runtime
- `tokio-tungstenite`: WebSocket client with custom header support
- `futures-util`: Async utilities
- `serde` & `serde_json`: JSON serialization/deserialization

## Notes

- All timestamps are in milliseconds (Unix epoch)
- The client will automatically handle WebSocket ping/pong frames
- Press `Ctrl+C` to stop the client
- Mode 2 requires a valid API key in the `HYPERETH_API_KEY` environment variable
