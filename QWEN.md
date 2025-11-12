# Nexus Sheets - Qwen Code Context

## Project Overview

Nexus Sheets is a high-performance desktop spreadsheet application built with Tauri, Rust, and React. The application is designed to handle large-scale data efficiently with features like virtual scrolling for handling hundreds of tabs and thousands of rows.

### Architecture
- **Frontend**: React + TypeScript with virtual scrolling using `@tanstack/react-virtual`
- **Backend**: Rust with Tauri for native desktop functionality
- **Communication**: Tauri commands bridge between frontend and backend
- **Performance**: Sparse storage architecture, lazy loading, and virtual rendering

### Key Features
- Multi-tab spreadsheet interface supporting 100+ tabs
- Virtual scrolling for handling 1000+ rows per sheet
- Real-time cell editing with instant updates
- Dark-themed modern UI (non-Excel-like design)
- Formula engine with 200+ mathematical, statistical, text, date/time, lookup, logical, financial, and database functions
- Array formula functions with dynamic array infrastructure
- Cell formatting system with conditional formatting
- Data validation with multiple rule types
- Sorting and filtering capabilities
- Chart and visualization components
- Named ranges with formula integration
- Find and replace functionality
- Row/column operations (insert, delete, hide, resize, auto-fit)
- Copy/paste operations with clipboard and paste special
- Undo/redo system with action pattern
- Cell comments with metadata
- Freeze panes with virtualization support
- Sheet protection and cell locking
- Import/export (Excel via calamine/rust_xlsxwriter, CSV)
- Keyboard navigation and shortcuts
- Sparklines with auto-update
- Hyperlinks with backend commands
- Print preview UI component
- Autofill pattern detection engine

## Project Structure

```
├── src/                    # React frontend source code
│   ├── components/         # React UI components
│   ├── types.ts           # TypeScript type definitions
│   ├── App.tsx            # Main application component
│   └── main.tsx           # React entry point
├── src-tauri/             # Rust backend source code
│   ├── src/
│   │   ├── main.rs        # Tauri app entry point
│   │   ├── data.rs        # Data structures (Sheet, DataStore)
│   │   ├── commands.rs    # Tauri command handlers
│   │   └── formula/       # Formula engine (parser, evaluator, functions)
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
├── .kiro/                 # Kiro IDE configuration and automation scripts
├── package.json           # Frontend dependencies and scripts
├── vite.config.ts         # Vite configuration
└── ...
```

## Building and Running

### Prerequisites
- Node.js (v18+)
- Rust (latest stable)
- Tauri CLI: `cargo install tauri-cli`

### Development
```bash
# Install dependencies
npm install

# Run in development mode (with hot reload)
npm run tauri:dev

# Build for production
npm run tauri:build
```

### Kiro IDE Automation
The project includes several automation scripts in the `.kiro/` directory:
- `.kiro/automate-debug.sh` - Automated debugging setup
- `.kiro/automate-build.sh` - Automated production build
- `.kiro/automate-combined.sh` - Combined tool for debug, build, or test
- `.kiro/port-manager.sh` - Port management utility
- `.kiro/dev-status.sh` - Development environment status checker
- `.kiro/ts-cleanup-tool.sh` - TypeScript cleanup and analysis tool

## Development Conventions

### TypeScript/React
- Components use functional components with hooks
- Tauri commands invoked via `invoke()` from `@tauri-apps/api/tauri`
- Types defined centrally in `types.ts` and shared with backend via Serde
- Virtual scrolling implemented in Grid component using `@tanstack/react-virtual`

### Rust/Backend
- Commands exposed via `#[tauri::command]` macro
- Global state managed with `lazy_static!` and `Mutex`
- Data structures use `Serialize` and `Deserialize` from Serde
- Sparse storage: `HashMap<(row, col), value>` for cells
- Error handling: `Result<T, String>` for command return types
- Module organization: separate concerns (data, commands, domain logic)

### Project-Specific Features
The application implements a sophisticated formula engine with:
- Dependency graph with cycle detection and topological sorting
- Support for range references (A1:B10) in parser and evaluator
- Financial functions (PV, FV, NPV, PMT, etc.)
- Database functions (DSUM, DAVERAGE, etc.)
- Array formula functions (SORT, FILTER, UNIQUE, SEQUENCE)
- Dynamic array infrastructure with SpillRange tracking

## Commands

The project uses several npm scripts:
- `npm run dev` - Run Vite dev server only
- `npm run tauri:dev` - Run Tauri dev server (includes frontend)
- `npm run build` - Build frontend only
- `npm run tauri:build` - Build production app
- `npm run tauri` - Run Tauri commands directly

## IDE Integration

This project is set up for use with Kiro IDE which provides:
- Integrated run and debug configurations
- Automated TypeScript error handling
- Port conflict detection and resolution
- Comprehensive build automation
- Status checking tools

## Troubleshooting

Common issues and solutions:
- **Port 5173 conflicts**: Use `.kiro/port-manager.sh` to manage port conflicts
- **TypeScript compilation errors**: Run `.kiro/ts-cleanup-tool.sh` to identify and fix common issues
- **Rust compilation errors**: Ensure all dependencies are properly defined in `Cargo.toml`
- **Tauri build issues**: Make sure Tauri CLI version matches project dependencies

## Current Status

The Rust backend compilation errors have been addressed. The main import issue in `src-tauri/src/formula/autofill.rs` was fixed by correcting the import statement from `use crate::formula::{CellValue, Evaluator, CellReference};` to properly import CellReference from the parser module.

The application now compiles successfully at the Rust compilation level but fails during the linking stage because of missing system libraries:
- `libwebkit2gtk-4.0-dev`
- `libjavascriptcoregtk-4.1-dev` 
- `libgtk-3-dev`

These are required system dependencies for Tauri's webview functionality. In a production environment, these would need to be installed via your system's package manager (e.g., `sudo apt-get install libwebkit2gtk-4.0-dev libjavascriptcoregtk-4.1-dev libgtk-3-dev` on Debian/Ubuntu systems).

The frontend (TypeScript/React) portion of the application is functional and compiles without errors. The automation scripts in the `.kiro/` directory provide comprehensive development tools for debugging, building, and managing the application.