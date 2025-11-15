#!/bin/bash

# Cross-platform dependency setup script for Nexus Sheets
# Handles system dependencies for Linux, macOS, and Windows (via WSL)

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Logging functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Detect operating system
detect_os() {
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        if command -v apt-get &> /dev/null; then
            OS="ubuntu"
        elif command -v yum &> /dev/null; then
            OS="rhel"
        elif command -v pacman &> /dev/null; then
            OS="arch"
        else
            OS="linux"
        fi
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        OS="macos"
    elif [[ "$OSTYPE" == "msys" ]] || [[ "$OSTYPE" == "cygwin" ]]; then
        OS="windows"
    else
        OS="unknown"
    fi
    
    log_info "Detected OS: $OS"
}

# Install dependencies for Ubuntu/Debian
install_ubuntu_deps() {
    log_info "Installing dependencies for Ubuntu/Debian..."
    
    # Update package list
    sudo apt-get update
    
    # Install required system libraries
    sudo apt-get install -y \
        libwebkit2gtk-4.0-dev \
        libjavascriptcoregtk-4.0-dev \
        libgtk-3-dev \
        libglib2.0-dev \
        libgdk-pixbuf2.0-dev \
        libcairo2-dev \
        libpango1.0-dev \
        libatk1.0-dev \
        libsoup2.4-dev \
        libssl-dev \
        pkg-config \
        build-essential \
        curl \
        wget \
        file \
        libxdo-dev \
        libayatana-appindicator3-dev \
        librsvg2-dev
    
    log_success "Ubuntu/Debian dependencies installed successfully"
}

# Install dependencies for RHEL/CentOS/Fedora
install_rhel_deps() {
    log_info "Installing dependencies for RHEL/CentOS/Fedora..."
    
    # Detect package manager
    if command -v dnf &> /dev/null; then
        PKG_MGR="dnf"
    else
        PKG_MGR="yum"
    fi
    
    # Install required system libraries
    sudo $PKG_MGR install -y \
        webkit2gtk3-devel \
        gtk3-devel \
        glib2-devel \
        gdk-pixbuf2-devel \
        cairo-devel \
        pango-devel \
        atk-devel \
        libsoup-devel \
        openssl-devel \
        pkgconfig \
        gcc \
        gcc-c++ \
        make \
        curl \
        wget \
        file \
        libappindicator-gtk3-devel \
        librsvg2-devel
    
    log_success "RHEL/CentOS/Fedora dependencies installed successfully"
}

# Install dependencies for Arch Linux
install_arch_deps() {
    log_info "Installing dependencies for Arch Linux..."
    
    # Update package database
    sudo pacman -Sy
    
    # Install required system libraries
    sudo pacman -S --noconfirm \
        webkit2gtk \
        gtk3 \
        glib2 \
        gdk-pixbuf2 \
        cairo \
        pango \
        atk \
        libsoup \
        openssl \
        pkgconf \
        base-devel \
        curl \
        wget \
        file \
        xdotool \
        libappindicator-gtk3 \
        librsvg
    
    log_success "Arch Linux dependencies installed successfully"
}

# Install dependencies for macOS
install_macos_deps() {
    log_info "Installing dependencies for macOS..."
    
    # Check if Homebrew is installed
    if ! command -v brew &> /dev/null; then
        log_info "Installing Homebrew..."
        /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
    fi
    
    # Install required dependencies
    brew install \
        webkit2gtk \
        gtk+3 \
        glib \
        gdk-pixbuf \
        cairo \
        pango \
        atk \
        libsoup \
        openssl \
        pkg-config \
        curl \
        wget
    
    log_success "macOS dependencies installed successfully"
}

# Install dependencies for Windows (WSL)
install_windows_deps() {
    log_info "Installing dependencies for Windows (WSL)..."
    
    # Check if running in WSL
    if ! grep -q Microsoft /proc/version 2>/dev/null; then
        log_error "This script should be run in WSL (Windows Subsystem for Linux)"
        exit 1
    fi
    
    # Install Ubuntu dependencies (WSL typically uses Ubuntu)
    install_ubuntu_deps
    
    log_warning "For native Windows development, please install:"
    log_warning "1. Visual Studio Build Tools"
    log_warning "2. WebView2 Runtime"
    log_warning "3. Windows SDK"
}

# Install Rust if not present
install_rust() {
    if ! command -v rustc &> /dev/null; then
        log_info "Installing Rust..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        source ~/.cargo/env
        log_success "Rust installed successfully"
    else
        log_info "Rust is already installed"
        rustc --version
    fi
}

# Install Node.js if not present
install_nodejs() {
    if ! command -v node &> /dev/null; then
        log_info "Installing Node.js..."
        
        # Install Node Version Manager (nvm)
        curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
        source ~/.bashrc
        
        # Install latest LTS Node.js
        nvm install --lts
        nvm use --lts
        
        log_success "Node.js installed successfully"
    else
        log_info "Node.js is already installed"
        node --version
        npm --version
    fi
}

# Install Tauri CLI
install_tauri_cli() {
    log_info "Installing Tauri CLI..."
    
    # Install via cargo
    cargo install tauri-cli
    
    # Also install via npm for convenience
    npm install -g @tauri-apps/cli
    
    log_success "Tauri CLI installed successfully"
}

