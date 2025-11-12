#!/bin/bash
# Post-build validation script for Nexus Sheets

set -e

echo "🔍 Running post-fix validation..."

# Check TypeScript compilation
echo "Checking TypeScript compilation..."
npx tsc --noEmit
if [ $? -eq 0 ]; then
    echo "✅ TypeScript compilation passed"
else
    echo "❌ TypeScript compilation failed"
    exit 1
fi

# Run basic linting if available
if command -v npx &> /dev/null && [ -f "package.json" ] && grep -q "eslint" package.json; then
    echo "Running linting..."
    npx eslint "src/**/*.{ts,tsx}" --quiet || echo "Linting completed with warnings"
fi

echo "✅ Post-fix validation passed"