# 🧠 Legacy AI Foundry - DIOXUS Platform

**Local LLM Inference Platform for Client Deployments**
**Last Updated:** January 22, 2026
**Status:** 🚧 Development Prototype (Not Production Ready)

---

## 📋 Quick Overview

**DIOXUS** is Legacy AI's local inference platform running Google's Gemma 3 (12B) on Apple Silicon M4 with Metal acceleration. It provides a Rust-based HTTP API server with desktop UI for local inference.

### Current State
- ✅ **Core Infrastructure**: Rust/Axum server with llama.cpp integration
- ✅ **Real Inference**: Metal GPU acceleration confirmed working
- ✅ **Database Schema**: SQLite with users, API keys, usage records tables
- ⏳ **Business Features**: Authentication, billing, and OpenAI compatibility **NOT IMPLEMENTED**
- 📊 **Assessment**: Development prototype requiring ~15-20 hours for client readiness

---

## 🚀 Quick Start

### Prerequisites
- macOS 15+ (Apple Silicon M4 recommended)
- Rust toolchain (`rustup update`)
- Hugging Face CLI (for model download)

### Installation

```bash
# 1. Clone repository
cd /Volumes/Storage/DIOXUS

# 2. Download Gemma 3 model (6.8GB)
pip install -U "huggingface_hub[cli]"
hf auth login
hf download bartowski/google_gemma-3-12b-it-GGUF \
  --include "google_gemma-3-12b-it-Q4_K_M.gguf" \
  --local-dir ./

# 3. Build server
cargo build --release -p server

# 4. Run preflight (memory optimization)
chmod +x preflight.sh
./preflight.sh
```

### Launching the Server

```bash
# Using launch script (recommended)
chmod +x launch.sh
./launch.sh

# Or manually
MODEL_PATH=./google_gemma-3-12b-it-Q4_K_M.gguf PORT=8080 ./target/release/server
```

### Testing

```bash
# Health check
curl http://localhost:8080/health

# Inference test (non-streaming)
curl -X POST http://localhost:8080/inference/generate \
  -H "Content-Type: application/json" \
  -d '{"prompt": "Hello Gemma 3!"}'

# Streaming inference (SSE)
curl -X POST http://localhost:8080/inference/stream \
  -H "Content-Type: application/json" \
  -d '{"prompt": "Tell me a short story."}'
```

---

## 📊 Platform Architecture

```
┌─────────────────────────────────────────────┐
│          Client Applications               │
│  (Desktop UI, CLI, Custom Apps)            │
└─────────────────┬───────────────────────────┘
                  │ Custom HTTP API
┌─────────────────▼───────────────────────────┐
│       Axum Web Server (Rust)               │
│  - /health                                  │
│  - /inference/generate                      │
│  - /inference/stream                        │
└─────────────────┬───────────────────────────┘
                  │
┌─────────────────▼───────────────────────────┐
│    Database Schema (SQLite)                 │
│  - users                                    │
│  - api_keys                                 │
│  - usage_records                            │
│  Status: Schema created, NOT USED           │
└─────────────────┬───────────────────────────┘
                  │
┌─────────────────▼───────────────────────────┐
│      Inference Engine (llama.cpp)          │
│  - Gemma 3 12B (Q4_K_M quantization)       │
│  - Metal GPU Acceleration                  │
│  - 32,768 token context window             │
│  - Spawned via CLI wrapper pattern         │
└─────────────────────────────────────────────┘
```

---

## 🎯 System Specifications

| Component | Specification |
|-----------|---------------|
| **Model** | Google Gemma 3 (12B) |
| **Quantization** | Q4_K_M (6.8GB file size) |
| **Context Window** | 32,768 tokens |
| **Hardware** | Apple Silicon M4 |
| **Acceleration** | Metal GPU (MPS) |
| **Server Port** | 8080 (configurable via PORT env var) |
| **Database** | SQLite (`legacy_ai.db`) |
| **API Style** | Custom HTTP endpoints |

---

## 📁 Project Structure

