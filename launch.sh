#!/bin/bash
# 🚀 FINAL SOUL INJECTION - Launch Script
# Uses CLI Wrapper Pattern for Gemma 3 12B on M4 Metal

echo "🧠 FINAL SOUL INJECTION - GEMMA 3 LIVE"
echo "======================================"
echo ""

# 1. Memory optimization
echo "💾 Optimizing memory..."
sudo purge

# 2. Launch Rust Server with CLI Wrapper
echo ""
echo "🔥 Launching Gemma 3 Inference Server..."
echo "   Model: google_gemma-3-12b-it-Q4_K_M.gguf"
echo "   Mode: CLI Wrapper (llama-cli)"
echo "   Port: 8080"
echo ""

MODEL_PATH=./google_gemma-3-12b-it-Q4_K_M.gguf \
PORT=8080 \
./target/release/server

echo ""
echo "✅ Server stopped"
