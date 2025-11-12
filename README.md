# Spreadsheet App

A high-performance spreadsheet application built with Tauri, Rust, and React.

## Features

- ✨ Modern, non-Excel-like UI
- 🚀 Handles hundreds of tabs with thousands of rows
- ⚡ Virtual scrolling for optimal performance
- 💾 Efficient data storage with Rust backend
- 🎨 Dark theme interface

## Architecture

- **Backend**: Rust (Tauri) - handles data management, storage, and heavy operations
- **Frontend**: React + TypeScript - UI rendering with virtual scrolling
- **Data Strategy**: Lazy loading, sparse storage, virtualized rendering

## Prerequisites

- Node.js (v18+)
- Rust (latest stable)
- npm or yarn

## Installation

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri:dev

# Build for production
npm run tauri:build
```

## Development

The app uses:
- Tauri for native desktop functionality
- React Virtual for efficient grid rendering
- Sparse HashMap for memory-efficient cell storage
- Lazy loading for tab data

## Project Structure

```
├── src/                  # React frontend
│   ├── components/       # UI components
│   ├── types.ts         # TypeScript types
│   └── App.tsx          # Main app component
├── src-tauri/           # Rust backend
│   ├── src/
│   │   ├── main.rs      # Entry point
│   │   ├── data.rs      # Data structures
│   │   └── commands.rs  # Tauri commands
│   └── Cargo.toml
└── package.json
```

## Usage

- Click tabs to switch between sheets
- Right-click a tab to delete it (must have at least one sheet)
- Click + to add a new sheet
- Click any cell to edit
- Press Enter to save cell changes

## Performance

- Handles 100+ tabs
- 1000+ rows per sheet
- Only loads visible data
- Sparse storage (empty cells use no memory)
- Virtual scrolling (renders ~20 rows at a time)
# nexus-sheets
# nexus-sheets
