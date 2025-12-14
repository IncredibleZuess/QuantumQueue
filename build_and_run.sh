#!/bin/bash
# Quick build and run script for development

echo "🦀 Building QuantumQueue..."

# Format code
echo "📝 Formatting code..."
cargo fmt

# Check for errors
echo "🔍 Checking code..."
cargo clippy -- -D warnings

if [ $? -ne 0 ]; then
    echo "❌ Clippy found issues. Please fix them before running."
    exit 1
fi

# Run tests
echo "🧪 Running tests..."
cargo test --quiet

if [ $? -ne 0 ]; then
    echo "❌ Tests failed. Please fix them before running."
    exit 1
fi

# Build and run
echo "🚀 Building and running..."
cargo run --release

echo "✅ Done!"
