# Project Structure

## Root Layout
```
├── src/                    # React frontend
├── src-tauri/              # Rust backend
├── package.json            # Frontend dependencies and scripts
├── vite.config.ts          # Vite configuration
├── tsconfig.json           # TypeScript configuration
└── index.html              # Entry HTML file
```

## Frontend Structure (`src/`)
```
src/
├── main.tsx                # React entry point
├── App.tsx                 # Root component (manages sheets and tabs)
├── types.ts                # Shared TypeScript type definitions
├── styles.css              # Global styles
└── components/
    ├── Grid.tsx            # Virtual grid component (cell rendering)
    └── Tabs.tsx            # Tab bar component (sheet navigation)
```

### Frontend Conventions
- Components use functional components with hooks
- Tauri commands invoked via `invoke()` from `@tauri-apps/api/tauri`
- Types defined centrally in `types.ts` and shared with backend via Serde
- Virtual scrolling implemented in Grid component using `@tanstack/react-virtual`

## Backend Structure (`src-tauri/`)
```
src-tauri/
├── Cargo.toml              # Rust dependencies
├── tauri.conf.json         # Tauri app configuration
├── build.rs                # Build script
└── src/
    ├── main.rs             # Entry point (registers Tauri commands)
    ├── data.rs             # Data structures (Sheet, DataStore)
    ├── commands.rs         # Tauri command handlers
    └── formula/            # Formula engine (if present)
        ├── mod.rs          # Module exports
        ├── parser.rs       # Formula parsing
        ├── evaluator.rs    # Formula evaluation
        └── error.rs        # Error types
```

### Backend Conventions
- Commands exposed via `#[tauri::command]` macro
- Global state managed with `lazy_static!` and `Mutex`
- Data structures use `Serialize` and `Deserialize` from Serde
- Sparse storage: `HashMap<(row, col), value>` for cells
- Error handling: `Result<T, String>` for command return types
- Module organization: separate concerns (data, commands, domain logic)

## Key Files
- `src/App.tsx`: Main app logic, sheet management, active sheet state
- `src/components/Grid.tsx`: Virtual grid rendering, cell editing, data loading
- `src-tauri/src/data.rs`: Core data structures (Sheet, DataStore)
- `src-tauri/src/commands.rs`: Backend API exposed to frontend
- `src-tauri/src/main.rs`: Tauri app initialization and command registration
