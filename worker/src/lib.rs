//! A thin shell around `bloodbath_api` (`crates/api`), plain Rust over the same
//! core the CLI uses, which says what the API and the MCP server answer. The
//! website's files are served before this runs (`assets` in `wrangler.jsonc`),
//! so it sees only what is no file: the API, and addresses that do not exist.
//! Requests, queries and bodies are never logged.

use bloodbath_api::bloodbath_core::{api::API, registry::Index};
use futures_util::StreamExt;
use std::cell::RefCell;
use std::rc::Rc;
use worker::{Context, Env, Headers, Method, Request, Response, Result, event};

thread_local! {
    /// The registry, once this isolate has read it. A new one comes with a new
    /// deployment, which starts new isolates.
    static INDEX: RefCell<Option<Rc<Index>>> = const { RefCell::new(None) };
}

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _: Context) -> Result<Response> {
    let url = req.url()?.to_string();
    if bloodbath_api::path(&url).is_none() {
        // The 404 page, or the redirect to an address that exists.
        return env.assets("ASSETS")?.fetch_request(req).await;
    }
    let method = req.method();
    if method != Method::Options {
        // Cloudflare sets CF-Connecting-IP at the edge; clients cannot.
        if let Ok(limiter) = env.rate_limiter("RATE_LIMITER") {
            let key = bloodbath_api::limit_key(req.headers().get("cf-connecting-ip")?.as_deref());
            if !limiter.limit(key).await?.success {
                return respond(bloodbath_api::too_many_requests());
            }
        }
    }

    let body = if method == Method::Post {
        read_capped(&mut req).await?
    } else {
        Some(Vec::new())
    };
    let protocol = req.headers().get("mcp-protocol-version")?;
    let index = match method {
        Method::Options => None,
        _ => index(&env).await,
    };
    let res = bloodbath_api::handle(
        &bloodbath_api::Request {
            method: method.as_ref(),
            url: &url,
            body: body.as_deref(),
            protocol_version: protocol.as_deref(),
        },
        index.as_deref(),
    );
    respond(res)
}

/// The request body, or `None` when it is larger than the cap (declared or
/// not), so a large body is never held in memory.
async fn read_capped(req: &mut Request) -> Result<Option<Vec<u8>>> {
    let max = bloodbath_api::MAX_BODY;
    let declared = req
        .headers()
        .get("content-length")?
        .and_then(|v| v.parse::<usize>().ok());
    if declared.is_some_and(|n| n > max) {
        return Ok(None);
    }
    let mut body = Vec::new();
    let mut stream = req.stream()?;
    while let Some(chunk) = stream.next().await {
        body.extend_from_slice(&chunk?);
        if body.len() > max {
            return Ok(None);
        }
    }
    Ok(Some(body))
}

fn respond(res: bloodbath_api::Response) -> Result<Response> {
    let headers = Headers::new();
    for (name, value) in &res.headers {
        headers.set(name, value)?;
    }
    let out = if res.body.is_empty() {
        Response::empty()?
    } else {
        Response::from_bytes(res.body)?
    };
    Ok(out.with_status(res.status).with_headers(headers))
}

/// The registry this deployment came with. `None` when it cannot be read; the
/// next request tries again.
async fn index(env: &Env) -> Option<Rc<Index>> {
    if let Some(index) = INDEX.with_borrow(Clone::clone) {
        return Some(index);
    }
    match read_index(env).await {
        Ok(index) => {
            let index = Rc::new(index);
            INDEX.set(Some(index.clone()));
            Some(index)
        }
        // The error only, never a request.
        Err(e) => {
            worker::console_error!("the registry cannot be read: {e}");
            None
        }
    }
}

/// From the website's own files, not over the network: a Worker that fetches
/// an address of its own zone does not reach itself.
async fn read_index(env: &Env) -> Result<Index> {
    let file = format!("{API}/v1/index.json");
    let mut res = env.assets("ASSETS")?.fetch(file, None).await?;
    if res.status_code() != 200 {
        return Err(format!("index.json: HTTP {}", res.status_code()).into());
    }
    Index::parse(&res.bytes().await?).map_err(|e| worker::Error::RustError(e.to_string()))
}
