use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

fn get_whois_server(tld: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let mut stream = TcpStream::connect("whois.iana.org:43")?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    write!(stream, "{}\r\n", tld)?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    let server = response
        .lines()
        .find(|l| l.to_lowercase().starts_with("whois:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("whois.nic.{}", tld));
    Ok(server)
}

pub async fn whois_lookup(
    domain: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let domain = domain.to_string();
    let result = tokio::task::spawn_blocking(
        move || -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
            let tld = domain.rsplit('.').next().ok_or("Invalid domain")?;
            let server = get_whois_server(tld)?;
            let mut stream = TcpStream::connect(format!("{}:43", server))?;
            stream.set_read_timeout(Some(Duration::from_secs(10)))?;
            stream.set_write_timeout(Some(Duration::from_secs(5)))?;
            write!(stream, "{}\r\n", domain)?;
            let mut response = String::new();
            stream.read_to_string(&mut response)?;
            Ok(response)
        },
    )
    .await??;

    let cleaned = result
        .replace("\r\n", "\n")
        .lines()
        .take_while(|line| {
            !line.starts_with("NOTICE:")
                && !line.starts_with("TERMS OF USE:")
                && !line.starts_with("This WHOIS information")
                && !line.starts_with("You may not access")
                && !line.starts_with("--")
        })
        .collect::<Vec<&str>>()
        .join("\n");

    Ok(cleaned)
}
