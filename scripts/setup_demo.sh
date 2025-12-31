#!/usr/bin/env bash

# Autonogrammer Demo Setup Script

set -e

echo "🔧 Autonogrammer Demo Setup"
echo "================================"

# Check Python installation
if ! command -v python3 &> /dev/null; then
    echo "❌ Python 3 not found. Installing..."
    sudo apt-get update -qq
    sudo apt-get install -y python3 python3-pip python3-venv
    echo "✅ Python 3 installed"
else
    echo "✅ Python 3 found: $(python3 --version)"
fi

# Install Python dependencies
echo ""
echo "📦 Installing Python dependencies..."
echo "----------------------------------------"

if [ ! -d "venv" ]; then
    python3 -m venv venv
    source venv/bin/activate
fi

pip install --upgrade pip
pip install requests

# Check Docker
if command -v docker &> /dev/null; then
    echo "✅ Docker found"
else
    echo "❌ Docker not found. Please install Docker."
fi

echo ""
echo "✅ Setup complete!"
echo "----------------------------------------"
echo ""
echo "🚀 To run the demo:"
echo "   1. Start Phoenix app (in one terminal):"
echo "     cd phoenix_app && mix phx.server"
echo "   2. In another terminal, run demo:"
echo "     python examples/code_quality_demo/demo_runner.py"
echo "  3. View Coherence Guardian:"
echo "     open http://localhost:4000/dashboard"
echo ""
echo "📚 Documentation: docs/autonomous_testing_framework.md"
