# IoT Demo Pipeline (Rust + MQTT + InfluxDB + Grafana)

This project is a demo IoT data pipeline built with **Rust** and containerized with **Docker Compose**.  
It simulates a real-world Industry 4.0 / IIoT setup where sensor data is collected, transported, stored, and visualized.

---

## 🚀 Features

- **Rust Publisher**  
  Connects to Binance WebSocket (`wss://stream.binance.com:9443/ws/btcusdt@trade`)  
  and publishes live BTC price as "sensor data" to an MQTT broker.

- **Rust Processor**  
  Subscribes to MQTT topics, parses JSON payloads, and writes data into InfluxDB.

- **Mosquitto (MQTT Broker)**  
  Lightweight MQTT broker for message transport.

- **InfluxDB (Time-Series Database)**  
  Stores sensor data for querying and visualization.

- **Grafana**  
  Pre-provisioned with:
  - InfluxDB data source
  - A dashboard showing BTC price over time
  - A stat panel with the latest BTC price

---

## 🏗️ Architecture
