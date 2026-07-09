use futures_util::stream::StreamExt;
use tokio_udev::{AsyncMonitorSocket, MonitorBuilder};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configure the monitor builder filtered for the "input" subsystem
    let builder = MonitorBuilder::new()?
        .match_subsystem("input")?;

    // Create the synchronous monitor socket
    let socket = builder.listen()?;

    // Create the asynchronous monitor socket wrapping the synchronous one
    let mut monitor = AsyncMonitorSocket::new(socket)?;

    println!("Monitoring mouse connections... Press Ctrl+C to exit.");

    // Asynchronously iterate over incoming device events
    while let Some(event_result) = monitor.next().await {
        match event_result {
            Ok(event) => {
                let event_type = event.event_type();
                
                // Capture both connection (Add) and disconnection (Remove)
                if event_type == tokio_udev::EventType::Add || event_type == tokio_udev::EventType::Remove {
                    let device = event.device();
                    
                    // Check if the device is a mouse
                    if is_mouse(&device) {
                        let action = if event_type == tokio_udev::EventType::Add {
                            "Connected"
                        } else {
                            "Disconnected"
                        };
                        
                        let devpath = device.devnode()
                            .map(|p| p.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "Unknown".to_string());

                        println!("Mouse {}! Device: {}", action, devpath);
                    }
                }
            }
            Err(err) => {
                eprintln!("Error reading udev event: {:?}", err);
            }
        }
    }

    Ok(())
}

// Helper function to verify if the input device is a mouse
fn is_mouse(device: &tokio_udev::Device) -> bool {
    if let Some(properties) = device.property_value("ID_INPUT_MOUSE") {
        return properties == "1";
    }
    false
}
