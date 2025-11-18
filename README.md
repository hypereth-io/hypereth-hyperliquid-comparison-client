# Multi-DEX WebSocket Latency Comparison Client

A WebSocket client for testing latency across multiple DEX platforms: Hyperliquid, Aster, and Lighter, with HyperETH API server support.

## Features

This client supports six modes:

### Mode 1: HyperETH API Server Connection (Hyperliquid)
Connect to HyperETH's API server for Hyperliquid and subscribe to order book data for ETH.

**Endpoint:** `wss://api.hypereth.io/v2/hyperliquid/ws`

**Subscription:** Order book snapshots and updates

**Metrics displayed:**
1. **Original message latency**: `client_receive_time - dexProcessedTimestamp`
2. **HyperETH receive diff**: `dexReceivedTimestamp - dexProcessedTimestamp`
3. **HyperETH processing time**: `hyperethTimestamp - dexReceivedTimestamp`
4. **Client-server gap**: `client_receive_time - hyperethTimestamp`
5. **Total HyperETH latency**: `hyperethTimestamp - dexProcessedTimestamp`

**Note:** Some messages may not include `dexProcessedTimestamp`. In those cases, only partial latency metrics are calculated.

### Mode 2: Hyperliquid Connection
Connect directly to Hyperliquid's WebSocket API and subscribe to l2Book data for ETH.

**Endpoint:** `wss://api.hyperliquid.xyz/ws`

**Metrics displayed:**
- Original message latency: `client_receive_time - dex_timestamp`

### Mode 3: HyperETH API Server Connection (Aster)
Connect to HyperETH's API server for Aster and subscribe to order book data for ETH.

**Endpoint:** `wss://api.hypereth.io/v2/aster/ws`

**Subscription:** Order book snapshots and updates

**Metrics displayed:**
1. **Original message latency**: `client_receive_time - dexProcessedTimestamp`
2. **HyperETH receive diff**: `dexReceivedTimestamp - dexProcessedTimestamp`
3. **HyperETH processing time**: `hyperethTimestamp - dexReceivedTimestamp`
4. **Client-server gap**: `client_receive_time - hyperethTimestamp`
5. **Total HyperETH latency**: `hyperethTimestamp - dexProcessedTimestamp`

**Note:** Some messages may not include `dexProcessedTimestamp`. In those cases, only partial latency metrics are calculated.

### Mode 4: Direct Aster Connection
Connect directly to Aster's WebSocket API and subscribe to depth20 stream for ETHUSDT (20-level order book depth).

**Endpoint:** `wss://fstream.asterdex.com/stream?streams=ethusdt@depth20`

**Metrics displayed:**
- Original latency: `client_receive_time - event_time`

### Mode 5: HyperETH API Server Connection (Lighter)
Connect to HyperETH's API server for Lighter and subscribe to order book data for ETH.

**Endpoint:** `wss://api.hypereth.io/v2/lighter/ws`

**Subscription:** Order book snapshots and updates

**Metrics displayed:**
1. **Original message latency**: `client_receive_time - dexProcessedTimestamp`
2. **HyperETH receive diff**: `dexReceivedTimestamp - dexProcessedTimestamp`
3. **HyperETH processing time**: `hyperethTimestamp - dexReceivedTimestamp`
4. **Client-server gap**: `client_receive_time - hyperethTimestamp`
5. **Total HyperETH latency**: `hyperethTimestamp - dexProcessedTimestamp`

**Note:** Some messages may not include `dexProcessedTimestamp`. In those cases, only partial latency metrics are calculated.

### Mode 6: Direct Lighter Connection
Connect directly to Lighter's WebSocket API and subscribe to order book data for ETH.

**Endpoint:** `wss://mainnet.zklighter.elliot.ai/stream`

**Subscription:** Order book updates (requires market_id lookup via REST API)

**Metrics displayed:**
- Receive timestamp only (Lighter does not provide DEX timestamp)

**Note:** This mode first queries the REST API at `https://mainnet.zklighter.elliot.ai/api/v1/orderBookDetails` to resolve the market_id for ETH, then subscribes to the order book channel.

## Usage

### Build the client
```bash
cargo build --release
```

### Run Mode 1 (HyperETH-Hyperliquid)
First, set the API key environment variable:
```bash
export HYPERETH_API_KEY=your_api_key_here
```

Then run the client:
```bash
cargo run -- 1
# or
cargo run -- hypereth-hyperliquid
```

### Run Mode 2 (Hyperliquid Direct)
```bash
cargo run -- 2
# or
cargo run -- hyperliquid
```

### Run Mode 3 (HyperETH-Aster)
First, set the API key environment variable:
```bash
export HYPERETH_API_KEY=your_api_key_here
```

Then run the client:
```bash
cargo run -- 3
# or
cargo run -- hypereth-aster
```

### Run Mode 4 (Aster Direct)
```bash
cargo run -- 4
# or
cargo run -- aster
```

