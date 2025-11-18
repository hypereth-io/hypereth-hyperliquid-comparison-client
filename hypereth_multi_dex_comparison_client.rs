use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio_tungstenite::{connect_async, tungstenite};

#[derive(Debug, Clone)]
enum Mode {
    HyperETHHyperliquid, // Mode 1: HyperETH API server (Hyperliquid)
    Hyperliquid,         // Mode 2: Hyperliquid connection
    HyperETHAster,       // Mode 3: HyperETH API server (Aster)
    Aster,               // Mode 4: Direct Aster connection
    HyperETHLighter,     // Mode 5: HyperETH API server (Lighter)
    Lighter,             // Mode 6: Direct Lighter connection
}

// Hyperliquid WebSocket message structure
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

// HyperETH Order Book WebSocket message structures
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OrderBookData {
    #[serde(rename = "type")]
    msg_type: String, // "snapshot" or "update"
    symbol: String,
    #[allow(dead_code)]
    timestamp: Option<u64>,
    dex_processed_timestamp: Option<u64>,
    dex_received_timestamp: u64,
    hypereth_timestamp: u64,
}

#[derive(Debug, Deserialize)]
struct HyperETHParams {
    #[allow(dead_code)]
    channel: String,
    #[allow(dead_code)]
    subscription: String,
    result: OrderBookData,
}

// HyperETH WebSocket message structure
#[derive(Debug, Deserialize)]
struct HyperETHMessage {
    #[allow(dead_code)]
    jsonrpc: String,
    #[allow(dead_code)]
    method: Option<String>,
    id: Option<u64>,
    result: Option<serde_json::Value>,
    params: Option<HyperETHParams>,
}

// Aster WebSocket message structure (Depth Update)
#[derive(Debug, Deserialize)]
struct AsterMessage {
    stream: String,
    data: AsterDepthData,
}

#[derive(Debug, Deserialize)]
struct AsterDepthData {
    #[serde(rename = "E")]
    event_time: u64, // event time (timestamp in milliseconds)
    #[serde(rename = "T")]
    transaction_time: u64, // transaction time (timestamp in milliseconds)
    #[serde(rename = "s")]
    symbol: String,
    #[serde(rename = "b")]
    bids: Vec<[String; 2]>, // Array of [price, quantity] pairs - multiple levels
    #[serde(rename = "a")]
    asks: Vec<[String; 2]>, // Array of [price, quantity] pairs - multiple levels
}

// Lighter REST API structures
#[derive(Debug, Deserialize)]
struct OrderBookDetailsResponse {
    #[allow(dead_code)]
    code: i32,
    #[allow(dead_code)]
    message: Option<String>,
    order_book_details: Vec<OrderBookDetail>,
}

#[derive(Debug, Deserialize)]
struct OrderBookDetail {
    symbol: String,
    market_id: u8,
}

// Lighter WebSocket message structure
#[derive(Debug, Deserialize)]
struct LighterMessage {
    #[serde(rename = "type")]
    msg_type: String,
    channel: Option<String>,
    order_book: Option<LighterOrderBook>,
}

#[derive(Debug, Deserialize)]
struct LighterOrderBook {
    bids: Vec<LighterOrderBookLevel>,
    asks: Vec<LighterOrderBookLevel>,
}

#[derive(Debug, Deserialize)]
struct LighterOrderBookLevel {
    price: String,
    size: String,
}

