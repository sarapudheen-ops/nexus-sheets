#!/bin/bash
# Port management utility for Nexus Sheets development

set -e

show_usage() {
    echo "Usage: $0 [command]"
    echo "Commands:"
    echo "  check    Check if port 5173 is in use"
    echo "  kill     Kill process using port 5173"
    echo "  list     List processes using port 5173"
    echo "  free     Free up port 5173 (kill + verify)"
    echo "  all      Check all common dev ports (5173, 1420)"
}

check_port() {
    if lsof -Pi :5173 -sTCP:LISTEN -t >/dev/null; then
        echo "❌ Port 5173 is in use"
        lsof -Pi :5173 -sTCP:LISTEN
        return 1
    else
        echo "✅ Port 5173 is free"
        return 0
    fi
}

kill_port() {
    if lsof -Pi :5173 -sTCP:LISTEN -t >/dev/null; then
        echo "Killing process on port 5173..."
        fuser -k 5173/tcp
        sleep 2  # Wait for port to be released
        echo "✅ Port 5173 should now be free"
    else
        echo "✅ Port 5173 is already free"
    fi
}

list_port() {
    echo "Processes using port 5173:"
    lsof -Pi :5173 -sTCP:LISTEN
}

free_port() {
    kill_port
    if ! lsof -Pi :5173 -sTCP:LISTEN -t >/dev/null; then
        echo "✅ Port 5173 is now free"
    else
        echo "⚠️  Port 5173 may still be in use, please check manually"
    fi
}

check_all_ports() {
    echo "Checking common development ports..."
    echo ""
    
    echo "Port 5173 (Vite dev server):"
    if lsof -Pi :5173 -sTCP:LISTEN -t >/dev/null; then
        echo "  ❌ IN USE"
        lsof -Pi :5173 -sTCP:LISTEN | head -n 2
    else
        echo "  ✅ FREE"
    fi
    
    echo ""
    echo "Port 1420 (Tauri):"
    if lsof -Pi :1420 -sTCP:LISTEN -t >/dev/null; then
        echo "  ❌ IN USE"
        lsof -Pi :1420 -sTCP:LISTEN | head -n 2
    else
        echo "  ✅ FREE"
    fi
}

case "${1:-check}" in
    "check")
        check_port
        ;;
    "kill")
        kill_port
        ;;
    "list")
        list_port
        ;;
    "free")
        free_port
        ;;
    "all")
        check_all_ports
        ;;
    *)
        show_usage
        exit 1
        ;;
esac