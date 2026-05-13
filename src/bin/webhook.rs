use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("0.0.0.0:2345").expect("Failed to bind to port 2345");
    println!("📡 Webhook server listening on http://0.0.0.0:2345");
    println!("Waiting for LINE to send data...");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        let mut buffer = [0; 8192];
        
        if let Ok(size) = stream.read(&mut buffer) {
            let request = String::from_utf8_lossy(&buffer[..size]);
            
            // We just want to print the JSON body part
            if let Some(body_start) = request.find("\r\n\r\n") {
                let body = &request[body_start + 4..];
                println!("\n\n=== 📥 NEW WEBHOOK EVENT ===");
                println!("{}", body);
                
                // Try to help them spot the Group ID
                if body.contains("\"groupId\":\"") {
                    println!("👆 LOOK FOR 'groupId' ABOVE! It starts with a 'C'.");
                }
            }
        }
        
        // Always respond with 200 OK so LINE knows we received it
        let response = "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(response.as_bytes());
    }
}
