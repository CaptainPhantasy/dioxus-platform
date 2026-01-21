# 🧠 Legacy AI Foundry - DIOXUS Platform

**Local LLM Inference Platform for Client Deployments**  
**Last Updated:** January 20, 2026  
**Status:** 🚀 Production Ready (Pending Gap Implementation)

---

## 📋 Quick Overview

**DIOXUS** is Legacy AI's local inference platform running Google's Gemma 3 (12B) on Apple Silicon M4 with Metal acceleration. It provides enterprise-grade features for client deployments including authentication, billing, monitoring, and OpenAI-compatible APIs.

### Current State
- ✅ **Core Infrastructure**: Rust/Axum server with llama.cpp integration
- ✅ **Real Inference**: Metal GPU acceleration confirmed working
- ⏳ **Business Features**: 8 critical gaps identified for client readiness
- 📊 **Implementation Plan**: Complete with verification receipts

---

## 🚀 Quick Start

### Prerequisites
- macOS 15+ (Apple Silicon M4 recommended)
- Rust toolchain (`rustup update`)
- OrbStack (for local PostgreSQL)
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

### Testing

```bash
# Health check
curl http://localhost:8080/health

# Inference test
curl -X POST http://localhost:8080/inference/generate \
  -H "Content-Type: application/json" \
  -d '{"prompt": "Hello Gemma 3!"}'
```

---

## 📊 Platform Architecture

```
┌─────────────────────────────────────────────┐
│          Client Applications               │
│  (Streamlit, Tauri, CLI, Custom Apps)      │
└─────────────────┬───────────────────────────┘
                  │ OpenAI-Compatible API
┌─────────────────▼───────────────────────────┐
│       Axum Web Server (Rust)               │
│  - /v1/chat/completions                    │
│  - /v1/completions                         │
│  - /v1/models                              │
│  - /v1/usage                               │
└─────────────────┬───────────────────────────┘
                  │
┌─────────────────▼───────────────────────────┐
│    Authentication & Billing Layer          │
│  - API Key Validation (SHA-256)            │
│  - Rate Limiting (60 req/min)              │
│  - Token Counting & Usage Tracking         │
└─────────────────┬───────────────────────────┘
                  │
┌─────────────────▼───────────────────────────┐
│      Inference Engine (llama.cpp)          │
│  - Gemma 3 12B (Q4_K_M quantization)       │
│  - Metal GPU Acceleration                  │
│  - 32,768 token context window             │
└─────────────────┬───────────────────────────┘
                  │
┌─────────────────▼───────────────────────────┐
│         PostgreSQL Database                │
│  - Users & API Keys                        │
│  - Usage Records                           │
│  - Billing Data                            │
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
| **Server Port** | 8080 (current) → 3000 (target) |
| **Database** | PostgreSQL 16 (OrbStack) |
| **API Compatibility** | OpenAI v1 |

---

## 📁 Project Structure

```
DIOXUS/
├── server/              # Axum web server
│   ├── src/
│   │   ├── main.rs      # Entry point
│   │   ├── lib.rs       # HTTP routing
│   │   └── inference.rs # llama.cpp integration
│   └── Cargo.toml
├── brain_src/           # llama.cpp build
│   └── build/bin/llama-cli
├── ui/                  # Dioxus desktop UI
├── core_engine/         # Tool execution framework
├── cli-app/             # Command-line interface
├── shared/              # Shared utilities
├── google_gemma-3-12b-it-Q4_K_M.gguf  # Model file
├── preflight.sh         # Memory optimization
└── docs/                # Additional documentation
```

---

## 🚧 Production Readiness

### ✅ Working Components
- Metal GPU initialization and acceleration
- llama.cpp process spawning and stdout capture
- SSE streaming token delivery
- Basic HTTP endpoints (health, inference)
- Desktop UI (Dioxus)

### ⏳ Implementation Required (8 Critical Gaps)

**Gap 1: Database (PostgreSQL)** - 30 min
- Persistent storage for users, API keys, usage records
- OrbStack integration for local development

**Gap 2: Authentication** - 2 hours
- API key generation (SHA-256 hashed)
- Request validation middleware
- Admin endpoints for user management

**Gap 3: Billing & Usage Tracking** - 3 hours
- Token counting (prompt + completion)
- Usage records per API key
- `/v1/usage` endpoint for billing

**Gap 4: OpenAI-Compatible API** - 4 hours
- `/v1/chat/completions` endpoint
- `/v1/completions` endpoint
- `/v1/models` endpoint
- Streaming SSE responses

**Gap 5: Python SDK** - 3 hours
- `legacy-ai` PyPI package
- OpenAI-compatible client interface
- Retry logic with exponential backoff

**Gap 6: Monitoring & Metrics** - 2 hours
- Prometheus `/metrics` endpoint
- Request latency histograms
- Grafana dashboard JSON

**Gap 7: Example Applications** - 4 hours
- Chat Assistant (Streamlit)
- Document Analyzer (Tauri)
- Code Review Bot (CLI)

**Gap 8: Documentation** - 3 hours
- Quick Start guide
- API reference
- SDK documentation
- Tutorials

**Total Implementation Time:** ~21.5 hours (3-4 days)

---

## 📚 Documentation

### Core Documents
- **[CRITICAL_GAPS_IMPLEMENTATION.md](./CRITICAL_GAPS_IMPLEMENTATION.md)** - Complete implementation plan with code snippets and verification receipts
- **[VERIFICATION_RECEIPTS_ALL.md](./VERIFICATION_RECEIPTS_ALL.md)** - Executable commands to verify each component works
- **[USER_STORIES_WEEK.md](./USER_STORIES_WEEK.md)** - Week-long user stories for Douglas Talley (50% internal, 50% client work)
- **[MOCK_UNFINISHED_ASSESSMENT.md](./MOCK_UNFINISHED_ASSESSMENT.md)** - Detailed assessment of mock/unfinished components

### Technical Reports
- **[METAL_VERIFICATION_REPORT.md](./METAL_VERIFICATION_REPORT.md)** - Metal GPU initialization and utilization verification

---

## 🔐 Security & Deployment

### API Keys
API keys use SHA-256 hashing and are stored securely in PostgreSQL. Keys follow the format:
```
lai_<UUID>_<UUID>
```

### Rate Limiting
- Default: 60 requests per minute per API key
- Configurable via environment variables
- Returns HTTP 429 when limit exceeded

### Database
- PostgreSQL 16 running in OrbStack
- Automatic backups via Docker volumes
- Connection pooling via sqlx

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

1. **Review Implementation Plan**
   ```bash
   cat CRITICAL_GAPS_IMPLEMENTATION.md
   ```

2. **Implement Gaps 1-5** (Blockers)
   - Database, Auth, Billing, OpenAI API, SDK

3. **Implement Gaps 6-8** (High Priority)
   - Monitoring, Examples, Documentation

4. **Verify All Components**
   ```bash
   # Run verification script
   bash verify_all_gaps.sh
   ```

5. **Deploy to Staging**
   - Onboard first pilot client
   - Gather feedback and iterate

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

**Built with ❤️ for the Legacy AI Foundry**
