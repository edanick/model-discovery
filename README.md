# Model Discovery

A **Rust** CLI tool that scrapes **free** AI model metadata (names, API identifiers, parameters, quantization, context length, tags, etc.) from HTML pages and APIs across 14 providers, and outputs normalized JSON for downstream harness consumption. Only models available at no cost are collected; paid models are excluded.

## Credits

- **Author:** Edan
- **Version:** 0.1.0

## Quick start

```bash
# Build from source
cargo build --release

# Scrape a single provider
model-discovery openrouter

# Scrape all providers, pretty-print, write to file
model-discovery all -o models.json --pretty

# Emit one JSON object per line
model-discovery groq -f jsonl

# Custom timeout and User-Agent
model-discovery cerebras --timeout 15 --user-agent "my-agent/1.0"
```

## Supported sources

| Source | Key | Free model scope |
| ------ | --- | ---------------- |
| Cloudflare Workers AI | `cloudflare` | `@cf`-prefixed models (free tier) |
| Cerebras | `cerebras` | Free trial tier (pay-as-you-go) |
| Cohere | `cohere` | Free-tier models only |
| GitHub Marketplace | `github` | Models available via free rate limits |
| Groq | `groq` | Free models only |
| Kilo AI Gateway | `kilo` | Models with `:free` suffix |
| LLM7 | `llm7` | Turbo-tier (free) models only |
| Mistral AI | `mistral` | Open-weight/free models only |
| Modal | `modal` | Open-source models deployable on Modal |
| NVIDIA Build | `nvidia` | Coding-tagged models with free tier |
| Ollama | `ollama` | Free cloud inference models only |
| OpenRouter | `openrouter` | Free models only (price = $0) |
| Pollinations AI | `pollinations` | All models (free virtual pollen currency) |
| Requesty | `requesty` | Free models only (price = $0) |

Run `model-discovery all` to scrape every source at once.

## Output schema

Each discovered model is normalized to a single JSON object:

```json
{
  "source": "cloudflare",
  "api_name": "@cf/moonshotai/kimi-k2.7-code",
  "slug": "kimi-k2.7-code",
  "name": "Kimi K2.7",
  "provider": "moonshotai",
  "parameters": "2.7B",
  "quantization": "q4_k_m",
  "context_length": 8192,
  "tags": ["code", "chat"],
  "free": true,
  "url": "https://developers.cloudflare.com/workers-ai/models/kimi-k2.7-code"
}
```

| Field | Type | Required | Description |
| ----- | ---- | -------- | ----------- |
| `source` | string | yes | Origin provider key (see table above) |
| `api_name` | string | yes | Fully-qualified API identifier used in requests |
| `slug` | string | yes | URL-safe short identifier |
| `name` | string | yes | Human-readable display name |
| `provider` | string | yes | Model author/vendor |
| `parameters` | string | no | Parameter count string, e.g. `"7B"`, `"2.7B"` |
| `quantization` | string | no | Quantization level, e.g. `"q4_k_m"` |
| `context_length` | integer | no | Maximum context window in tokens |
| `tags` | array[string] | no | Classification tags, e.g. `["code", "vision"]` |
| `free` | boolean | yes | `true` if the model is available at no cost |
| `deprecated` | boolean | no | `true` if marked deprecated/legacy |
| `url` | string | yes | Permalink to the model's detail page |

## CLI

```
Usage: model-discovery [OPTIONS] <SOURCE>

Arguments:
  <SOURCE>  Source to scrape
            [cerebras, cloudflare, cohere, github, groq, kilo, llm7,
             mistral, modal, nvidia, ollama, openrouter, pollinations,
             requesty, all]

Options:
  -o, --output <FILE>    Write output JSON to file (default: stdout)
  -f, --format <FMT>     Output format [json, jsonl] (default: json)
  --pretty               Pretty-print JSON output
  --timeout <SECONDS>    HTTP request timeout in seconds (default: 30)
  --user-agent <STRING>  Custom User-Agent header
  -h, --help             Print help
  -V, --version          Print version
```

### Exit codes

| Exit code | Meaning |
| --------- | ------- |
| 0 | Success |
| 1 | Parse error (malformed HTML, unexpected structure) |
| 2 | Network error (timeout, DNS failure, HTTP non-200) |
| 3 | I/O error (cannot write output file) |
