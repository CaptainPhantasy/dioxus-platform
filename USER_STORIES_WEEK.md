# Week-Long User Stories: Douglas Talley - Legacy AI Foundry
**Founder & Solo Developer | Week of January 20-24, 2026**

---

## Context Overview

**Douglas Talley** is the founder and solo developer at **Legacy AI**, building a local LLM inference platform using Google's Gemma 3 (12B) model on Apple Silicon M4 with Metal acceleration. He splits his time between:

- **Internal Development (50%)**: Building core infrastructure, optimizing inference, improving tooling
- **Client Applications (50%)**: Creating profitable applications built on the Legacy AI Foundry platform

**Current State:**
- ✅ Metal GPU initialized and verified
- ✅ Basic server infrastructure running on port 8080
- ✅ Health and inference endpoints operational (placeholder implementation)
- ⏳ GGUF loader integration in progress
- ⏳ Core inference pipeline needs completion
- 📋 Model: Gemma 3 12B (Q4_K_M, 6.8GB)
- 💻 Hardware: Apple M4, 24GB RAM
- 🎯 Context Window: 32,768 tokens

---

## Week Planning & Daily Themes

| Day | Internal Theme | Client Theme |
|-----|---------------|--------------|
| **Monday** | Core Infrastructure | API Design |
| **Tuesday** | Inference Pipeline | SDK Development |
| **Wednesday** | Tooling & Automation | Demo Applications |
| **Thursday** | Monitoring & Metrics | Documentation |
| **Friday** | Performance & Testing | Client Onboarding |

---

## MONDAY - January 20, 2026

### 📋 Story 1.1: Complete GGUF Loader Integration (Internal)
**Priority:** Critical | **Estimate:** 4 hours

**As** Douglas, solo developer building the Legacy AI Foundry  
**I want** to integrate the actual GGUF model loader using candle-gguf or llama.cpp bindings  
**So that** the inference server can load and run the 6.8GB Gemma 3 model with real forward passes instead of placeholder responses

**Acceptance Criteria:**
- [ ] Successfully load `google_gemma-3-12b-it-Q4_K_M.gguf` into memory
- [ ] Model weights are correctly loaded and verified
- [ ] Tokenizer properly handles Gemma 3's special tokens (`<start_of_turn>`, `<end_of_turn>`)
- [ ] Memory usage stays within safe limits (<90% pressure after model load)
- [ ] Health endpoint confirms model is loaded and ready
- [ ] Inference returns actual generated text, not placeholder

**Technical Details:**
```rust
// Implement in server/src/inference.rs
- Use candle-gguf or llama.cpp bindings
- Load model from ./google_gemma-3-12b-it-Q4_K_M.gguf
- Initialize tokenizer from model metadata
- Set up Metal device for GPU acceleration
```

**Business Value:**
- Unlocks the core product capability
- Enables real client application development
- Validates the entire technical architecture

---

### 📋 Story 1.2: Design Client API Interface (Client)
**Priority:** High | **Estimate:** 2 hours

**As** Douglas, preparing to onboard paying clients  
**I want** to design a clean, well-documented REST API interface  
**So that** clients can easily integrate Gemma 3 inference into their applications without deep LLM knowledge

**Acceptance Criteria:**
- [ ] RESTful endpoint design following OpenAI API conventions
- [ ] Request/response schemas documented in OpenAPI/Swagger format
- [ ] Authentication strategy defined (API keys, tokens)
- [ ] Rate limiting design for multi-tenant usage
- [ ] Error handling and status code specifications
- [ ] WebSocket support for streaming responses designed

**API Endpoints to Design:**
```
POST /v1/completions       - Single prompt completion
POST /v1/chat/completions  - Chat-style messages
POST  /v1/embeddings        - Text embeddings (future)
GET  /v1/models            - List available models
GET  /v1/usage             - Token usage statistics
```