```
DIOXUS/
├── server/              # Axum web server
│   ├── src/
│   │   ├── main.rs      # Entry point
│   │   ├── lib.rs       # HTTP routing + DB schema
│   │   └── inference.rs # llama.cpp CLI wrapper
│   └── Cargo.toml
├── ui/                  # Dioxus desktop UI
│   ├── src/
│   │   ├── main.rs      # Desktop app entry
│   │   ├── app.rs       # Main component
│   │   └── components/
│   │       └── chat.rs  # Chat interface with SSE
│   └── Cargo.toml
├── cli-app/             # Command-line interface
│   ├── src/main.rs      # CLI with clap
│   └── Cargo.toml
├── shared/              # Shared utilities
│   ├── src/
│   │   ├── lib.rs       # AppState
│   │   ├── models.rs    # DataItem
│   │   └── state.rs     # KeyValueStore
│   └── Cargo.toml
├── brain_src/           # llama.cpp build
│   └── build/bin/llama-cli
├── google_gemma-3-12b-it-Q4_K_M.gguf  # Model file (6.8GB)
├── legacy_ai.db         # SQLite database (auto-created)
├── preflight.sh         # Memory optimization
├── launch.sh            # Server launch script
└── CODE_REVIEW_VERIFICATION.md  # Detailed code review
```

---

## 🚧 Implementation Status

### ✅ Working Components

#### Core Infrastructure
- ✅ Rust/Axum web server on port 8080
- ✅ llama.cpp CLI wrapper (llama-cli process spawning)
- ✅ Metal GPU acceleration (`-n-gpu-layers -1`)
- ✅ SQLite database with schema initialization
- ✅ SSE streaming token delivery
- ✅ Desktop UI (Dioxus 0.7) with chat interface
- ✅ CLI application (clap-based)

#### API Endpoints (Implemented)
- ✅ `GET /health` - Health check
- ✅ `POST /inference/generate` - Non-streaming inference
- ✅ `POST /inference/stream` - Streaming inference (SSE)

### ❌ NOT IMPLEMENTED (Critical Gaps)

#### Authentication & Security
- ❌ API key generation/validation
- ❌ Request authentication middleware
- ❌ User registration endpoints
- ❌ SHA-256 key hashing (schema exists, unused)
- ❌ Rate limiting (60 req/min claimed, not implemented)

#### Billing & Usage
- ❌ Token counting (prompt + completion)
- ❌ Usage record insertion
- ❌ `/v1/usage` endpoint (schema exists, unused)

#### OpenAI-Compatible API
- ❌ `/v1/chat/completions` endpoint
- ❌ `/v1/completions` endpoint
- ❌ `/v1/models` endpoint
- ❌ OpenAI request/response format

#### Monitoring & SDKs
- ❌ Prometheus `/metrics` endpoint
- ❌ Python SDK (`legacy-ai` PyPI package)
- ❌ Example applications (Streamlit, Tauri, CLI bots)

---

## 🔍 Known Issues

### Port Configuration Mismatch
- **Issue:** Desktop UI hardcoded to `localhost:3000`, server runs on `localhost:8080`
- **Location:** `ui/src/app.rs:35,37,111`, `ui/src/components/chat.rs:156`
- **Impact:** Desktop UI cannot connect to server without manual code changes
- **Fix Needed:** Make UI port configurable via environment variable

### Unused Database Schema
- **Issue:** Complete database schema created but no code uses it
- **Tables:** `users`, `api_keys`, `usage_records`
- **Impact:** No authentication, billing, or usage tracking
- **Fix Needed:** Implement endpoints that use these tables

### Duplicate Model Definitions
- **Issue:** `User`, `ApiKey`, `UsageRecord` defined in both `shared/` and `server/src/lib.rs`
- **Impact:** Code duplication, maintenance burden
- **Fix Needed:** Use `shared` types from `shared` crate

### Inference Response Type Unused
- **Issue:** `InferenceResponse` struct defined but never constructed
- **Location:** `server/src/inference.rs:189`
- **Impact:** Dead code, marked `#[allow(dead_code)]`
- **Fix Needed:** Implement proper token counting and response structuring

---

## 📚 Documentation

### Core Documents
- **[CODE_REVIEW_VERIFICATION.md](./CODE_REVIEW_VERIFICATION.md)** - Comprehensive code review with verification receipts
- **[CRITICAL_GAPS_IMPLEMENTATION.md](./CRITICAL_GAPS_IMPLEMENTATION.md)** - Original implementation plan
- **[VERIFICATION_RECEIPTS_ALL.md](./VERIFICATION_RECEIPTS_ALL.md)** - Executable verification commands
- **[USER_STORIES_WEEK.md](./USER_STORIES_WEEK.md)** - Week-long user stories