fn print_usage() {
    println!("Usage: {} <mode>", env::args().next().unwrap());
    println!();
    println!("Modes:");
    println!("  1, hypereth-hyperliquid - Connect to HyperETH API server (Hyperliquid)");
    println!("  2, hyperliquid          - Connect to Hyperliquid WebSocket");
    println!("  3, hypereth-aster       - Connect to HyperETH API server (Aster)");
    println!("  4, aster                - Connect directly to Aster WebSocket (depth updates)");
    println!("  5, hypereth-lighter     - Connect to HyperETH API server (Lighter)");
    println!("  6, lighter              - Connect directly to Lighter WebSocket");
    println!();
    println!("Examples:");
    println!("  {} 1", env::args().next().unwrap());
    println!("  {} hypereth-hyperliquid", env::args().next().unwrap());
    println!("  {} 2", env::args().next().unwrap());
    println!("  {} hyperliquid", env::args().next().unwrap());
    println!("  {} 3", env::args().next().unwrap());
    println!("  {} hypereth-aster", env::args().next().unwrap());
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
        "1" | "hypereth-hyperliquid" => Mode::HyperETHHyperliquid,
        "2" | "hyperliquid" => Mode::Hyperliquid,
        "3" | "hypereth-aster" => Mode::HyperETHAster,
        "4" | "aster" => Mode::Aster,
        "5" | "hypereth-lighter" => Mode::HyperETHLighter,
        "6" | "lighter" => Mode::Lighter,
        _ => {
            eprintln!("Error: Invalid mode '{}'", args[1]);
            println!();
            print_usage();
            std::process::exit(1);
        }
    };

    match mode {
        Mode::HyperETHHyperliquid => run_hypereth_hyperliquid_mode().await,
        Mode::Hyperliquid => run_hyperliquid_mode().await,
        Mode::HyperETHAster => run_hypereth_aster_mode().await,
        Mode::Aster => run_aster_mode().await,
        Mode::HyperETHLighter => run_hypereth_lighter_mode().await,
        Mode::Lighter => run_lighter_mode().await,
    }
}

async fn run_hypereth_mode(mode_num: u8, platform: &str) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "=== Mode {}: HyperETH API Server Connection ({}) ===",
        mode_num, platform
    );

    // Read API key from environment variable
    let api_key = env::var("HYPERETH_API_KEY").unwrap_or_else(|_| {
        eprintln!("Warning: HYPERETH_API_KEY environment variable not set!");
        eprintln!("Please set it before running: export HYPERETH_API_KEY=your_api_key");
        eprintln!("Continuing without API key (connection may fail)...\n");
        String::new()
    });

    println!("Connecting to HyperETH WebSocket...");

    let url = format!("wss://api.hypereth.io/v2/{}/ws", platform.to_lowercase());

    // Build WebSocket request with custom header
    let request = tungstenite::http::Request::builder()
        .uri(&url)
        .header("Host", "api.hypereth.io")
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .header("Sec-WebSocket-Version", "13")
        .header(
            "Sec-WebSocket-Key",
            tungstenite::handshake::client::generate_key(),
        )
        .header("x-api-key", api_key)
        .body(())?;

    let (ws_stream, _) = connect_async(request).await?;
    println!("Connected to {}", url);

    let (mut write, mut read) = ws_stream.split();

    // Subscribe to order_book for ETH using HyperETH format
    let subscribe_msg = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "subscribe",
        "params": ["order_book", {"symbols": ["ETH"]}]
    });

    println!("Subscribing to order_book for ETH...");
    write
        .send(tungstenite::Message::Text(subscribe_msg.to_string().into()))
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
                            let order_book = params.result;

                            println!(
                                "=== Order Book {} for {} ===",
                                order_book.msg_type.to_uppercase(),
                                order_book.symbol
                            );

                            // Calculate all latency metrics (only if dex_processed_timestamp is available)
                            if let Some(dex_processed) = order_book.dex_processed_timestamp {
                                let original_latency = receive_time.saturating_sub(dex_processed);
                                let hypereth_receive_diff = order_book
                                    .dex_received_timestamp
                                    .saturating_sub(dex_processed);
                                let hypereth_processing_time = order_book
                                    .hypereth_timestamp
                                    .saturating_sub(order_book.dex_received_timestamp);
                                let client_server_gap =
                                    receive_time.saturating_sub(order_book.hypereth_timestamp);
                                let total_hypereth_latency =
                                    order_book.hypereth_timestamp.saturating_sub(dex_processed);

                                println!("  DEX processed timestamp:    {} ms", dex_processed);
                                println!(
                                    "  DEX received timestamp:     {} ms",
                                    order_book.dex_received_timestamp
                                );
                                println!(
                                    "  HyperETH timestamp:         {} ms",
                                    order_book.hypereth_timestamp
                                );
                                println!("  Client receive timestamp:   {} ms", receive_time);
                                println!();
                                println!("  📊 Latency Breakdown:");
                                println!("  ├─ Original message latency:      {} ms  (client - dexProcessed)", original_latency);
                                println!("  ├─ HyperETH receive diff:         {} ms  (dexReceived - dexProcessed)", hypereth_receive_diff);
                                println!("  ├─ HyperETH processing time:      {} ms  (hypereth - dexReceived)", hypereth_processing_time);
                                println!("  ├─ Client-server gap:             {} ms  (client - hypereth)", client_server_gap);
                                println!("  └─ Total HyperETH latency:        {} ms  (hypereth - dexProcessed)", total_hypereth_latency);
                            } else {
                                println!("  DEX processed timestamp:    N/A (not provided)");
                                println!(
                                    "  DEX received timestamp:     {} ms",
                                    order_book.dex_received_timestamp
                                );
                                println!(
                                    "  HyperETH timestamp:         {} ms",
                                    order_book.hypereth_timestamp
                                );
                                println!("  Client receive timestamp:   {} ms", receive_time);
                                println!();
                                println!("  📊 Latency Breakdown:");
                                println!("  Note: Cannot calculate full latency metrics without DEX processed timestamp");

                                // Still calculate what we can
                                let hypereth_processing_time = order_book
                                    .hypereth_timestamp
                                    .saturating_sub(order_book.dex_received_timestamp);
                                let client_server_gap =
                                    receive_time.saturating_sub(order_book.hypereth_timestamp);
                                println!("  ├─ HyperETH processing time:      {} ms  (hypereth - dexReceived)", hypereth_processing_time);
                                println!("  └─ Client-server gap:             {} ms  (client - hypereth)", client_server_gap);
                            }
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

