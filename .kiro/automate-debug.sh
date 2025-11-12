#!/bin/bash
# Kiro IDE Debug Automation Script for Nexus Sheets

set -e  # Exit on any error

echo "🚀 Starting Nexus Sheets Debug Automation..."

# Function to check if dependencies are installed
check_dependencies() {
    echo "🔍 Checking dependencies..."
    
    if ! command -v node &> /dev/null; then
        echo "❌ Node.js is not installed. Please install Node.js first."
        exit 1
    fi
    
    if ! command -v npm &> /dev/null; then
        echo "❌ npm is not installed. Please install npm first."
        exit 1
    fi
    
    if ! command -v cargo &> /dev/null; then
        echo "⚠️  Cargo is not installed. Rust may not be available."
        read -p "Do you want to continue anyway? (y/n): " -n 1 -r
        echo
        if [[ ! $REPLY =~ ^[Yy]$ ]]; then
            exit 1
        fi
    else
        if ! command -v cargo-tauri &> /dev/null; then
            echo "⚠️  Tauri CLI is not installed. Installing..."
            cargo install tauri-cli
        fi
    fi
    
    echo "✅ Dependencies check passed"
}

# Function to install project dependencies
install_dependencies() {
    echo "📦 Installing project dependencies..."
    
    # Check if node_modules exists
    if [ ! -d "node_modules" ]; then
        echo "Installing npm packages..."
        npm install
    else
        echo "npm packages already installed, skipping..."
    fi
    
    # Check if Rust dependencies are built
    if [ ! -d "src-tauri/target" ]; then
        echo "Building Rust dependencies..."
        cd src-tauri
        cargo build
        cd ..
    else
        echo "Rust dependencies already built, skipping..."
    fi
    
    echo "✅ Dependencies installed"
}

# Function to check TypeScript compilation
check_typescript() {
    echo "🔍 Checking TypeScript compilation..."
    if npx tsc --noEmit; then
        echo "✅ TypeScript compilation passed"
    else
        echo "❌ TypeScript compilation has errors:"
        echo ""
        npx tsc --noEmit
        echo ""
        echo "🔧 Common fixes for TypeScript errors:"
        echo "   - Unused variables/functions: Remove or use them"
        echo "   - Missing properties: Add to type definition"
        echo "   - Type mismatches: Check variable types"
        echo "   - Missing imports: Add import statements"
        echo ""
        read -p "Would you like to see detailed error information? (y/n): " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            npx tsc --noEmit --verbose
        fi
        echo ""
        echo "❌ TypeScript compilation failed - please fix errors before continuing"
        exit 1
    fi
}

# Function to start the debugging session
start_debugging() {
    echo "🔧 Starting debugging session..."
    
    # Check if port 5173 is in use and handle it
    if lsof -Pi :5173 -sTCP:LISTEN -t >/dev/null; then
        echo "⚠️  Port 5173 is already in use"
        read -p "Would you like to kill the process using port 5173? (y/n): " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            fuser -k 5173/tcp
            sleep 2  # Wait for port to be released
        else
            echo "❌ Cannot start debugging - port 5173 is in use"
            echo "💡 Tip: You can change the port in vite.config.ts or kill the existing process"
            exit 1
        fi
    fi
    
    # Start the Tauri development server in the background
    echo "Starting Tauri development server..."
    npm run tauri:dev &
    
    # Store the process ID
    SERVER_PID=$!
    
    echo "📋 Debug server started with PID: $SERVER_PID"
    echo "🌐 Application will be available at the Tauri window"
    echo "🔧 Debugging tools are now active"
    
    # Wait for the process to complete
    wait $SERVER_PID
}

# Function to clean up
cleanup() {
    echo "🧹 Cleaning up..."
    # Kill any background processes if needed
    jobs -p | xargs -r kill
    echo "✅ Cleanup completed"
}

# Main execution
main() {
    # Set up cleanup function to run on exit
    trap cleanup EXIT
    
    # Execute the automation steps
    check_dependencies
    install_dependencies
    check_typescript
    start_debugging
}

# Run the main function
main "$@"