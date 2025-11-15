import { CellData, CellFormat, ConditionalFormatResult, ValidationConfig, Comment, Hyperlink } from '../../types';

// Core grid types optimized for performance
export interface CellInfo {
  value: string;
  formula?: string;
  isFormula: boolean;
  format?: CellFormat;
  conditionalFormat?: ConditionalFormatResult;
  validation?: ValidationConfig;
  comment?: Comment;
  hyperlink?: Hyperlink;
  locked?: boolean;
}

export interface GridCoreProps {
  sheetId: string;
  cells: Map<string, CellInfo>;
  selectedCell: { row: number; col: number } | null;
  selectedRange: { 
    startRow: number; 
    startCol: number; 
    endRow: number; 
    endCol: number; 
  } | null;
  onCellSelect: (row: number, col: number, value: string, formula?: string, isFormula?: boolean) => void;
  onCellEdit: (row: number, col: number, value: string) => void;
  scrollRef: React.RefObject<HTMLDivElement>;
  containerRef: React.RefObject<HTMLDivElement>;
  className?: string;
}

export interface GridCellProps {
  rowIndex: number;
  colIndex: number;
  cellInfo?: CellInfo;
  isSelected: boolean;
  isInRange: boolean;
  onSelect: (row: number, col: number, value: string, formula?: string, isFormula?: boolean) => void;
  onEdit: (row: number, col: number, value: string) => void;
  isScrolling: boolean;
}

export interface GridRowProps {
  virtualRow: {
    key: string;
    index: number;
    start: number;
    size: number;
  };
  columnConfig: {
    count: number;
    width: number;
    headerHeight: number;
  };
  renderCell: (rowIndex: number, colIndex: number) => React.ReactNode;
  isScrolling: boolean;
}

export interface GridHeaderProps {
  type: 'row' | 'column';
  config: {
    count: number;
    width?: number;
    height?: number;
    headerHeight?: number;
  };
  selectedRange: { 
    startRow: number; 
    startCol: number; 
    endRow: number; 
    endCol: number; 
  } | null;
  onHeaderClick: (row: number, col: number, value: string) => void;
}

export interface PerformanceMetrics {
  fps: number;
  renderTime: number;
  cellsRendered: number;
  memoryUsage: number;
}

export interface GridState {
  cells: Map<string, CellInfo>;
  selectedCell: { row: number; col: number } | null;
  selectedRange: { 
    startRow: number; 
    startCol: number; 
    endRow: number; 
    endCol: number; 
  } | null;
  editingCell: string | null;
  isDragging: boolean;
  isScrolling: boolean;
  clipboardRange: { 
    startRow: number; 
    startCol: number; 
    endRow: number; 
    endCol: number; 
    isCut: boolean; 
  } | null;
}

// Async operation types
export interface AsyncOperation {
  id: string;
  type: 'calculation' | 'import' | 'export' | 'format';
  status: 'pending' | 'running' | 'completed' | 'error';
  progress: number;
  result?: any;
  error?: string;
}

// Memory management types
export interface MemoryConfig {
  maxCellsInMemory: number;
  gcThreshold: number;
  preloadDistance: number;
  cacheStrategy: 'lru' | 'lfu' | 'adaptive';
}

// Performance optimization types
export interface RenderOptimization {
  useVirtualization: boolean;
  batchUpdates: boolean;
  deferredRendering: boolean;
  memoryThreshold: number;
  maxConcurrentOperations: number;
}
