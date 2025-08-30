use futures_util::StreamExt;
use rumqttc::{v5::Incoming, AsyncClient, Event, MqttOptions, Packet, QoS};
use serde_json::Value;
use tokio_tungstenite::connect_async;

#[tokio::main]
async fn main() {
    // MQTT setup
    let mqttoptions = MqttOptions::new("rust-publisher", "mosquitto", 1883);
    let (mut client, mut evetloop) = AsyncClient::new(mqttoptions, 10);

    // Spawn MQTT event loop
    tokio::spawn(async move {
        loop {
            match evetloop.poll().await {
                Ok(Event::Incoming(Packet::ConnAck(_))) => {
                    println!("Connected to MQTT broker");
                }
                Ok(Event::Incoming(Packet::PubAck(ack))) => {
                    println!("Publish acknowledged: {:?}", ack);
                }
                Ok(Event::Incoming(other)) => {
                    println!("Other packer: {:?}", other);
                }
                Ok(Event::Outgoing(_)) => {}
                Err(e) => {
                    eprintln!("MQTT error: {:?}", e);
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                }
            }
        }
    });

    // Connect to Binance WebSocket
    let url = "wss://stream.binance.com:9443/ws/btcusdt@trade";
    let (ws_stream, _) = connect_async(url).await.expect("Failed to connect");
    println!("Connected to Binance WebSocket");

    let (_, mut read) = ws_stream.split();

    while let Some(msg) = read.next().await {
        if let Ok(msg) = msg {
            if msg.is_text() {
                if let Ok(json_obj) = serde_json::from_str::<Value>(msg.to_text().unwrap()) {
                    if let Some(price) = json_obj["p"].as_str() {
                        let payload =
                            format!("{{\"sensor_id\": \"btc-price\", \"value\": {}}}", price);

                        if let Err(e) = client
                            .publish("factory/sensors/price", QoS::AtMostOnce, false, payload)
                            .await
                        {
                            eprintln!("Failed to publish to MQTT: {:?}", e);
                        } else {
                            println!("Published price: {}", price);
                        }
                    }
                }
            }
        }
    }
}
