//! In-memory Stellar ledger that speaks enough JSON-RPC to run the web app end to end.
//!
//! Contract calls run in `soroban-env-host`, the host that validators run, in enforcing
//! mode: each transaction's own footprint, instruction and write limits and authorization
//! apply. Classic operations are limited to the ones the web app uses. Every transaction closes one
//! ledger. This is a test double: it has no consensus, fee market or persistence.

mod costs;
mod ledger;
mod rpc;

use anyhow::{Context, Result};
use ledger::Ledger;
use serde_json::json;
use std::{env, fs};
use tiny_http::{Header, Method, Response, Server};

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let wasm = args
        .next()
        .context("usage: exitfloor-localnet <exitfloor.wasm> [port]")?;
    let port: u16 = args.next().map_or(Ok(8000), |p| p.parse())?;
    let mut ledger = Ledger::new()?;
    let hash = ledger.preload_wasm(&fs::read(&wasm).with_context(|| wasm.clone())?)?;
    let server = Server::http(("127.0.0.1", port)).map_err(|e| anyhow::anyhow!("{e}"))?;
    println!(
        "{}",
        json!({"rpc": format!("http://127.0.0.1:{port}"), "wasmHash": hash})
    );

    for mut request in server.incoming_requests() {
        let body = match (request.method(), request.url().to_string()) {
            (Method::Options, _) => String::new(),
            (Method::Get, url) => match url.split_once("addr=") {
                Some((_, address)) => rpc::friendbot(&mut ledger, address),
                None => json!({"wasmHash": hash}),
            }
            .to_string(),
            _ => {
                let mut text = String::new();
                request.as_reader().read_to_string(&mut text)?;
                rpc::handle(&mut ledger, &text).to_string()
            }
        };
        let mut response = Response::from_string(body);
        for (name, value) in [
            ("Content-Type", "application/json"),
            ("Access-Control-Allow-Origin", "*"),
            ("Access-Control-Allow-Headers", "*"),
        ] {
            response.add_header(Header::from_bytes(name, value).expect("static header"));
        }
        let _ = request.respond(response);
    }
    Ok(())
}
