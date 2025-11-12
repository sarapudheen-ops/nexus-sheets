#!/bin/bash
# Kiro IDE Combined Automation Script for Nexus Sheets

set -e  # Exit on any error

echo "🚀 Nexus Sheets - Combined Automation Tool"
echo "Choose an option:"
echo "1) Debug (Development mode with hot reload)"
echo "2) Build (Production build)"
echo "3) Test (Run tests only)"
echo "4) Quick Debug (Skip dependency checks)"
read -p "Enter your choice (1-4): " choice

# Function to check dependencies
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
        echo "❌ Cargo is not installed. Please install Rust first."
        exit 1
    fi
    
    if ! command -v cargo-tauri &> /dev/null; then
        echo "⚠️  Tauri CLI is not installed. Installing..."
        cargo install tauri-cli
    fi
    
    echo "✅ Dependencies check passed"
}

# Function to install project dependencies
install_dependencies() {
    if [ ! -d "node_modules" ]; then
        echo "📦 Installing npm packages..."
        npm install
    else
        echo "📦 Dependencies already installed"
    fi
}

# Function to check TypeScript compilation
check_typescript() {
    echo "🔍 Checking TypeScript compilation..."
    if npx tsc --noEmit; then
        echo "✅ TypeScript compilation passed"
    else
        echo "❌ TypeScript compilation has errors:"
        echo ""
        npx tsc --noEmit 2>&1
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

# Function to debug the application
debug_application() {
    echo "🔧 Starting development server..."
    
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
    
    npm run tauri:dev
}

# Function to build the application
build_application() {
    echo "🔨 Building application..."
    
    # Build TypeScript first
    echo "Building TypeScript frontend..."
    npm run build
    
    # Build Tauri application
    echo "Building Tauri desktop application..."
    npm run tauri:build
    
    echo "✅ Application built successfully!"
    echo ""
    echo "📦 Built application can be found in src-tauri/target/release/bundle/"
}

# Function to run tests
run_tests() {
    echo "🧪 Running tests..."
    
    if grep -q "test" package.json; then
        npm test
    else
        echo "No test script found in package.json"
        exit 1
    fi
}

# Main execution based on user choice
case $choice in
    1)
        echo " chosen: Debug"
        check_dependencies
        install_dependencies
        check_typescript
        debug_application
        ;;
    2)
        echo " chosen: Build" 
        check_dependencies
        install_dependencies
        check_typescript
        build_application
        ;;
    3)
        echo " chosen: Test"
        run_tests
        ;;
    4)
        echo " chosen: Quick Debug"
        debug_application
        ;;
    *)
        echo "❌ Invalid choice. Please run the script again and choose 1, 2, 3, or 4."
        exit 1
        ;;
esac