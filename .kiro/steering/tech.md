# Tech Stack

## Frontend
- **React 18** with TypeScript
- **Vite** for build tooling and dev server
- **@tanstack/react-virtual** for virtual scrolling
- **@tauri-apps/api** for backend communication

## Backend
- **Rust** (2021 edition)
- **Tauri 1.7** for native desktop framework
- **Serde** for serialization
- **Tokio** for async runtime
- **lazy_static** for global state management

## Build System
- Frontend: Vite with React plugin
- Backend: Cargo (Rust package manager)
- Integration: Tauri CLI orchestrates both

## Common Commands

```bash
# Development
npm run tauri:dev          # Run app in dev mode (hot reload enabled)
npm run dev                # Run Vite dev server only (frontend)

# Building
npm run tauri:build        # Build production app (output in src-tauri/target/release/bundle/)
npm run build              # Build frontend only (TypeScript + Vite)

# Dependencies
npm install                # Install frontend dependencies
cargo build                # Build Rust backend (run from src-tauri/)

# Type Checking
tsc --noEmit              # Check TypeScript types without emitting files
```

## TypeScript Configuration
- Target: ES2020
- Strict mode enabled
- Module resolution: bundler
- JSX: react-jsx
- Unused locals/parameters warnings enabled

## Architecture Patterns
- **Frontend-Backend Communication**: Tauri invoke commands (async)
- **State Management**: React hooks (useState, useEffect) + Rust Mutex for backend
- **Data Storage**: In-memory HashMap with sparse cell storage
- **Virtual Rendering**: TanStack Virtual for row virtualization
- **Lazy Loading**: Data fetched only for visible rows