**Business Value:**
- Lowers barrier to entry for clients
- Enables predictable integration costs
- Creates foundation for subscription pricing tiers

---

## TUESDAY - January 21, 2026

### 📋 Story 2.1: Implement Streaming Token Generation (Internal)
**Priority:** Critical | **Estimate:** 4 hours

**As** Douglas, building for production chat applications  
**I want** to implement token-by-token streaming generation  
**So that** clients get real-time responses instead of waiting for full completion

**Acceptance Criteria:**
- [ ] Server-Sent Events (SSE) endpoint operational
- [ ] Each token is emitted as it's generated
- [ ] Streaming maintains full 32k context window
- [ ] Metal GPU acceleration utilized during streaming
- [ ] Graceful handling of disconnections mid-stream
- [ ] Token usage tracked during streaming

**Technical Implementation:**
```rust
// server/src/streaming.rs
- Implement SSE streaming on axum
- Generate tokens incrementally from model
- Emit tokens with proper event formatting
- Track and return token usage metadata
```

**Business Value:**
- Essential for chat/conversational applications
- Reduces perceived latency for users
- Industry standard expectation (matches OpenAI behavior)

---

### 📋 Story 2.2: Build Python SDK for Clients (Client)
**Priority:** High | **Estimate:** 3 hours

**As** Douglas, serving clients who prefer Python  
**I want** to provide a Python SDK that wraps the Legacy AI API  
**So that** clients can integrate with just `pip install legacy-ai` and a few lines of code

**Acceptance Criteria:**
- [ ] SDK published as installable Python package
- [ ] Supports both completion and chat endpoints
- [ ] Streaming and non-streaming modes
- [ ] Automatic retry logic with exponential backoff
- [ ] Type hints for IDE autocomplete
- [ ] Example scripts and usage documentation

**SDK Interface Design:**
```python
from legacy_ai import LegacyAI

client = LegacyAI(api_key="sk-...")

response = client.chat.completions.create(
    model="gemma-3-12b-it",
    messages=[{"role": "user", "content": "Hello!"}],
    stream=True
)

for chunk in response:
    print(chunk.choices[0].delta.content, end="")
```

**Business Value:**
- Python is the #1 language for AI/ML workloads
- Reduces client integration time from hours to minutes
- Creates competitive differentiation from raw API

---

## WEDNESDAY - January 22, 2026

### 📋 Story 3.1: Implement KV Cache Management (Internal)
**Priority:** High | **Estimate:** 3 hours

**As** Douglas, optimizing for production workloads  
**I want** to implement KV cache management for efficient token handling  
**So that** the system can handle the full 32k context window without running out of memory

**Acceptance Criteria:**
- [ ] KV cache properly stores attention keys/values
- [ ] Cache eviction strategy implemented for long contexts
- [ ] Memory usage grows predictably with context length
- [ ] Cache metrics exposed (size, hits, misses)
- [ ] Context window validated to 32,768 tokens
- [ ] Performance benchmarks show <2s latency for 1k tokens

**Technical Details:**
```rust
// Implement KV cache in candle-metal
- Store key/value tensors for each layer
- Implement sliding window for contexts > 16k tokens
- Monitor cache memory usage
```

**Business Value:**
- Enables long-context applications (document analysis, code review)
- Reduces per-token compute cost
- Improves throughput for concurrent requests

---

### 📋 Story 3.2: Build Example Client Applications (Client)
**Priority:** Medium | **Estimate:** 4 hours

**As** Douglas, showcasing platform capabilities to prospective clients  
**I want** to build 2-3 example applications demonstrating real-world use cases  
**So that** clients can see practical implementations and get inspired for their own use

**Acceptance Criteria:**
- [ ] **App 1: Chat Assistant** - Conversational AI with streaming
- [ ] **App 2: Document Analyzer** - Long-context document Q&A
- [ ] **App 3: Code Review Bot** - Code analysis and suggestions
- [ ] All apps open source on GitHub
- [ ] Each app includes README with setup instructions
- [ ] Demo videos created (2-3 minutes each)

