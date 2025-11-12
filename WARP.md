# WARP.md

This file provides guidance to WARP (warp.dev) when working with code in this repository.

## Commands

### Development
- **Full app (Tauri + React)**: `npm run tauri:dev` - Runs Vite dev server (port 5173) + Tauri backend
- **Frontend only**: `npm run dev` - Vite dev server
- **Full build**: `npm run tauri:build` - Builds both React and Tauri binaries
- **Frontend build**: `npm run build` - TypeScript + Vite build only

### Testing & Quality
- **Rust tests**: `cd src-tauri && cargo test` - All tests in backend
- **Single Rust test**: `cd src-tauri && cargo test <test_name>` - Run specific test
- **TypeScript check**: `npx tsc --noEmit` - Type check frontend (tsconfig strict mode enabled)

### Workflow
- Install dependencies: `npm install` (handles both frontend and Tauri dependencies)
- After pulling or switching branches, run `npm install` to ensure Cargo.lock/package.json sync

## Architecture

### Tauri Desktop App Structure
- **Frontend**: React 18 + TypeScript in `src/` (Vite bundled)
- **Backend**: Rust in `src-tauri/` (Tauri 1.x)
- **Entry points**: 
  - Frontend: `src/App.tsx` (main React component)
  - Backend: `src-tauri/src/main.rs` (Tauri command handler setup)
- **IPC**: Frontend uses `invoke()` from `@tauri-apps/api/tauri` to call Rust commands

### Data Flow
1. React components dispatch Tauri `invoke()` commands
2. Commands defined in `src-tauri/src/commands.rs` handle requests
3. Backend modifies data in global `DATA_STORE` (Lazy<Arc<Mutex<DataStore>>> in `commands.rs`)
4. Results serialized via `serde` and returned to frontend

### Backend Modules (`src-tauri/src/`)
- **`main.rs`**: Entry point; registers all Tauri command handlers
- **`data.rs`**: `DataStore` struct with sheets, cells, formatting; sparse cell storage via `BTreeMap<(row, col), Cell>`
- **`commands.rs`**: ~120 Tauri commands exposed to frontend (CRUD, formulas, formatting, charts, etc.)
- **`formula/`**: Formula engine with parser, evaluator, dependency graph, cycle detection
- **`import_export.rs`**: File I/O for loading/saving workbooks (.xlsx, .csv)

### Formula Engine (`src-tauri/src/formula/`)
- **`parser.rs`**: Tokenizes and parses formulas to AST
- **`evaluator.rs`**: Evaluates AST against cell values; supports operators (+, -, *, /, ^, %, &, =, <>, <, >, <=, >=)
- **`dependency.rs`**: Tracks cell dependencies for recalculation; detects circular references
- **`functions.rs`**: Built-in function registry (SUM, AVERAGE, etc.)
- **`error.rs`**: Formula error types (#DIV/0!, #REF!, #VALUE!, #CIRC!, etc.)

### Frontend Components (`src/components/`)
- **`Grid.tsx`**: Main spreadsheet grid; renders using React Virtual (~120KB, complex state management)
- **`Tabs.tsx`**: Sheet tab management
- **`Toolbar.tsx`**: Formatting and tools
- **`Dialog components`**: ChartDialog, DataTableDialog, FindReplace, NameManager, etc.
- **Other utilities**: Chart, Sparkline, PrintPreview, SheetProtection

### Frontend Types (`src/types.ts`)
- Defines interfaces matching Rust structs: `SheetMetadata`, `CellData`, `CellFormat`, `PageSetup`, `PivotTable`, etc.
- Uses discriminated unions for nested types (e.g., `PageSize`, `NumberFormat`, `PivotFieldType`)

## Code Style & Patterns

### Rust Backend
- **Error handling**: `Result<T, String>` for fallible operations
- **Serialization**: All command parameters/returns use `serde` with JSON
- **Naming**: snake_case for functions and variables
- **Concurrency**: `Lazy<Arc<Mutex<DataStore>>>` for thread-safe global state access
- **Testing**: Tests marked with `#[cfg(test)]` in module files or separate `test_*.rs` files

### TypeScript Frontend
- **Imports**: Group in order: React, external crates, Tauri, internal components, utils
- **Hooks**: Use `useState`, `useEffect`, `useCallback` patterns; avoid prop drilling
- **Tauri commands**: Always `await invoke<ReturnType>("command_name", { params })`
- **Types**: Strict mode enabled; import interfaces from `types.ts`
- **Events**: Use Tauri's `listen()` for event subscriptions; cleanup in effect return

## Key Implementation Details

### Cell Updates
- `update_cell(sheet_id, row, col, value)` → updates `DATA_STORE`, invalidates dependent cells, triggers recalc
- Frontend re-renders only affected rows via virtual scrolling

### Formula Recalculation
- Parser tokenizes formula string
- Evaluator builds AST and walks it with cell lookup
- Dependency graph tracks which cells changed
- Topological sort determines recalc order

### Sheet Operations
- Sheets stored as `BTreeMap<String, Sheet>` in DataStore
- Each sheet has `BTreeMap<(u32, u32), Cell>` for sparse storage
- Row/col insertion/deletion updates all dependent formula cell references

### File I/O
- `import_export.rs` handles .xlsx (via `calamine`/`rust_xlsxwriter`) and .csv parsing
- Workbooks serialized to JSON for state persistence

## Testing Strategy
- **Backend**: Unit tests in `formula/test_*.rs` for formula parsing, evaluation, dependency resolution
- **Tauri commands**: Integration tests require running full app (use `npm run tauri:dev`)
- **Frontend**: No formal test suite configured; manual testing via dev mode

## Performance Considerations
- **Virtual scrolling**: Grid.tsx uses React Virtual; only ~20 rows rendered at a time
- **Sparse storage**: Empty cells not stored; saves memory for large sheets
- **Lazy loading**: Sheet tabs don't load data until activated
- **Formula caching**: Dependency graph avoids recalculating unchanged dependencies
