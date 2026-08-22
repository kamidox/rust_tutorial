// httpie.rs from https://time.geekbang.org/column/article/412883?screen=full
// example: httpie post https://httpbin.org/post hello=HI name=JOEY

use anyhow::{Result, anyhow};
use clap::{Args, Parser, Subcommand};
use colored::*;
use mime::Mime;
use reqwest::{Client, Response, Url, header};
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, Parser)]
#[command(name = "httpie", version = "1.0", author = "Joey Huang")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Send a GET request
    Get(GetArgs),
    /// Send a POST request
    Post(PostArgs),
}

#[derive(Debug, Args)]
struct GetArgs {
    /// The URL to request
    #[arg(value_parser = parse_url)]
    url: String,
}

#[derive(Debug, Args)]
struct PostArgs {
    /// The URL to request
    #[arg(value_parser = parse_url)]
    url: String,
    /// The request body, key-value pairs, e.g. "name=Joey age=20"
    #[arg(value_parser = parse_kv_pairs)]
    body: Vec<KvPair>,
}

#[derive(Debug, Clone)]
struct KvPair {
    k: String,
    v: String,
}

impl FromStr for KvPair {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split('=');
        let err = || anyhow!("Invalid key-value pair");

        let key = parts.next().ok_or_else(err)?.to_string();
        let value = parts.next().ok_or_else(err)?.to_string();

        Ok(Self { k: key, v: value })
    }
}

fn parse_url(url: &str) -> Result<String, String> {
    let _url = url.parse::<Url>().map_err(|err| err.to_string())?;

    Ok(url.into())
}

fn parse_kv_pairs(body: &str) -> Result<KvPair> {
    Ok(body.parse()?)
}

fn print_status(resp: &Response) {
    let status = format!("{:?} {}", resp.version(), resp.status().as_u16()).blue();
    println!("{}", status);
}

fn print_header(resp: &Response) {
    let headers = resp.headers();
    for (key, value) in headers {
        println!(
            "{}: {}",
            key.to_string().green(),
            value.to_str().unwrap_or("<non-UTF-8>")
        );
    }
    print!("\n");
}

fn print_body(m: Option<Mime>, body: &String) {
    if let Some(v) = m && v == mime::APPLICATION_JSON {
        println!("{}", jsonxf::pretty_print(body).unwrap().cyan());
    } else {
        println!("{}", body);
    }
}

fn get_content_type(resp: &Response) -> Option<Mime> {
    resp.headers().get(header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().parse().unwrap())
}

async fn print_response(resp: Response) -> Result<()> {
    print_status(&resp);
    print_header(&resp);
    let ct = get_content_type(&resp);
    let body = resp.text().await?;
    print_body(ct, &body);
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = Client::new();
    let result = match cli.cmd {
        Commands::Get(GetArgs { url }) => {
            let resp = client.get(url).send().await?;
            print_response(resp).await?;
            Ok(())
        }
        Commands::Post(PostArgs { url, body }) => {
            let mut data = HashMap::new();
            for pair in body.iter() {
                data.insert(&pair.k, &pair.v);
            }
            let resp = client.post(url).json(&data).send().await?;
            print_response(resp).await?;
            Ok(())
        }
    };
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_url_works() {
        assert!(parse_url("https://httpbin.org/get").is_ok());
        assert!(parse_url("http://localhost:8080").is_ok());
        assert!(parse_url("http://abc.xyz").is_ok());
        assert!(parse_url("localhost").is_err());
        assert!(parse_url("abc").is_err());
    }

    #[test]
    fn parse_kv_pairs_works() {
        assert!(parse_kv_pairs("name").is_err());
        assert!(parse_kv_pairs("name=Joey").is_ok());
        assert!(parse_kv_pairs("name=").is_ok());
        let p = parse_kv_pairs("name=Joey").unwrap();
        assert_eq!(p.k, "name".to_string());
        assert_eq!(p.v, "Joey".to_string());

        let p = parse_kv_pairs("name=").unwrap();
        assert_eq!(p.k, "name".to_string());
        assert_eq!(p.v, "".to_string());

        let p = parse_kv_pairs("name=Joey age=20").unwrap();
        assert_eq!(p.k, "name".to_string());
        assert_eq!(p.v, "Joey age".to_string());
    }
}