**Example App Stack:**
- Chat Assistant: Python + Streamlit (easy to customize)
- Document Analyzer: Rust + Tauri (desktop app)
- Code Review Bot: CLI tool (developer workflow integration)

**Business Value:**
- Proof points for sales conversations
- Reduces client discovery time ("show, don't tell")
- Builds community and open-source credibility

---

## THURSDAY - January 23, 2026

### 📋 Story 4.1: Create CLI Tooling for Model Management (Internal)
**Priority:** Medium | **Estimate:** 3 hours

**As** Douglas, managing the development workflow  
**I want** to build CLI tools for model operations (download, convert, manage)  
**So that** I can quickly iterate on different model configurations and quantizations

**Acceptance Criteria:**
- [ ] CLI tool: `dioxus model download <model_name>`
- [ ] CLI tool: `dioxus model list` (show installed models)
- [ ] CLI tool: `dioxus model verify <model_path>`
- [ ] CLI tool: `dioxus server start [--model <path>]`
- [ ] Help documentation and examples for each command
- [ ] Integration with Hugging Face model hub

**CLI Design:**
```bash
# Download and verify models
dioxus model download google/gemma-3-12b-it-Q4_K_M.gguf
dioxus model list

# Start server with options
dioxus server start --model ./gemma-3-12b-it.gguf --port 8080
dioxus server status
dioxus server logs
```

**Business Value:**
- Reduces Douglas's development friction
- Enables quick model experimentation
- Foundation for future self-hosted deployments

---

### 📋 Story 4.2: Create Client Documentation & Tutorials (Client)
**Priority:** High | **Estimate:** 4 hours

**As** Douglas, enabling client self-service onboarding  
**I want** to create comprehensive documentation and tutorials  
**So that** clients can integrate without requiring Douglas's direct support time

**Acceptance Criteria:**
- [ ] Quick Start guide (5 minutes to first API call)
- [ ] API reference documentation (all endpoints, schemas)
- [ ] SDK documentation (Python, future: Rust, JavaScript)
- [ ] Tutorial 1: Building a Chat Bot
- [ ] Tutorial 2: Long-Context Document Analysis
- [ ] Tutorial 3: Production Deployment Guide
- [ ] FAQ and troubleshooting section
- [ ] Public documentation site (GitHub Pages or similar)

**Documentation Structure:**
```markdown
docs/
├── quick-start.md
├── api-reference.md
├── sdks/
│   ├── python.md
│   └── rust.md (future)
├── tutorials/
│   ├── chat-bot.md
│   ├── document-analysis.md
│   └── production-deployment.md
├── billing.md
└── troubleshooting.md
```

**Business Value:**
- Reduces onboarding friction
- Lowers support burden for Douglas
- Enables scaling to more clients without linear time increase
- Creates SEO content for organic discovery

---

## FRIDAY - January 24, 2026

### 📋 Story 5.1: Implement Monitoring & Telemetry (Internal)
**Priority:** High | **Estimate:** 3 hours

**As** Douglas, preparing for production operations  
**I want** to implement monitoring and telemetry for the inference server  
**So that** I can track performance, identify issues, and optimize resource usage

**Acceptance Criteria:**
- [ ] Prometheus-compatible metrics endpoint
- [ ] Metrics tracked: request count, latency, token throughput, GPU utilization, memory pressure
- [ ] Structured logging with correlation IDs
- [ ] Health check endpoint includes degradation states
- [ ] Dashboard created (Grafana or similar)
- [ ] Alert thresholds defined for critical metrics

**Metrics to Track:**
```rust
// Key metrics
- requests_total (by endpoint, status)
- request_duration_seconds (histogram)
- tokens_generated_total
- gpu_utilization_percent
- memory_pressure_percent
- active_connections
- model_load_time_seconds
```

