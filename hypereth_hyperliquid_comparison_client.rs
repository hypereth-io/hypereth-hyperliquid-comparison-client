use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio_tungstenite::{connect_async, tungstenite};

#[derive(Debug, Clone)]
enum Mode {
    Direct,    // Mode 1: Direct Hyperliquid connection
    HyperETH,  // Mode 2: HyperETH API server
}

// Hyperliquid direct WebSocket message structure
#[derive(Debug, Deserialize, Serialize)]
struct WsMessage {
    channel: String,
    data: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct L2BookData {
    coin: String,
    time: u64, // timestamp in milliseconds
    levels: Vec<Vec<serde_json::Value>>,
}

// HyperETH WebSocket message structure
#[derive(Debug, Deserialize)]
struct HyperETHMessage {
    jsonrpc: String,
    method: Option<String>,
    id: Option<u64>,
    result: Option<serde_json::Value>,
    params: Option<HyperETHParams>,
}

#[derive(Debug, Deserialize)]
struct HyperETHParams {
    channel: String,
    subscription: String,
    result: TickerData,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TickerData {
    symbol: String,
    timestamp: u64,
    dex_processed_timestamp: u64,
    dex_received_timestamp: u64,
    hypereth_timestamp: u64,
    bid: String,
    bid_size: String,
    ask: String,
    ask_size: String,
    last: String,
    volume: String,
    change: Option<String>,
    change_percent: Option<String>,
}

fn print_usage() {
    println!("Usage: {} <mode>", env::args().next().unwrap());
    println!();
    println!("Modes:");
    println!("  1, direct    - Connect directly to Hyperliquid WebSocket");
    println!("  2, hypereth  - Connect to HyperETH API server");
    println!();
    println!("Examples:");
    println!("  {} 1", env::args().next().unwrap());
    println!("  {} direct", env::args().next().unwrap());
    println!("  {} 2", env::args().next().unwrap());
    println!("  {} hypereth", env::args().next().unwrap());
}

fn get_current_timestamp_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        std::process::exit(1);
    }

    let mode = match args[1].to_lowercase().as_str() {
        "1" | "direct" => Mode::Direct,
        "2" | "hypereth" => Mode::HyperETH,
        _ => {
            eprintln!("Error: Invalid mode '{}'", args[1]);
            println!();
            print_usage();
            std::process::exit(1);
        }
    };

    match mode {
        Mode::Direct => run_direct_mode().await,
        Mode::HyperETH => run_hypereth_mode().await,
    }
}

async fn run_direct_mode() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Mode 1: Direct Hyperliquid Connection ===");
    println!("Connecting to Hyperliquid WebSocket...");

    let url = "wss://api.hyperliquid.xyz/ws";
    let (ws_stream, _) = connect_async(url).await?;
    println!("Connected to {}", url);

    let (mut write, mut read) = ws_stream.split();

    // Subscribe to l2Book for XPL
    let subscribe_msg = json!({
        "method": "subscribe",
        "subscription": {
            "type": "l2Book",
            "coin": "XPL"
        }
    });

    println!("Subscribing to l2Book for XPL...");
    write
        .send(tungstenite::Message::Text(subscribe_msg.to_string()))
        .await?;

    println!("Waiting for messages...\n");

    // Process incoming messages
    while let Some(msg) = read.next().await {
        match msg {
            Ok(tungstenite::Message::Text(text)) => {
                let receive_time = get_current_timestamp_ms();

                match serde_json::from_str::<WsMessage>(&text) {
                    Ok(ws_msg) => match ws_msg.channel.as_str() {
                        "subscriptionResponse" => {
                            println!("✓ Subscription confirmed: {}", ws_msg.data);
                        }
                        "l2Book" => {
                            if let Ok(l2_data) =
                                serde_json::from_value::<L2BookData>(ws_msg.data.clone())
                            {
                                let message_timestamp = l2_data.time;
                                let latency = receive_time.saturating_sub(message_timestamp);

                                println!("=== L2 Book Update for {} ===", l2_data.coin);
                                println!("  Message timestamp:  {} ms", message_timestamp);
                                println!("  Receive timestamp:  {} ms", receive_time);
                                println!("  Original latency:   {} ms", latency);
                                println!("  Bid/Ask levels:     {} levels", l2_data.levels.len());
                                println!();
                            } else if let Some(time) =
                                ws_msg.data.get("time").and_then(|t| t.as_u64())
                            {
                                let latency = receive_time.saturating_sub(time);
                                println!("=== L2 Book Update ===");
                                println!("  Message timestamp:  {} ms", time);
                                println!("  Receive timestamp:  {} ms", receive_time);
                                println!("  Original latency:   {} ms", latency);
                                println!();
                            } else {
                                println!("Received l2Book data (no timestamp): {:?}", ws_msg.data);
                            }
                        }
                        _ => {
                            println!("Received message on channel: {}", ws_msg.channel);
                        }
                    },
                    Err(e) => {
                        println!("Failed to parse message: {}", e);
                        println!("Raw message: {}", text);
                    }
                }
            }
            Ok(tungstenite::Message::Close(_)) => {
                println!("Connection closed by server");
                break;
            }
            Ok(tungstenite::Message::Ping(data)) => {
                write.send(tungstenite::Message::Pong(data)).await?;
            }
            Err(e) => {
                eprintln!("Error receiving message: {}", e);
                break;
            }
            _ => {}
        }
    }

    println!("WebSocket connection terminated");
    Ok(())
}

