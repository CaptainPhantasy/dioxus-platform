#!/bin/bash
# 🚀 Sidecar Pattern Launch Sequence for Gemma 3

echo "🧠 Initiating Sidecar Launch Protocol..."
echo "=========================================="

# 1. Clear Memory
echo "💾 Purging system cache..."
sudo purge

# 2. Launch the Brain (llama-server sidecar) in the background
# -ngl 1000 forces all layers onto M4 GPU
# -c 32768 sets context window to 32k
# Port 8081 is the inference sidecar
echo ""
echo "🔥 Igniting Brain (llama-server)..."
echo "   Model: google_gemma-3-12b-it-Q4_K_M.gguf"
echo "   Port: 8081"
echo "   GPU Layers: All (M4 Metal)"
echo "   Context: 32768 tokens"
echo ""

./brain_src/build/bin/llama-server \
    -m ./google_gemma-3-12b-it-Q4_K_M.gguf \
    --port 8081 \
    -ngl 1000 \
    -c 32768 \
    --host 0.0.0.0 \
    > brain.log 2>&1 &

BRAIN_PID=$!

echo "✅ Brain ignited (PID: $BRAIN_PID)"
echo ""
echo "⏳ Waiting 5 seconds for brain to initialize..."
sleep 5

# Check if brain is still running
if ! kill -0 $BRAIN_PID 2>/dev/null; then
    echo "❌ Brain failed to start! Check brain.log for details."
    cat brain.log
    exit 1
fi

echo "✅ Brain is running and healthy"
echo ""
echo "🖥️  Launching Legacy AI Server (Rust)..."
echo "   Port: 8080"
echo "   Mode: HTTP Proxy to Sidecar"
echo ""

# 3. Launch the Face (Rust Server)
# Set environment variables
export SIDECAR_URL=http://localhost:8081
export PORT=8080

# Start the Rust server
./target/release/server

# Cleanup on exit
echo ""
echo "🛑 Shutting down brain..."
kill $BRAIN_PID 2>/dev/null || true
echo "✅ Cleanup complete"
