use hickory_resolver::TokioAsyncResolver;
use hickory_resolver::config::{ResolverConfig, ResolverOpts};

pub struct DnsResult {
    pub a_records: Vec<String>,
    pub mx_records: Vec<String>,
    pub ns_records: Vec<String>,
    pub txt_records: Vec<String>,
    pub cname_records: Vec<String>,
}

pub async fn dns_lookup(
    domain: &str,
) -> Result<DnsResult, Box<dyn std::error::Error + Send + Sync>> {
    let resolver = TokioAsyncResolver::tokio(ResolverConfig::cloudflare(), ResolverOpts::default());

    let a_records = resolver
        .lookup_ip(domain)
        .await
        .map(|r| r.iter().map(|ip| ip.to_string()).collect())
        .unwrap_or_default();

    let mx_records = resolver
        .mx_lookup(domain)
        .await
        .map(|r| {
            r.iter()
                .map(|x| format!("{} {}", x.preference(), x.exchange()))
                .collect()
        })
        .unwrap_or_default();

    let ns_records = resolver
        .ns_lookup(domain)
        .await
        .map(|r| r.iter().map(|x| x.to_string()).collect())
        .unwrap_or_default();

    let txt_records = resolver
        .txt_lookup(domain)
        .await
        .map(|r| r.iter().map(|x| x.to_string()).collect())
        .unwrap_or_default();

    let cname_records = resolver
        .lookup(domain, hickory_resolver::proto::rr::RecordType::CNAME)
        .await
        .map(|r| r.iter().map(|x| x.to_string()).collect())
        .unwrap_or_default();

    Ok(DnsResult {
        a_records,
        mx_records,
        ns_records,
        txt_records,
        cname_records,
    })
}

pub fn format_dns_result(domain: &str, result: &DnsResult) -> String {
    let mut output = format!("DNS Records for {}\n", domain);
    output.push_str(&"=".repeat(40));
    output.push('\n');

    if !result.a_records.is_empty() {
        output.push_str("\nA Records (IP Addresses):\n");
        for r in &result.a_records {
            output.push_str(&format!("  {}\n", r));
        }
    }
    if !result.mx_records.is_empty() {
        output.push_str("\nMX Records (Mail Servers):\n");
        for r in &result.mx_records {
            output.push_str(&format!("  {}\n", r));
        }
    }
    if !result.ns_records.is_empty() {
        output.push_str("\nNS Records (Nameservers):\n");
        for r in &result.ns_records {
            output.push_str(&format!("  {}\n", r));
        }
    }
    if !result.txt_records.is_empty() {
        output.push_str("\nTXT Records:\n");
        for r in &result.txt_records {
            output.push_str(&format!("  {}\n", r));
        }
    }
    if !result.cname_records.is_empty() {
        output.push_str("\nCNAME Records (Aliases):\n");
        for r in &result.cname_records {
            output.push_str(&format!("  {}\n", r));
        }
    }

    output
}
