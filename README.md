# Project AURA: Autonomous Ultra-Resilient Architecture
**High-Throughput Distributed Telemetry Ingestion & Autonomous Failover Engine**

## 🚀 Live Production Deployment
**Live Web Dashboard:** https://aura-telemetry-engine-2vhyni0r1-balishwar-nithin.vercel.app

> ⚡ **Cloud Spin-Up Note:** The backend is hosted on Render's free tier. If the service is idle, the initial container wake-up may take ~45–50 seconds. Once awake, telemetry streams at real-time speeds with zero latency.

## 📌 Executive Summary
Project AURA is a mission-critical telemetry processing engine engineered in Rust to monitor, detect, and self-heal from sensor anomalies in real time during aerospace flight profiles (SpaceX Falcon 9 dataset). It streams live flight data across a decoupled cloud topology using persistent WebSockets (`wss://`), running statistical drift detection with zero heap allocations.

---

## 🏗️ System Architecture
```text
[ SpaceX Telemetry Source ]
           │
           ▼
[ Rust Autonomous Kernel (Render Cloud) ]
  ├── Multi-Threaded WebSocket Hub (Port 10000)
  ├── O(1) Memory Welford Drift Analytics
  └── Physics Model Sensor Failover Engine
           │
           ▼ (Secure WSS Broadcast)
[ Vercel Edge 3D / Real-Time Telemetry Deck ]
  ├── Real-Time Chart.js Trajectory Tracking
  └── Autonomous State Machine (NORMAL ➔ WARNING ➔ CRITICAL ➔ HEALED)
