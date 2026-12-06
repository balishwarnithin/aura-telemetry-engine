use std::error::Error;
use std::fs::File;
use std::net::UdpSocket;
use std::thread::sleep;
use std::time::Duration;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TelemetryFrame {
    pub time: f64,
    pub velocity: f64,
    pub altitude: f64,
    pub acceleration: f64,
    pub pressure: f64,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("========================================================");
    println!("🚀 [FLIGHT TRANSMITTER]: INITIALIZING ONBOARD AVIONICS 🚀");
    println!("========================================================");

    let socket = UdpSocket::bind("127.0.0.1:0")?;
    let target_kernel_addr = "127.0.0.1:8080";

    println!("Target Ingestion Kernel: {}", target_kernel_addr);
    
    let file = File::open("spacex_data.csv")?;
    let mut csv_reader = csv::Reader::from_reader(file);

    println!("\nBeginning broadcast in 2 seconds...");
    sleep(Duration::from_secs(2));

    for result in csv_reader.deserialize() {
        let mut frame: TelemetryFrame = result?;

        // 🚨 PROGRESSIVE FAULT INJECTION
        if frame.time >= 15.0 && frame.time < 20.0 {
            // At T+15s, the sensor starts accumulating "thermal drift"
            frame.pressure += 2000.0 * (frame.time - 14.0); 
        } else if frame.time >= 20.0 {
            // At T+20s, the sensor suffers a hard failure
            frame.pressure = 95000.0;
        }

        let packet: Vec<u8> = bincode::serialize(&frame)?;
        socket.send_to(&packet, target_kernel_addr)?;

        println!(
            "📡 [TX Broadcast] T+{:>4.1}s | Alt: {:>5.2} km | Pres: {:>6.0} Pa",
            frame.time, frame.altitude, frame.pressure
        );

        sleep(Duration::from_millis(400));
    }

    println!("\n[FLIGHT TRANSMITTER]: Flight profile completed. Telemetry stream terminated.");
    Ok(())
}