# Verify installation
verify_installation() {
    log_info "Verifying installation..."
    
    local errors=0
    
    # Check Rust
    if ! command -v rustc &> /dev/null; then
        log_error "Rust is not installed"
        errors=$((errors + 1))
    else
        log_success "Rust: $(rustc --version)"
    fi
    
    # Check Node.js
    if ! command -v node &> /dev/null; then
        log_error "Node.js is not installed"
        errors=$((errors + 1))
    else
        log_success "Node.js: $(node --version)"
    fi
    
    # Check npm
    if ! command -v npm &> /dev/null; then
        log_error "npm is not installed"
        errors=$((errors + 1))
    else
        log_success "npm: $(npm --version)"
    fi
    
    # Check Tauri CLI
    if ! command -v tauri &> /dev/null; then
        log_warning "Tauri CLI is not in PATH (try 'cargo tauri' instead)"
    else
        log_success "Tauri CLI: $(tauri --version)"
    fi
    
    # Check system libraries (Linux only)
    if [[ "$OS" == "ubuntu" ]] || [[ "$OS" == "rhel" ]] || [[ "$OS" == "arch" ]] || [[ "$OS" == "linux" ]]; then
        if ! pkg-config --exists webkit2gtk-4.0; then
            log_error "webkit2gtk-4.0 not found"
            errors=$((errors + 1))
        else
            log_success "webkit2gtk-4.0: $(pkg-config --modversion webkit2gtk-4.0)"
        fi
        
        if ! pkg-config --exists gtk+-3.0; then
            log_error "gtk+-3.0 not found"
            errors=$((errors + 1))
        else
            log_success "gtk+-3.0: $(pkg-config --modversion gtk+-3.0)"
        fi
    fi
    
    if [ $errors -eq 0 ]; then
        log_success "All dependencies are properly installed!"
        return 0
    else
        log_error "$errors error(s) found. Please fix the issues above."
        return 1
    fi
}

# Create desktop entry (Linux only)
create_desktop_entry() {
    if [[ "$OS" == "ubuntu" ]] || [[ "$OS" == "rhel" ]] || [[ "$OS" == "arch" ]] || [[ "$OS" == "linux" ]]; then
        log_info "Creating desktop entry..."
        
        cat > ~/.local/share/applications/nexus-sheets.desktop << EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=Nexus Sheets
Comment=Professional spreadsheet application
Exec=/usr/local/bin/nexus-sheets
Icon=nexus-sheets
Terminal=false
Categories=Office;Spreadsheet;
MimeType=application/vnd.ms-excel;application/vnd.openxmlformats-officedocument.spreadsheetml.sheet;text/csv;
EOF
        
        log_success "Desktop entry created"
    fi
}

# Main installation function
main() {
    log_info "Starting Nexus Sheets dependency installation..."
    
    # Detect operating system
    detect_os
    
    # Install system dependencies based on OS
    case $OS in
        ubuntu)
            install_ubuntu_deps
            ;;
        rhel)
            install_rhel_deps
            ;;
        arch)
            install_arch_deps
            ;;
        macos)
            install_macos_deps
            ;;
        windows)
            install_windows_deps
            ;;
        *)
            log_error "Unsupported operating system: $OSTYPE"
            log_info "Please install the following dependencies manually:"
            log_info "- Rust (https://rustup.rs/)"
            log_info "- Node.js (https://nodejs.org/)"
            log_info "- WebKit2GTK development libraries"
            log_info "- GTK3 development libraries"
            exit 1
            ;;
    esac
    
    # Install Rust
    install_rust
    
    # Install Node.js
    install_nodejs
    
    # Install Tauri CLI
    install_tauri_cli
    
    # Create desktop entry (Linux only)
    create_desktop_entry
    
    # Verify installation
    if verify_installation; then
        log_success "Setup completed successfully!"
        log_info "You can now run 'npm run tauri:dev' to start development"
        log_info "Or 'npm run tauri:build' to create a production build"
    else
        log_error "Setup completed with errors. Please fix the issues above."
        exit 1
    fi
}

# Show help
show_help() {
    echo "Nexus Sheets Dependency Setup Script"
    echo ""
    echo "Usage: $0 [OPTIONS]"
    echo ""
    echo "Options:"
    echo "  -h, --help     Show this help message"
    echo "  -v, --verify   Only verify existing installation"
    echo "  --skip-rust    Skip Rust installation"
    echo "  --skip-node    Skip Node.js installation"
    echo ""
    echo "Supported platforms:"
    echo "  - Ubuntu/Debian (apt)"
    echo "  - RHEL/CentOS/Fedora (yum/dnf)"
    echo "  - Arch Linux (pacman)"
    echo "  - macOS (homebrew)"
    echo "  - Windows (WSL)"
}

# Parse command line arguments
SKIP_RUST=false
SKIP_NODE=false
VERIFY_ONLY=false

while [[ $# -gt 0 ]]; do
    case $1 in
        -h|--help)
            show_help
            exit 0
            ;;
        -v|--verify)
            VERIFY_ONLY=true
            shift
            ;;
        --skip-rust)
            SKIP_RUST=true
            shift
            ;;
        --skip-node)
            SKIP_NODE=true
            shift
            ;;
        *)
            log_error "Unknown option: $1"
            show_help
            exit 1
            ;;
    esac
done

# Run main function or verify only
if [ "$VERIFY_ONLY" = true ]; then
    detect_os
    verify_installation
else
    main
fi
