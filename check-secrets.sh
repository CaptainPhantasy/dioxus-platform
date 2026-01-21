#!/bin/bash
# Repository Hygiene Script - DIOXUS Platform
# Checks for unsecured secrets and verifies .gitignore coverage

echo "🔍 DIOXUS Repository Hygiene Check"
echo "===================================="
echo ""

SECRETS_FOUND=0
GITIGNORE_ISSUES=0

# Check for .env files in root
echo "[1] Checking for environment files with secrets..."
if [ -f ".env" ] || [ -f ".env.local" ]; then
    echo "⚠️  WARNING: .env file found in DIOXUS root directory"
    echo "   These should be in .gitignore and never committed"
    SECRETS_FOUND=$((SECRETS_FOUND + 1))
else
    echo "✅ No .env files in DIOXUS root"
fi

# Check for API keys in Markdown files
echo ""
echo "[2] Scanning documentation for exposed API keys..."
if grep -r "sk-ant-" *.md 2>/dev/null; then
    echo "❌ CRITICAL: Anthropic API keys found in Markdown files!"
    SECRETS_FOUND=$((SECRETS_FOUND + 10))
elif grep -r "sk-proj-" *.md 2>/dev/null; then
    echo "❌ CRITICAL: OpenAI API keys found in Markdown files!"
    SECRETS_FOUND=$((SECRETS_FOUND + 10))
else
    echo "✅ No API keys found in DIOXUS documentation"
fi

# Check for .gitignore coverage
echo ""
echo "[3] Verifying .gitignore coverage..."
GITIGNORE_PATTERNS=(
    ".env"
    "*.env.local"
    "*.key"
    "*.secret"
    "*credentials*"
    "secrets/"
)

for pattern in "${GITIGNORE_PATTERNS[@]}"; do
    if ! grep -q "$pattern" .gitignore 2>/dev/null; then
        echo "⚠️  Missing pattern in .gitignore: $pattern"
        GITIGNORE_ISSUES=$((GITIGNORE_ISSUES + 1))
    fi
done

if [ $GITIGNORE_ISSUES -eq 0 ]; then
    echo "✅ .gitignore properly configured for secrets"
fi

# Check for hardcoded credentials in source code
echo ""
echo "[4] Scanning Rust source files for hardcoded secrets..."
# Filter out token-related LLM terms (these are NOT secrets)
if grep -r "api_key\|API_KEY\|secret\|password" --include="*.rs" server/ core_engine/ cli-app/ 2>/dev/null | grep -v "// " | grep -v "use " | grep -v "token"; then
    echo "⚠️  WARNING: Potential hardcoded secrets in Rust code"
    echo "   (Please review manually to confirm these are placeholders)"
    SECRETS_FOUND=$((SECRETS_FOUND + 1))
else
    echo "✅ No obvious hardcoded secrets in Rust code"
fi

# Summary
echo ""
echo "===================================="
echo "SUMMARY"
echo "===================================="

if [ $SECRETS_FOUND -eq 0 ] && [ $GITIGNORE_ISSUES -eq 0 ]; then
    echo "✅ REPOSITORY HYGIENE: EXCELLENT"
    echo "   No unsecured secrets detected"
    echo "   .gitignore properly configured"
    echo ""
    echo "🚀 Safe to proceed with git commit"
    exit 0
else
    echo "❌ REPOSITORY HYGIENE: ISSUES FOUND"
    echo ""
    if [ $SECRETS_FOUND -gt 0 ]; then
        echo "   - Secrets exposed: $SECRETS_FOUND"
    fi
    if [ $GITIGNORE_ISSUES -gt 0 ]; then
        echo "   - .gitignore issues: $GITIGNORE_ISSUES"
    fi
    echo ""
    echo "🛑 DO NOT COMMIT until issues are resolved"
    exit 1
fi