async fn run_hypereth_mode() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Mode 2: HyperETH API Server Connection ===");

    // Read API key from environment variable
    let api_key = env::var("HYPERETH_API_KEY").unwrap_or_else(|_| {
        eprintln!("Warning: HYPERETH_API_KEY environment variable not set!");
        eprintln!("Please set it before running: export HYPERETH_API_KEY=your_api_key");
        eprintln!("Continuing without API key (connection may fail)...\n");
        String::new()
    });

    println!("Connecting to HyperETH WebSocket...");

    let url = "wss://api.hypereth.io/v2/hyperliquid/ws";

    // Build WebSocket request with custom header
    let request = tungstenite::http::Request::builder()
        .uri(url)
        .header("Host", "api.hypereth.io")
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .header("Sec-WebSocket-Version", "13")
        .header("Sec-WebSocket-Key", tungstenite::handshake::client::generate_key())
        .header("x-api-key", api_key)
        .body(())?;

    let (ws_stream, _) = connect_async(request).await?;
    println!("Connected to {}", url);

    let (mut write, mut read) = ws_stream.split();

    // Subscribe to ticker for XPL using HyperETH format
    let subscribe_msg = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "subscribe",
        "params": ["ticker", {"symbols": ["XPL"]}]
    });

    println!("Subscribing to ticker for XPL...");
    write
        .send(tungstenite::Message::Text(subscribe_msg.to_string()))
        .await?;

    println!("Waiting for messages...\n");

    // Process incoming messages
    while let Some(msg) = read.next().await {
        match msg {
            Ok(tungstenite::Message::Text(text)) => {
                let receive_time = get_current_timestamp_ms();

                match serde_json::from_str::<HyperETHMessage>(&text) {
                    Ok(hypereth_msg) => {
                        // Check if it's a subscription confirmation
                        if hypereth_msg.result.is_some() && hypereth_msg.id.is_some() {
                            println!("✓ Subscription confirmed: {:?}", hypereth_msg.result);
                            continue;
                        }

                        // Check if it's a subscription data message
                        if let Some(params) = hypereth_msg.params {
                            let ticker = params.result;

                            // Calculate all latency metrics
                            let original_latency = receive_time.saturating_sub(ticker.dex_processed_timestamp);
                            let hypereth_receive_diff = ticker.dex_received_timestamp.saturating_sub(ticker.dex_processed_timestamp);
                            let hypereth_processing_time = ticker.hypereth_timestamp.saturating_sub(ticker.dex_received_timestamp);
                            let client_server_gap = receive_time.saturating_sub(ticker.hypereth_timestamp);
                            let total_hypereth_latency = ticker.hypereth_timestamp.saturating_sub(ticker.dex_processed_timestamp);

                            println!("=== Ticker Update for {} ===", ticker.symbol);
                            println!("  DEX processed timestamp:    {} ms", ticker.dex_processed_timestamp);
                            println!("  DEX received timestamp:     {} ms", ticker.dex_received_timestamp);
                            println!("  HyperETH timestamp:         {} ms", ticker.hypereth_timestamp);
                            println!("  Client receive timestamp:   {} ms", receive_time);
                            println!();
                            println!("  📊 Latency Breakdown:");
                            println!("  ├─ Original message latency:      {} ms  (client - dexProcessed)", original_latency);
                            println!("  ├─ HyperETH receive diff:         {} ms  (dexReceived - dexProcessed)", hypereth_receive_diff);
                            println!("  ├─ HyperETH processing time:      {} ms  (hypereth - dexReceived)", hypereth_processing_time);
                            println!("  ├─ Client-server gap:             {} ms  (client - hypereth)", client_server_gap);
                            println!("  └─ Total HyperETH latency:        {} ms  (hypereth - dexProcessed)", total_hypereth_latency);
                            println!();
                            println!("  💰 Market Data:");
                            println!("  ├─ Bid: {} ({} size)", ticker.bid, ticker.bid_size);
                            println!("  ├─ Ask: {} ({} size)", ticker.ask, ticker.ask_size);
                            println!("  ├─ Last: {}", ticker.last);
                            println!("  └─ Volume: {}", ticker.volume);
                            println!();
                        }
                    }
                    Err(e) => {
                        println!("Failed to parse HyperETH message: {}", e);
                        println!("Raw message: {}", text);
                    }
                }
            }
            Ok(tungstenite::Message::Close(_)) => {
                println!("Connection closed by server");
                break;
            }
            Ok(tungstenite::Message::Ping(data)) => {
                write.send(tungstenite::Message::Pong(data)).await?;
            }
            Err(e) => {
                eprintln!("Error receiving message: {}", e);
                break;
            }
            _ => {}
        }
    }

    println!("WebSocket connection terminated");
    Ok(())
}