### Technical Reports
- **[METAL_VERIFICATION_REPORT.md](./METAL_VERIFICATION_REPORT.md)** - Metal GPU verification

---

## 🔐 Security & Deployment (Planned, Not Implemented)

### Planned API Keys
Format: `lai_<UUID>_<UUID>`
Storage: SHA-256 hashed in SQLite
Status: ❌ Not implemented

### Planned Rate Limiting
Default: 60 requests per minute per API key
Status: ❌ Not implemented

### Database
- SQLite 3 with automatic schema creation
- File location: `./legacy_ai.db`
- Connection pooling via sqlx
- Status: ✅ Schema created, ❌ No queries use it

---

## 🛠️ Troubleshooting

### Server won't start
```bash
# Check model file exists
ls -lh google_gemma-3-12b-it-Q4_K_M.gguf

# Verify binary exists
ls -lh target/release/server

# Check port availability
lsof -i :8080

# Check logs
tail -f server_startup.log
```

### High memory usage
```bash
# Run preflight script
./preflight.sh

# Check memory pressure
top -l 1 | grep PhysMem

# Purge inactive memory
sudo purge
```

### Build errors
```bash
# Update Rust
rustup update

# Clean build
cargo clean && cargo build --release

# Check dependencies
cargo tree
```

---

## 📈 Performance Optimization

### Memory Management
The preflight script (`preflight.sh`) optimizes M4 memory:
- Kills background processes (node, Notion, etc.)
- Purges inactive memory with `sudo purge`
- Ensures >2GB free RAM for smooth inference

**Current Memory Pressure:** ~67% (safe limit is 90%)

### GPU Acceleration
Metal GPU provides 40-80% utilization during inference:
- Model weights: 6.8GB (paged into GPU RAM)
- Context window: 32,768 tokens
- Quantization: Q4_K_M (4-bit)

---

## 🚀 Next Steps

### For Development Use
1. **Port Configuration Fix** (CRITICAL - 15 min)
   - Make UI port configurable
   - Update desktop UI to use correct server port

2. **Remove Warnings** (COMPLETED)
   - ✅ Removed unused imports
   - ✅ Added `#[allow(dead_code)]` to unused structs
   - ✅ Clean build achieved

### For Client Deployment (15-20 hours)

#### Phase 1: Authentication (3-4 hours)
- User registration endpoint
- API key generation with SHA-256 hashing
- Authentication middleware
- Request validation

#### Phase 2: OpenAI Compatibility (4-6 hours)
- `/v1/chat/completions` endpoint
- `/v1/completions` endpoint
- `/v1/models` endpoint
- `/v1/usage` endpoint
- Request/response format matching

#### Phase 3: Billing & Usage (2-3 hours)
- Token counting logic
- Usage record insertion
- Billing queries

#### Phase 4: Monitoring (2 hours)
- Prometheus `/metrics` endpoint
- Request latency histograms
- Grafana dashboard

#### Phase 5: Python SDK (3 hours)
- `legacy-ai` PyPI package
- OpenAI-compatible client
- Retry logic with exponential backoff

#### Phase 6: Examples & Docs (3-4 hours)
- Streamlit chat assistant
- Tauri document analyzer
- CLI code review bot
- API documentation
- Quick start guide

---

## 📞 Support

**Developer:** Douglas Talley
**Role:** Founder & Solo Developer, Legacy AI
**Platform:** DIOXUS - Local LLM Inference
**Model:** Google Gemma 3 12B (Q4_K_M)

---

## 📜 License

This is a local development environment for running Gemma 3. Please comply with Google's Gemma 3 license terms.

---

## 🔄 Recent Changes

**2026-01-22:**
- ✅ Fixed compilation warnings (unused imports, dead code)
- ✅ Added UUID and chrono support for database models
- ✅ Created comprehensive code review document
- ✅ Verified build and runtime functionality
- ⚠️ Identified critical gaps between documentation and implementation

---

**Built with ❤️ for the Legacy AI Foundry**
