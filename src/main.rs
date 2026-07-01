use clap::{Parser, Subcommand};
use std::error::Error;
use thirtyfour::prelude::*;
mod internal_tools;
use internal_tools::dns_records::lookup::{dns_lookup, format_dns_result};
use internal_tools::nmap::netscanner::network_scanner;
use internal_tools::website_dive::dive::dive_tool;
use internal_tools::whois::lookup::whois_lookup;

use internal_tools::google_search::search::search;

#[derive(Parser)]
#[command(name = "hermes")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Search {
        query: String,
        location: String,
        #[arg(value_parser = clap::value_parser!(u32).range(1..=10))]
        max_pages: u32,
    },
    Whois {
        domain: String,
    },
    Dns {
        domain: String,
    },
    Nmap {
        target: String,
    },
    WebsiteDive {
        url: String,
    },
}

pub async fn create_driver() -> Result<WebDriver, Box<dyn Error + Send + Sync>> {
    let mut caps = DesiredCapabilities::firefox();
    caps.add_arg("-profile")?;
    caps.add_arg("/Users/luka/Library/Application Support/Firefox/Profiles/tuduaqko.Agentic")?;
    caps.add_arg("-no-remote")?;
    caps.add_arg("-width=1920")?;
    caps.add_arg("-height=1080")?;
    let driver = WebDriver::new("http://localhost:4444", caps).await?;
    Ok(driver)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let cli = Cli::parse();

    if let Some(command) = cli.command {
        match command {
            Commands::Whois { domain } => {
                let result = whois_lookup(&domain).await?;
                println!("{}", result);
            }
            Commands::Dns { domain } => {
                let result = dns_lookup(&domain).await?;
                println!("{}", format_dns_result(&domain, &result));
            }
            Commands::Nmap { target } => {
                let _ = network_scanner(target).await;
            }
            Commands::Search {
                query,
                location,
                max_pages,
            } => {
                let _ = search(query, location, max_pages).await?;
            }
            Commands::WebsiteDive { url } => {
                // url scraper tool
                let driver = create_driver().await?;
                let url = url.trim().to_string();
                let url = if !url.starts_with("http://") && !url.starts_with("https://") {
                    format!("https://{}", url)
                } else {
                    url
                };

                let _ = dive_tool(&driver, &url).await?;

                let _ = driver.quit().await;
            }
        }
    } else {
        println!(
            "Hermes CLI Agent Platform. Please provide a subcommand (whois, dns, nmap, search, website-dive)."
        );
    }

    Ok(())
}
