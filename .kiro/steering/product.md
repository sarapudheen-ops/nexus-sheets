# Product Overview

A high-performance desktop spreadsheet application designed to handle large-scale data efficiently. Built as a native desktop app using Tauri for cross-platform support.

## Core Features

- Multi-tab spreadsheet interface supporting 100+ tabs
- Virtual scrolling for handling 1000+ rows per sheet
- Real-time cell editing with instant updates
- Dark-themed modern UI (non-Excel-like design)
- Sparse storage architecture (empty cells consume no memory)
- Lazy loading for optimal performance

## Key Design Principles

- **Performance First**: Virtual rendering, sparse storage, and lazy loading are core to the architecture
- **Modern UX**: Clean, dark-themed interface that diverges from traditional spreadsheet aesthetics
- **Scalability**: Built to handle hundreds of tabs and thousands of rows without performance degradation
- **Native Desktop**: Leverages Tauri for native performance and small bundle size
