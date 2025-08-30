use chrono::Utc;
use influxdb::{Client as InfluxClient, WriteQuery};
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS};
use serde_json::Value;

#[tokio::main]
async fn main() {
    let influx = InfluxClient::new("http://influxdb:8086", "iot_demo");

    let mqttoption = MqttOptions::new("processor", "mosquitto", 1883);
    let (mut client, mut eventloop) = AsyncClient::new(mqttoption, 10);

    client
        .subscribe("factory/sensors/+", QoS::AtLeastOnce)
        .await
        .unwrap();

    loop {
        match eventloop.poll().await {
            Ok(Event::Incoming(Incoming::Publish(p))) => {
                if let Ok(payload) = String::from_utf8(p.payload.to_vec()) {
                    if let Ok(json) = serde_json::from_str::<Value>(&payload) {
                        if let Some(value) = json["value"].as_f64() {
                            let write_query = WriteQuery::new(Utc::now().into(), "sensor_data")
                                .add_field("value", value)
                                .add_tag(
                                    "sensor_id",
                                    json["sensor_id"].as_str().unwrap_or("unknown"),
                                );

                            // ✅ Await the query
                            match influx.query(&write_query).await {
                                Ok(_) => println!("Wrote to InfluxDB: {:?}", json),
                                Err(e) => eprintln!("Failed to write to InfluxDB: {:?}", e),
                            }
                        }
                    }
                }
            }
            Ok(_) => {}
            Err(e) => eprintln!("MQTT error: {:?}", e),
        }
    }
}