async fn run_hyperliquid_mode() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Mode 2: Hyperliquid Connection ===");
    println!("Connecting to Hyperliquid WebSocket...");

    let url = "wss://api.hyperliquid.xyz/ws";
    let (ws_stream, _) = connect_async(url).await?;
    println!("Connected to {}", url);

    let (mut write, mut read) = ws_stream.split();

    // Subscribe to l2Book for ETH
    let subscribe_msg = json!({
        "method": "subscribe",
        "subscription": {
            "type": "l2Book",
            "coin": "ETH"
        }
    });

    println!("Subscribing to l2Book for ETH...");
    write
        .send(tungstenite::Message::Text(subscribe_msg.to_string().into()))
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

async fn run_aster_mode() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Mode 4: Direct Aster Connection ===");
    println!("Connecting to Aster WebSocket...");

    let url = "wss://fstream.asterdex.com/stream?streams=ethusdt@depth20";
    let (ws_stream, _) = connect_async(url).await?;
    println!("Connected to {}", url);

    let (mut write, mut read) = ws_stream.split();

    println!("Subscribed Order book for ETHUSDT");
    println!("Waiting for messages...\n");

    // Process incoming messages
    while let Some(msg) = read.next().await {
        match msg {
            Ok(tungstenite::Message::Text(text)) => {
                let receive_time = get_current_timestamp_ms();

                match serde_json::from_str::<AsterMessage>(&text) {
                    Ok(aster_msg) => {
                        // Calculate latency
                        let latency = receive_time.saturating_sub(aster_msg.data.event_time);

                        println!("=== Order Book Update (stream: {}) ===", aster_msg.stream);
                        println!("  Symbol:             {}", aster_msg.data.symbol);
                        println!();
                        println!("  ⏱️  Timestamps:");
                        println!("  ├─ Event time:          {} ms", aster_msg.data.event_time);
                        println!(
                            "  ├─ Transaction time:    {} ms",
                            aster_msg.data.transaction_time
                        );
                        println!("  ├─ Client receive time: {} ms", receive_time);
                        println!("  └─ Original Latency:    {} ms", latency);
                        println!();
                    }
                    Err(e) => {
                        println!("Failed to parse Aster message: {}", e);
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

async fn run_lighter_mode() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Mode 6: Direct Lighter Connection ===");
    println!("Resolving market ID for ETH...");

    let market_id = get_lighter_market_id("ETH").await?;
    println!("Found market_id {} for ETH", market_id);

    println!("Connecting to Lighter WebSocket...");

    let url = "wss://mainnet.zklighter.elliot.ai/stream";
    let (ws_stream, _) = connect_async(url).await?;
    println!("Connected to {}", url);

    let (mut write, mut read) = ws_stream.split();

    // Subscribe to order_book
    let subscribe_msg = json!({
        "type": "subscribe",
        "channel": format!("order_book/{}", market_id)
    });

    println!(
        "Subscribing to order_book for ETH (market_id: {})...",
        market_id
    );
    write
        .send(tungstenite::Message::Text(subscribe_msg.to_string().into()))
        .await?;

    println!("Waiting for messages...\n");

    // Process incoming messages
    while let Some(msg) = read.next().await {
        match msg {
            Ok(tungstenite::Message::Text(text)) => {
                let receive_time = get_current_timestamp_ms();

                match serde_json::from_str::<LighterMessage>(&text) {
                    Ok(lighter_msg) => {
                        match lighter_msg.msg_type.as_str() {
                            "subscribed/order_book" => {
                                println!("✓ Subscription confirmed: {:?}", lighter_msg.channel);
                            }
                            "update/order_book" => {
                                // Extract market symbol from channel (e.g., "order_book/123" -> market ID)
                                let channel_display =
                                    lighter_msg.channel.as_deref().unwrap_or("unknown");

                                println!(
                                    "=== Order Book Update (channel: {}) ===",
                                    channel_display
                                );
                                println!("  ⏱️  Timestamps:");
                                println!("  └─ Client receive time: {} ms", receive_time);
                                println!();
                                println!("  Note: Lighter does not provide DEX timestamp - cannot calculate latency");
                                println!();
                            }
                            _ => {
                                println!("Received message type: {}", lighter_msg.msg_type);
                                println!("Raw message: {}", text);
                            }
                        }
                    }
                    Err(e) => {
                        println!("Failed to parse Lighter message: {}", e);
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

async fn get_lighter_market_id(symbol: &str) -> Result<u8, Box<dyn std::error::Error>> {
    let url = "https://mainnet.zklighter.elliot.ai/api/v1/orderBookDetails";

    // Make HTTP request to get market details
    let response = reqwest::get(url).await?;
    let order_book_details: OrderBookDetailsResponse = response.json().await?;

    // Find market by symbol (case-insensitive matching)
    let symbol_upper = symbol.to_uppercase();
    for detail in order_book_details.order_book_details {
        // Match base symbol (e.g., "ETH" from "ETH/USDC")
        if detail.symbol.to_uppercase() == symbol_upper {
            return Ok(detail.market_id);
        }
    }

    Err(format!("Market not found for symbol: {}", symbol).into())
}

async fn run_hypereth_hyperliquid_mode() -> Result<(), Box<dyn std::error::Error>> {
    run_hypereth_mode(1, "Hyperliquid").await
}

async fn run_hypereth_aster_mode() -> Result<(), Box<dyn std::error::Error>> {
    run_hypereth_mode(3, "Aster").await
}

async fn run_hypereth_lighter_mode() -> Result<(), Box<dyn std::error::Error>> {
    run_hypereth_mode(5, "Lighter").await
}
