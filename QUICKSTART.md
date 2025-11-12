# Quick Start Guide

## Prerequisites Check

Make sure you have these installed:

```bash
# Check Node.js (need v18+)
node --version

# Check Rust
rustc --version

# Check Cargo
cargo --version
```

If you don't have Rust, install it:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Run the App

```bash
# 1. Install JavaScript dependencies
npm install

# 2. Run in development mode (this will take a few minutes the first time)
npm run tauri:dev
```

That's it! The app will compile and launch automatically.

## What You'll See

- A dark-themed spreadsheet interface
- Tab bar at the top (click + to add sheets)
- Virtual grid that can handle thousands of rows
- Click any cell to edit, press Enter to save

## Next Steps

1. Try creating multiple tabs (click the + button)
2. Edit cells and see instant updates
3. Right-click a tab to delete it
4. Test with large amounts of data

## Build for Production

```bash
npm run tauri:build
```

The compiled app will be in `src-tauri/target/release/bundle/`
