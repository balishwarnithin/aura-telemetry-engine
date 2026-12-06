use std::error::Error;
use std::fs::File;
use std::net::TcpListener;
use std::thread;
use std::time::Duration;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tungstenite::{accept, Message};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TelemetryFrame {
    pub time: f64,
    pub velocity: f64,
    pub altitude: f64,
    pub acceleration: f64,
    pub pressure: f64,
}

// --- WELFORD'S ALGORITHM ---
struct StreamingStats {
    count: f64,
    mean: f64,
    m2: f64,
}

impl StreamingStats {
    fn new() -> Self {
        Self { count: 0.0, mean: 0.0, m2: 0.0 }
    }

    fn update(&mut self, value: f64) {
        self.count += 1.0;
        let delta = value - self.mean;
        self.mean += delta / self.count;
        let delta2 = value - self.mean;
        self.m2 += delta * delta2;
    }

    fn z_score(&self, value: f64) -> f64 {
        let sd = if self.count < 2.0 { 0.0 } else { (self.m2 / self.count).sqrt() };
        if sd == 0.0 { 0.0 } else { ((value - self.mean) / sd).abs() }
    }
}

pub fn estimate_pressure_at_altitude(alt: f64) -> f64 {
    101325.0 * (-0.12 * alt).exp()
}

pub fn run_networked_kernel() -> Result<(), Box<dyn Error>> {
    let port = std::env::var("PORT").unwrap_or_else(|_| "9001".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let server = TcpListener::bind(&addr)?;
    
    println!("======================================================");
    println!("🛰️  [AURA KERNEL]: WEB HUB RUNNING ON {}", addr);
    println!("======================================================");

    for stream in server.incoming() {
        let stream = match stream {
            Ok(s) => s,
            Err(e) => {
                eprintln!("⚠️ Incoming connection error: {:?}", e);
                continue;
            }
        };

        // SAFELY accept the WebSocket handshake without letting bad connections crash the server!
        let mut websocket = match accept(stream) {
            Ok(ws) => ws,
            Err(e) => {
                eprintln!("⚠️ Web Check/Handshake bypassed: {:?}", e);
                continue; // Skip this connection and keep waiting for real users!
            }
        };

        println!("🌐 Real Web Dashboard connected! Waiting for trigger...");

        loop {
            match websocket.read_message() {
                Ok(msg) => {
                    if msg.is_text() {
                        let text = msg.to_text().unwrap();
                        if text == "START_SIMULATION" {
                            println!("🚀 Simulation triggered! Streaming telemetry...");

                            let file = match File::open("spacex_data.csv") {
                                Ok(f) => f,
                                Err(e) => {
                                    eprintln!("❌ Failed to open spacex_data.csv: {:?}", e);
                                    break;
                                }
                            };

                            let mut csv_reader = csv::Reader::from_reader(file);
                            let mut stats = StreamingStats::new();
                            let mut compromised = false;
                            let mut prev_alt = 0.0;
                            let mut prev_pres = 0.0;

                            for result in csv_reader.deserialize() {
                                let mut frame: TelemetryFrame = match result {
                                    Ok(f) => f,
                                    Err(_) => break,
                                };

                                if frame.time >= 15.0 && frame.time < 20.0 {
                                    frame.pressure += 2000.0 * (frame.time - 14.0);
                                } else if frame.time >= 20.0 {
                                    frame.pressure = 95000.0;
                                }

                                let expected = estimate_pressure_at_altitude(frame.altitude);
                                let deviation = frame.pressure - expected;
                                let z = stats.z_score(deviation);
                                
                                if !compromised {
                                    stats.update(deviation);
                                }

                                let mut status = "NORMAL";
                                if compromised {
                                    frame.pressure = expected;
                                    status = "HEALED";
                                } else {
                                    let physics_fail = frame.altitude > prev_alt && frame.pressure > prev_pres;
                                    if z > 3.0 || physics_fail {
                                        compromised = true;
                                        status = "CRITICAL";
                                    } else if z > 1.5 {
                                        status = "WARNING";
                                    }
                                }
                                prev_alt = frame.altitude;
                                prev_pres = frame.pressure;

                                let payload = json!({
                                    "time": frame.time,
                                    "altitude": frame.altitude,
                                    "velocity": frame.velocity,
                                    "pressure": frame.pressure,
                                    "z_score": z,
                                    "status": status
                                }).to_string();

                                if websocket.write_message(Message::Text(payload)).is_err() {
                                    println!("🔌 Browser disconnected during simulation.");
                                    break;
                                }

                                thread::sleep(Duration::from_millis(300));
                            }
                            println!("🏁 Simulation completed.");
                        }
                    }
                }
                Err(_) => {
                    println!("🔌 Connection closed by browser.");
                    break;
                }
            }
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    run_networked_kernel()
}
