# Project AURA: Autonomous Ultra-Resilient Architecture
**High-Throughput Distributed Telemetry Ingestion & Autonomous Failover Engine**

[![Live Demo](https://img.shields.io/badge/Demo-Live%20Dashboard-00f2fe?style=for-the-badge)](https://aura-telemetry-engine-2vhyni0r1-balishwar-nithin.vercel.app)
[![Engine](https://img.shields.io/badge/Rust-Bare--Metal%20Speed-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Cloud](https://img.shields.io/badge/Deploy-Render%20%2B%20Vercel-blueviolet?style=for-the-badge)](https://render.com)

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
