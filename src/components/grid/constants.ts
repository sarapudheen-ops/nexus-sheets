import { MemoryConfig, RenderOptimization } from './types';

// Grid layout constants optimized for performance
export const GRID_CONSTANTS = {
  // Basic dimensions
  TOTAL_ROWS: 1048576, // Excel limit
  TOTAL_COLS: 16384,   // Excel limit (XFD)
  ROW_HEIGHT: 22,
  COLUMN_WIDTH: 88,
  HEADER_HEIGHT: 24,
  ROW_HEADER_WIDTH: 40,
  
  // Performance thresholds
  LARGE_DATASET_THRESHOLD: 100000, // cells
  VIRTUAL_OVERSCAN: 5,
  RENDER_BATCH_SIZE: 50,
  MAX_CONCURRENT_OPERATIONS: 3,
  
  // Memory management
  MAX_CELLS_IN_MEMORY: 50000,
  GC_THRESHOLD: 0.8, // 80% memory usage
  CACHE_PRELOAD_DISTANCE: 100, // rows/cols to preload
  
  // Scrolling optimization
  SCROLL_DEBOUNCE_MS: 16, // ~60fps
  SMOOTH_SCROLL_THRESHOLD: 1000, // rows
  
  // Formula calculation
  MAX_FORMULA_DEPTH: 100,
  CALCULATION_TIMEOUT_MS: 5000,
  ASYNC_CALCULATION_THRESHOLD: 1000, // cells
  
  // UI responsiveness
  FRAME_BUDGET_MS: 16, // 60fps budget
  IDLE_CALLBACK_TIMEOUT: 50,
  INTERACTION_PRIORITY_MS: 100,
} as const;

// Memory configuration for different dataset sizes
export const MEMORY_CONFIGS: Record<string, MemoryConfig> = {
  small: {
    maxCellsInMemory: 10000,
    gcThreshold: 0.7,
    preloadDistance: 50,
    cacheStrategy: 'lru'
  },
  medium: {
    maxCellsInMemory: 25000,
    gcThreshold: 0.75,
    preloadDistance: 100,
    cacheStrategy: 'lfu'
  },
  large: {
    maxCellsInMemory: 50000,
    gcThreshold: 0.8,
    preloadDistance: 200,
    cacheStrategy: 'adaptive'
  },
  xlarge: {
    maxCellsInMemory: 100000,
    gcThreshold: 0.85,
    preloadDistance: 500,
    cacheStrategy: 'adaptive'
  }
};

// Render optimization settings
export const RENDER_OPTIMIZATIONS: Record<string, RenderOptimization> = {
  performance: {
    useVirtualization: true,
    batchUpdates: true,
    deferredRendering: true,
    memoryThreshold: 0.8,
    maxConcurrentOperations: 2
  },
  balanced: {
    useVirtualization: true,
    batchUpdates: true,
    deferredRendering: false,
    memoryThreshold: 0.7,
    maxConcurrentOperations: 3
  },
  quality: {
    useVirtualization: false,
    batchUpdates: false,
    deferredRendering: false,
    memoryThreshold: 0.6,
    maxConcurrentOperations: 5
  }
};

// CSS class names for performance optimization
export const CSS_CLASSES = {
  GRID_CONTAINER: 'grid-container',
  GRID_CORE: 'grid-core',
  GRID_CELL: 'grid-cell',
  GRID_ROW: 'grid-row',
  GRID_HEADER: 'grid-header',
  VIRTUAL_ITEM: 'virtual-item',
  SCROLLING: 'is-scrolling',
  SELECTED: 'is-selected',
  IN_RANGE: 'in-range',
  EDITING: 'is-editing',
  LOADING: 'is-loading'
} as const;

// Performance monitoring thresholds
export const PERFORMANCE_THRESHOLDS = {
  FPS_WARNING: 45,
  FPS_CRITICAL: 30,
  RENDER_TIME_WARNING: 16, // ms
  RENDER_TIME_CRITICAL: 33, // ms
  MEMORY_WARNING: 0.8, // 80% of available
  MEMORY_CRITICAL: 0.9 // 90% of available
} as const;
