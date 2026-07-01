use std::error::Error;
use tokio::process::Command;

pub async fn network_scanner(domain: String) -> Result<(), Box<dyn Error + Send + Sync>> {
    println!("\nNmap scan started for {}...", domain);

    let output = Command::new("nmap")
        .arg("-F")
        .arg("-sV")
        .arg(&domain)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .await;

    match output {
        Ok(out) => {
            if !out.status.success() {
                let stderr = String::from_utf8_lossy(&out.stderr);
                println!("\nNmap scan failed for {}: {}", domain, stderr);
                return Ok(());
            }

            let raw_output = String::from_utf8_lossy(&out.stdout);
            println!("\nSCAN COMPLETE FOR: {}\n", domain);

            let mut found_ports = false;
            for line in raw_output.lines() {
                if line.contains("/tcp") && line.contains("open") {
                    found_ports = true;
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 3 {
                        let port = parts[0];
                        let service = parts[2];
                        let version = parts[3..].join(" ");

                        println!(
                            "• Port: {port}\n  Service: {service}\n  Version: {}\n",
                            if version.is_empty() {
                                "Unknown / Shielded"
                            } else {
                                &version
                            }
                        );
                    }
                }
            }

            if !found_ports {
                println!("No common open ports discovered.\n");
            }
        }
        Err(e) => {
            println!("\n[X] Error running scan for {}: {}", domain, e);
        }
    }

    Ok(())
}