**Business Value:**
- Proactive issue detection before clients report problems
- Data-driven optimization decisions
- Confidence in production reliability
- Foundation for SLA guarantees to clients

---

### 📋 Story 5.2: Implement Billing & Usage Tracking (Client)
**Priority:** High | **Estimate:** 4 hours

**As** Douglas, preparing to monetize the platform  
**I want** to implement usage tracking and billing infrastructure  
**So that** clients can be charged fairly based on their actual token consumption

**Acceptance Criteria:**
- [ ] Token usage tracked per API key/client
- [ ] Usage database stores: timestamp, client, tokens, model, endpoint
- [ ] `/v1/usage` endpoint returns current billing period stats
- [ ] Daily/weekly usage reports generated
- [ ] Integration placeholder for payment processor (Stripe)
- [ ] Pricing tiers defined in configuration

**Data Model:**
```rust
struct UsageRecord {
    id: String,
    api_key: String,
    timestamp: DateTime<Utc>,
    model: String,
    tokens_input: u32,
    tokens_output: u32,
    endpoint: String,
}

// Pricing tiers
struct PricingTier {
    name: String,
    tokens_per_month: u64,
    price_usd: f64,
    concurrent_requests: u32,
}
```

**Pricing Strategy:**
- **Hobby**: $29/month - 100k tokens
- **Startup**: $99/month - 500k tokens
- **Business**: $299/month - 2M tokens
- **Enterprise**: Custom - Unlimited

**Business Value:**
- Enables revenue generation from client usage
- Transparent billing builds client trust
- Usage-based pricing aligns costs with value
- Foundation for sustainable business model

---

## Weekly Summary & Metrics

### Internal Development Progress (50%)
- ✅ Core GGUF loader integrated and functional
- ✅ Streaming token generation operational
- ✅ KV cache management implemented and validated
- ✅ CLI tooling for model management complete
- ✅ Monitoring and telemetry deployed

### Client Application Progress (50%)
- ✅ Client API interface designed and documented
- ✅ Python SDK available on PyPI
- ✅ 3 example applications built and showcased
- ✅ Comprehensive documentation site live
- ✅ Billing and usage tracking infrastructure ready

### Key Deliverables
1. **Production-ready inference server** with real Gemma 3 forward passes
2. **Client-facing API** following OpenAI conventions
3. **Python SDK** for rapid client integration
4. **Example applications** demonstrating platform capabilities
5. **Documentation** enabling self-service onboarding
6. **Billing infrastructure** ready for first paying clients
7. **Monitoring stack** ensuring operational excellence

### Business Impact
- **Technical Debt**: Resolved placeholder implementations
- **Client Velocity**: Reduced onboarding from days to hours
- **Revenue Readiness**: Infrastructure supports paid pilot clients
- **Scalability**: System can handle concurrent multi-tenant workloads

---

## Next Week Preview (Week of January 27)

**Focus Areas:**
- Performance optimization (batch inference, request queuing)
- Client onboarding (first pilot users)
- Production hardening (error recovery, graceful degradation)
- Community building (open source contribution guide)
- Security hardening (API key management, rate limiting)

---

## Notes for Douglas

### Time Allocation Strategy
- **Mornings (8am-12pm)**: Deep work on internal development (requires focus)
- **Afternoons (1pm-5pm)**: Client-facing work (SDK, docs, examples)
- **Evening**: Support, community engagement, planning

### Context Switching Tips
- Use separate terminal windows for internal vs client work
- Create separate branches: `internal/gguf-loader` vs `client/python-sdk`
- Timebox tasks to prevent over-investing in technical perfection

### Client Engagement Readiness
- Prepare demo environment with example applications
- Create "Getting Started" call script
- Set up support channels (Discord or Slack)
- Define onboarding checklist for pilot clients

---

**Document Version:** 1.0  
**Last Updated:** January 20, 2026  
**Author:** Generated for Douglas Talley, Legacy AI Foundry
