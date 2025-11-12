# Agent Instructions for Nexus Sheets

## Commands
- **Dev**: `npm run tauri:dev` - Run app in development mode
- **Build**: `npm run build` (frontend), `npm run tauri:build` (full app)
- **Test Rust**: `cd src-tauri && cargo test` - Run all tests
- **Test single**: `cd src-tauri && cargo test <test_name>` - Run specific test

## Architecture
- **Tauri app**: Rust backend (`src-tauri/`) + React TypeScript frontend (`src/`)
- **Backend**: `data.rs` (types/storage), `commands.rs` (Tauri commands), `formula/` (formula engine), `import_export.rs` (file I/O)
- **Frontend**: `App.tsx` (main), `components/` (UI), `types.ts` (TypeScript types)
- **State**: Global `DATA_STORE` in `commands.rs` using `Lazy<Arc<Mutex<DataStore>>>`
- **Data**: Sparse storage with `BTreeMap<(row, col), Cell>`, lazy loading, virtual scrolling

## Code Style
- **Rust**: Use `serde` for serialization, `Result<T, String>` for errors, snake_case naming
- **TypeScript**: React hooks, `invoke()` for Tauri commands, snake_case for backend types
- **Imports**: Group std, external crates, internal modules; use destructuring in TS
- **Types**: Explicit types in Rust, interfaces in TS matching Rust structs exactly
- **Formatting**: Follow existing patterns - check similar files before adding features
