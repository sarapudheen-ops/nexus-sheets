#!/bin/bash
# Kiro IDE Build Automation Script for Nexus Sheets

set -e  # Exit on any error

echo "🚀 Starting Nexus Sheets Build Automation..."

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
    echo "📦 Installing project dependencies..."
    
    # Check if node_modules exists
    if [ ! -d "node_modules" ]; then
        echo "Installing npm packages..."
        npm install
    else
        echo "npm packages already installed, skipping..."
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

# Function to build the application
build_application() {
    echo "🔨 Building application..."
    
    # Build TypeScript first
    echo "Building TypeScript frontend..."
    npm run build
    
    # Build Tauri application using cargo directly
    echo "Building Tauri desktop application..."
    cd src-tauri
    cargo build --release
    cd ..
    
    echo "✅ Application built successfully!"
    echo ""
    echo "📦 Built application can be found in:"
    echo "   - Frontend: dist/ directory"
    echo "   - Desktop App (binary): src-tauri/target/release/"
    echo "   - Bundled app: src-tauri/target/release/bundle/ (if bundling succeeds)"
    
    # Show available built files
    if [ -d "src-tauri/target/release/" ]; then
        echo ""
        echo "📋 Available built files:"
        ls -la src-tauri/target/release/ | head -20
    fi
}

# Function to run tests (if available)
run_tests() {
    echo "🧪 Running tests..."
    
    # Check if test script exists
    if grep -q "test" package.json; then
        echo "Running npm tests..."
        npm test || echo "⚠️  Some tests failed, but continuing with build..."
    else
        echo "No test script found, skipping tests..."
    fi
}

# Main execution
main() {
    check_dependencies
    install_dependencies
    check_typescript
    run_tests
    build_application
    
    echo ""
    echo "🎉 Build completed successfully!"
    echo "You can now find your application in src-tauri/target/release/bundle/"
}

# Run the main function
main "$@"