### Run Mode 5 (HyperETH-Lighter)
First, set the API key environment variable:
```bash
export HYPERETH_API_KEY=your_api_key_here
```

Then run the client:
```bash
cargo run -- 5
# or
cargo run -- hypereth-lighter
```

### Run Mode 6 (Lighter Direct)
```bash
cargo run -- 6
# or
cargo run -- lighter
```

## Example Output

### Mode 1: HyperETH-Hyperliquid
```
=== Mode 1: HyperETH API Server Connection (Hyperliquid) ===
Connecting to HyperETH WebSocket...
Connected to wss://api.hypereth.io/v2/hyperliquid/ws
Subscribing to order_book for ETH...
Waiting for messages...

✓ Subscription confirmed: ...

=== Order Book SNAPSHOT for ETH ===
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
```

### Mode 2: Hyperliquid
```
=== Mode 2: Hyperliquid Connection ===
Connecting to Hyperliquid WebSocket...
Connected to wss://api.hyperliquid.xyz/ws
Subscribing to l2Book for ETH...
Waiting for messages...

✓ Subscription confirmed: ...

=== L2 Book Update for ETH ===
  Message timestamp:  1762877615772 ms
  Receive timestamp:  1762877615850 ms
  Original latency:   78 ms
  Bid/Ask levels:     20 levels
```

### Mode 3: HyperETH-Aster
```
=== Mode 3: HyperETH API Server Connection (Aster) ===
Connecting to HyperETH WebSocket...
Connected to wss://api.hypereth.io/v2/aster/ws
Subscribing to order_book for ETH...
Waiting for messages...

✓ Subscription confirmed: ...

=== Order Book UPDATE for ETH ===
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
```

### Mode 4: Direct Aster
```
=== Mode 4: Direct Aster Connection ===
Connecting to Aster WebSocket...
Connected to wss://fstream.asterdex.com/stream?streams=ethusdt@depth20
Subscribed Order book for ETHUSDT
Waiting for messages...

=== Order Book Update (stream: ethusdt@depth20) ===
  Symbol:             ETHUSDT

  ⏱️  Timestamps:
  ├─ Event time:          1762877615772 ms
  ├─ Transaction time:    1762877615772 ms
  ├─ Client receive time: 1762877615850 ms
  └─ Original Latency:    78 ms
```

### Mode 5: HyperETH-Lighter
```
=== Mode 5: HyperETH API Server Connection (Lighter) ===
Connecting to HyperETH WebSocket...
Connected to wss://api.hypereth.io/v2/lighter/ws
Subscribing to order_book for ETH...
Waiting for messages...

✓ Subscription confirmed: ...

=== Order Book SNAPSHOT for ETH ===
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
```

### Mode 6: Direct Lighter
```
=== Mode 6: Direct Lighter Connection ===
Resolving market ID for ETH...
Found market_id 0 for ETH
Connecting to Lighter WebSocket...
Connected to wss://mainnet.zklighter.elliot.ai/stream
Subscribing to order_book for ETH (market_id: 0)...
Waiting for messages...

✓ Subscription confirmed: Some("order_book/0")

=== Order Book Update (channel: order_book/0) ===
  ⏱️  Timestamps:
  └─ Client receive time: 1762877615850 ms

  Note: Lighter does not provide DEX timestamp - cannot calculate latency
```

## Environment Variables

### Modes 1, 3, 5 (All HyperETH API modes) - Required
- `HYPERETH_API_KEY`: API key for authenticating with HyperETH API server

All three HyperETH modes require the HyperETH API key:
- Mode 1: HyperETH-Hyperliquid
- Mode 3: HyperETH-Aster
- Mode 5: HyperETH-Lighter

Example:
```bash
export HYPERETH_API_KEY=your_api_key_here
cargo run -- 1  # or 3, or 5
```

**Note**: If the environment variable is not set, the client will print a warning and continue, but the connection will likely fail without a valid API key.

## Dependencies

- `tokio`: Async runtime
- `tokio-tungstenite`: WebSocket client with custom header support
- `futures-util`: Async utilities
- `serde` & `serde_json`: JSON serialization/deserialization
- `reqwest`: HTTP client (for Lighter REST API market_id lookup)

## Notes

- All timestamps are in milliseconds (Unix epoch)
- The client will automatically handle WebSocket ping/pong frames
- Press `Ctrl+C` to stop the client
- Modes 1, 3, 5 (all HyperETH modes) require a valid API key in the `HYPERETH_API_KEY` environment variable
- HyperETH modes (1, 3, 5) all subscribe to order_book data for ETH symbol
- Mode 2 (Direct Hyperliquid) subscribes to l2Book stream for ETH
- Mode 4 (Direct Aster) subscribes to depth20 stream for ETHUSDT (20-level order book depth)
- Mode 6 (Direct Lighter) dynamically resolves the market_id for ETH via REST API, then subscribes to order_book channel
- Each mode runs independently to allow focused latency testing per platform
- Some HyperETH messages may not include `dexProcessedTimestamp`, in which case partial latency metrics are shown
