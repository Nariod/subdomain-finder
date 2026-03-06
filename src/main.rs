use anyhow::{Context, Result};
use clap::Parser;
use reqwest::Client;
use std::collections::HashSet;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Domain name to find subdomains for
    #[arg(required = true)]
    domain: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let subdomains = find_subdomains(&args.domain)
        .await
        .context("Failed to fetch subdomains")?;

    for subdomain in subdomains {
        println!("{}", subdomain);
    }

    Ok(())
}

async fn find_subdomains(domain: &str) -> Result<Vec<String>> {
    let url = format!("https://crt.sh/?q={}&output=json", domain);

    let client = Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .context("Failed to send request to crt.sh")?;

    if !response.status().is_success() {
        anyhow::bail!("Request failed with status: {}", response.status());
    }

    let body = response
        .text()
        .await
        .context("Failed to read response body")?;

    let certs: Vec<serde_json::Value> =
        serde_json::from_str(&body).context("Failed to parse response as JSON")?;

    let mut subdomains = HashSet::new();

    for cert in certs {
        if let Some(name_value) = cert.get("name_value") {
            if let Some(name) = name_value.as_str() {
                if name.ends_with(domain) {
                    for subdomain in name.lines() {
                        subdomains.insert(subdomain.to_string());
                    }
                }
            }
        }
    }

    let mut result: Vec<String> = subdomains.into_iter().collect();
    result.sort();

    Ok(result)
}
