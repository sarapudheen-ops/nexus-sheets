#!/bin/bash
# Development environment status checker

echo "🔍 Nexus Sheets Development Environment Status"
echo ""

# Check if the main processes are running
echo "📋 Running Processes:"
tauri_running=$(pgrep -f "tauri dev" | wc -l)
vite_running=$(pgrep -f "vite" | wc -l)
node_running=$(pgrep -f "npm.*tauri:dev" | wc -l)

echo "   Tauri dev processes: $tauri_running"
echo "   Vite dev processes: $vite_running" 
echo "   Node wrapper processes: $node_running"

# Check ports
echo ""
echo "🔌 Port Status:"
if lsof -Pi :5173 -sTCP:LISTEN -t >/dev/null; then
    echo "   Port 5173 (Vite): ✅ IN USE"
else
    echo "   Port 5173 (Vite): ❌ FREE"
fi

if lsof -Pi :1420 -sTCP:LISTEN -t >/dev/null; then
    echo "   Port 1420 (Tauri): ✅ IN USE" 
else
    echo "   Port 1420 (Tauri): ❌ FREE"
fi

# Provide status summary
echo ""
if [ $tauri_running -gt 0 ] && [ $vite_running -gt 0 ]; then
    echo "✅ Development server is running successfully!"
    echo "🌐 Access your application through the Tauri window that should have opened"
    echo ""
    echo "🔧 To stop the development server, use:"
    echo "   pkill -f 'tauri dev'  # Stop Tauri backend"
    echo "   pkill -f 'vite'       # Stop Vite frontend"
    echo "   Or stop the parent automate-debug.sh script"
else
    echo "⚠️  Development server may not be running properly"
    echo "💡 Try running '.kiro/automate-debug.sh' again"
fi

echo ""
echo "📋 Process details:"
ps aux | grep -E "(tauri dev|vite)" | grep -v grep | head -10