#!/bin/bash

# Nexus Sheets System Dependencies Installation Script
# This script handles cross-platform dependency installation

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${GREEN}Nexus Sheets Dependency Installer${NC}"
echo "=================================="

# Detect OS
if [[ "$OSTYPE" == "linux-gnu"* ]]; then
    # Linux
    if command -v apt-get &> /dev/null; then
        # Debian/Ubuntu
        echo -e "${YELLOW}Detected Debian/Ubuntu system${NC}"
        echo "Installing WebKit and GTK dependencies..."
        
        sudo apt-get update
        sudo apt-get install -y \
            libwebkit2gtk-4.0-dev \
            libjavascriptcoregtk-4.1-dev \
            libgtk-3-dev \
            libsoup2.4-dev \
            libglib2.0-dev \
            libgdk-pixbuf2.0-dev \
            libcairo2-dev \
            libpango1.0-dev \
            libatk1.0-dev \
            build-essential \
            curl \
            wget \
            file \
            libssl-dev \
            libayatana-appindicator3-dev \
            librsvg2-dev
            
    elif command -v yum &> /dev/null; then
        # RHEL/CentOS/Fedora
        echo -e "${YELLOW}Detected RHEL/CentOS/Fedora system${NC}"
        echo "Installing WebKit and GTK dependencies..."
        
        sudo yum groupinstall -y "Development Tools"
        sudo yum install -y \
            webkit2gtk3-devel \
            gtk3-devel \
            libsoup-devel \
            glib2-devel \
            gdk-pixbuf2-devel \
            cairo-devel \
            pango-devel \
            atk-devel \
            openssl-devel \
            curl \
            wget \
            file
            
    elif command -v pacman &> /dev/null; then
        # Arch Linux
        echo -e "${YELLOW}Detected Arch Linux system${NC}"
        echo "Installing WebKit and GTK dependencies..."
        
        sudo pacman -S --needed \
            webkit2gtk \
            gtk3 \
            libsoup \
            glib2 \
            gdk-pixbuf2 \
            cairo \
            pango \
            atk \
            openssl \
            curl \
            wget \
            file \
            base-devel
    else
        echo -e "${RED}Unsupported Linux distribution${NC}"
        echo "Please install the following packages manually:"
        echo "- webkit2gtk development libraries"
        echo "- gtk3 development libraries" 
        echo "- libsoup development libraries"
        echo "- build tools (gcc, make, etc.)"
        exit 1
    fi
    
elif [[ "$OSTYPE" == "darwin"* ]]; then
    # macOS
    echo -e "${YELLOW}Detected macOS system${NC}"
    echo "Installing dependencies via Homebrew..."
    
    if ! command -v brew &> /dev/null; then
        echo "Installing Homebrew..."
        /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
    fi
    
    brew install \
        gtk+3 \
        webkit2gtk \
        libsoup \
        glib \
        gdk-pixbuf \
        cairo \
        pango \
        atk
        
elif [[ "$OSTYPE" == "msys" ]] || [[ "$OSTYPE" == "cygwin" ]]; then
    # Windows
    echo -e "${YELLOW}Detected Windows system${NC}"
    echo "Windows dependencies are handled by the Tauri build process."
    echo "Ensure you have the Microsoft C++ Build Tools installed."
    
    # Check for required Windows components
    if ! command -v cl &> /dev/null; then
        echo -e "${RED}Microsoft C++ Build Tools not found${NC}"
        echo "Please install Visual Studio Build Tools or Visual Studio Community"
        echo "Download from: https://visualstudio.microsoft.com/downloads/"
        exit 1
    fi
else
    echo -e "${RED}Unsupported operating system: $OSTYPE${NC}"
    exit 1
fi

# Install Rust if not present
if ! command -v rustc &> /dev/null; then
    echo -e "${YELLOW}Installing Rust...${NC}"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source ~/.cargo/env
fi

# Install Node.js if not present
if ! command -v node &> /dev/null; then
    echo -e "${YELLOW}Installing Node.js...${NC}"
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
        sudo apt-get install -y nodejs
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        brew install node
    fi
fi

# Install Tauri CLI
echo -e "${YELLOW}Installing Tauri CLI...${NC}"
cargo install tauri-cli

echo -e "${GREEN}Dependencies installed successfully!${NC}"
echo ""
echo "You can now run:"
echo "  npm install          # Install Node.js dependencies"
echo "  npm run tauri:dev    # Start development server"
echo "  npm run tauri:build  # Build production app"
