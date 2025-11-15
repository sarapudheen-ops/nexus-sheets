# Multi-stage Dockerfile for Nexus Sheets
# This eliminates system dependency issues by containerizing the build environment

# Stage 1: Build environment with all dependencies
FROM ubuntu:22.04 as builder

# Avoid interactive prompts during package installation
ENV DEBIAN_FRONTEND=noninteractive

# Install system dependencies
RUN apt-get update && apt-get install -y \
    curl \
    wget \
    build-essential \
    libwebkit2gtk-4.0-dev \
    libjavascriptcoregtk-4.1-dev \
    libgtk-3-dev \
    libsoup2.4-dev \
    libglib2.0-dev \
    libgdk-pixbuf2.0-dev \
    libcairo2-dev \
    libpango1.0-dev \
    libatk1.0-dev \
    libssl-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    file \
    && rm -rf /var/lib/apt/lists/*

# Install Node.js 18
RUN curl -fsSL https://deb.nodesource.com/setup_18.x | bash - \
    && apt-get install -y nodejs

# Install Rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

# Install Tauri CLI
RUN cargo install tauri-cli

# Set working directory
WORKDIR /app

# Copy package files
COPY package*.json ./
COPY tauri.conf.json ./

# Install Node.js dependencies
RUN npm ci

# Copy source code
COPY src/ ./src/
COPY src-tauri/ ./src-tauri/
COPY index.html ./
COPY vite.config.ts ./
COPY tsconfig*.json ./

# Build the application
RUN npm run build
RUN npm run tauri:build

# Stage 2: Runtime environment (minimal)
FROM ubuntu:22.04 as runtime

# Install minimal runtime dependencies
RUN apt-get update && apt-get install -y \
    libwebkit2gtk-4.0-37 \
    libgtk-3-0 \
    libjavascriptcoregtk-4.0-18 \
    libsoup2.4-1 \
    libglib2.0-0 \
    libgdk-pixbuf2.0-0 \
    libcairo2 \
    libpango-1.0-0 \
    libatk1.0-0 \
    && rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -m -s /bin/bash appuser

# Copy built application
COPY --from=builder /app/src-tauri/target/release/nexus-sheets /usr/local/bin/
COPY --from=builder /app/src-tauri/target/release/bundle/ /opt/nexus-sheets/

# Set permissions
RUN chown -R appuser:appuser /opt/nexus-sheets/
USER appuser

# Expose port for web version (if needed)
EXPOSE 8080

# Default command
CMD ["nexus-sheets"]
