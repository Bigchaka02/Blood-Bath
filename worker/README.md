# The website and its API on Cloudflare

One Cloudflare Worker serves `https://hadeychaker.com/bloodbath`: the website's files, and under `/bloodbath/api` the search API and a read-only remote MCP server, written in Rust and compiled to WebAssembly. It installs nothing. Installing goes through `bloodbath install <id>` or the local MCP server, `bloodbath mcp`.

It is not deployed yet.

The address is one line, `SITE` in `crates/core/src/api.rs`. A test (`crates/core/tests/address.rs`) lists what else must change with it: the routes, the zone and the base path in `wrangler.jsonc`, and a few texts that cannot read it.

## Who answers what

| Request | Answered by |
|---|---|
| A file the website has, such as `/bloodbath/`, `/bloodbath/apps/bjq/` or `/bloodbath/api/v1/apps.json` | Cloudflare, from the uploaded files ([static assets](https://developers.cloudflare.com/workers/static-assets/)), without running the Worker |
| Anything else under `/bloodbath/api` | The Worker |
| Anything else under `/bloodbath` | The Worker hands it back to the files, which answer with the 404 page |
| The rest of the domain | The website that is there. The two routes cover `/bloodbath` and `/bloodbath/…` only |

A route matches the whole address, so `/bloodbath?x=1`, without a slash before the `?`, goes to the domain's other website.

## How it is built

| Part | What it does |
|---|---|
| `crates/core` | Registry, search and the public records. The same code the CLI, the app and the site generator use. Built without its `net` feature here. |
| `crates/api` | Every answer: the REST endpoints, and the MCP server. Plain Rust, tested with `cargo test`. |
| `worker/src/lib.rs` | The Workers shell: reads the index and keeps it in memory, rate-limits, reads the request, writes the response. |

Because search and records come from `crates/core`, the API ranks exactly like `bloodbath search`. There is no second implementation to keep in step.

The release build is optimized for size, except `serde_json` and `bloodbath-core`, which parse the index and search it: those use `opt-level = 3`. That makes the upload about a quarter larger.

## What it serves

Below `https://hadeychaker.com/bloodbath/api`:

| Request | Answer |
|---|---|
| `GET /v1/search?q=` | Apps ranked the way `bloodbath search` ranks them. Searching for a program you use (`jq`, `grep`) finds what replaces it. `os`, `os_only`, `category`, `gui`, `kind`, `license`, `need`, `without`, `include_unknown` and `limit` narrow the results. |
| `GET /v1/apps/<id>` | One app with its release files, as in the file `/v1/apps/<id>.json`. |
| `GET /v1/alternatives/<program>` | A program, by id, name or alias, with its Blood alternatives. |
| `GET /v1/features?category=` | The features apps can be searched and compared by. |
| `GET /v1/resolve?q=` | Which features the words name, as search reads them. |
| `GET /v1/compare?apps=&features=` | Some apps side by side, feature by feature. |
| `POST /mcp` | MCP over streamable HTTP, stateless, JSON responses. Tools: `search_apps`, `get_app`, `find_alternatives`, `list_categories`, `list_features`, `resolve_features`, `compare_apps`. |
| `GET /` | Links to the docs and the OpenAPI file. `GET /openapi.json` redirects to it. |

The contract is `site/openapi.json`, published as `/v1/openapi.json`. Errors are JSON: `{"error": "..."}`. Every response allows any origin; for the data files, the `_headers` file that `bloodbath-site` writes says so.

The Worker reads the registry index from the same uploaded files (`/bloodbath/api/v1/index.json`) through the `ASSETS` binding, on the first request that needs it, and keeps it in memory. A new index is a new deployment, so there is nothing to refresh. If the file cannot be read, requests that need it get a `503`, and the next one tries again.

## Cache

Successful `GET` answers of the API are `public, max-age=300`, so a client may reuse them for five minutes. Everything else is `no-store`.

[Workers Cache](https://developers.cloudflare.com/workers/cache/) is off (`cache` in `wrangler.jsonc`). Upstream measured on its own Worker that the rate limit does not hold with it on. To turn it on, first test the limit on the deployed Worker with searches that are all different.

## Privacy and limits

- No query, path or request body is logged. `observability` is off in `wrangler.jsonc`, so there are no Workers Logs or traces. Errors are logged without the request.
- 60 requests a minute to the API per IPv4 address or IPv6 /64 (`CF-Connecting-IP`), through the Workers Rate Limiting binding. Over the limit: `429` with `Retry-After: 60`. Cloudflare counts per location and approximately, so a short burst can pass 60.
- MCP takes one message per request, up to 64 KB. JSON-RPC batches get a `400`: MCP 2025-06-18 dropped them, and they would let one request run many tool calls.
- Queries, program names and categories are capped at 200 characters.
- Cloudflare's own analytics of the domain still see its requests, and anyone with access to the Cloudflare account can watch live requests with `wrangler tail`.

## Run and test

```sh
cargo test -p bloodbath-api                    # from the repository root
rustup target add wasm32-unknown-unknown
cargo install worker-build@0.9.0
cargo xtask site-web
cargo run -p bloodbath-core --features site --bin bloodbath-site -- registry/index.json _site target/site-web
cd worker
npx wrangler dev                              # builds, then serves on localhost:8787
curl 'http://localhost:8787/bloodbath/api/v1/search?q=jq'
```

## Deploy

`.github/workflows/site.yml` builds the website and the Worker and deploys both, from `main`: after each new index, every hour, and when their code changed. It is asleep until the repository variables `BLOODBATH_LIVE` and `BLOODBATH_SITE` are `true`; before that it runs by hand only. The job that deploys is the only one that sees the token, and it builds nothing. Without the token it says so and deploys nothing. `.github/workflows/worker.yml` only tests.

It needs, in the repository's settings:

- the secret `CLOUDFLARE_API_TOKEN`, a token with these permissions and no others:
  - Account, Workers Scripts, Edit, on the account that has the domain
  - Zone, Workers Routes, Edit, on `hadeychaker.com`
  - Zone, Zone, Read, on `hadeychaker.com` (Wrangler looks the zone up by its name)
- the variable or secret `CLOUDFLARE_ACCOUNT_ID`

The domain's DNS record must be proxied by Cloudflare, or no route applies. With a token for one zone, Wrangler does not take a route that another Worker has: it stops with an error.

By hand, with the website built as above: `CLOUDFLARE_ACCOUNT_ID=... npx wrangler deploy` (builds the Worker first). `workers.dev` and preview URLs are off.
