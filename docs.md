Hermes is an agentic OSINT framework engineered with strict memory safety to ensure secure, reliable data collection and network analysis.

YOU MUST HAVE THESE PREDOWNLOADED:

- NMAP



COMMANDS GUIDE ->

# Performs a WHOIS lookup to pull registration, expiration, and registrar data
cargo run -- whois google.com

# Queries Cloudflare DNS for A, MX, NS, TXT, and CNAME records
cargo run -- dns example.com

# Runs a fast port scan (-F) and service version detection (-sV)
cargo run -- nmap 127.0.0.1

# Uses Serper.dev to query google.
cargo run -- search "oxford computer science research" uk 5
