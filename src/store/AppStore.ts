import React from 'react';
import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import { invoke } from '@tauri-apps/api/core';
import { CellData, CellFormat, SheetMetadata } from '../types';

// Centralized application state management
interface AppState {
  // Sheet management
  sheets: SheetMetadata[];
  activeSheetId: string | null;
  
  // Cell data and selection
  cells: Map<string, CellInfo>;
  selectedCell: CellSelection | null;
  selectedRange: RangeSelection | null;
  editingCell: string | null;
  
  // UI state
  isLoading: boolean;
  error: string | null;
  showFormulaBar: boolean;
  showStatusBar: boolean;
  zoomLevel: number;
  
  // Performance and caching
  cacheStats: CacheStatistics;
  performanceMetrics: PerformanceMetrics;
  
  // Viewport and scrolling
  viewport: ViewportState;
  scrollState: ScrollState;
  
  // Actions
  actions: AppActions;
}

interface CellInfo {
  value: string;
  formula?: string;
  isFormula: boolean;
  format?: CellFormat;
  lastModified: number;
  isDirty: boolean;
}

interface CellSelection {
  row: number;
  col: number;
  sheetId: string;
}

interface RangeSelection {
  startRow: number;
  startCol: number;
  endRow: number;
  endCol: number;
  sheetId: string;
}

interface ViewportState {
  startRow: number;
  endRow: number;
  startCol: number;
  endCol: number;
  visibleRows: number;
  visibleCols: number;
}

interface ScrollState {
  scrollTop: number;
  scrollLeft: number;
  isScrolling: boolean;
  lastScrollTime: number;
}

interface CacheStatistics {
  hitRate: number;
  totalRequests: number;
  cacheSize: number;
  memoryUsage: number;
}

interface PerformanceMetrics {
  renderTime: number;
  dataLoadTime: number;
  formulaEvalTime: number;
  totalCells: number;
}

interface AppActions {
  // Sheet operations
  loadSheets: () => Promise<void>;
  createSheet: (name: string) => Promise<void>;
  deleteSheet: (sheetId: string) => Promise<void>;
  setActiveSheet: (sheetId: string) => void;
  
  // Cell operations
  loadCellData: (sheetId: string, startRow: number, endRow: number, startCol?: number, endCol?: number) => Promise<void>;
  updateCell: (sheetId: string, row: number, col: number, value: string) => Promise<void>;
  getCellValue: (sheetId: string, row: number, col: number) => string;
  
  // Selection operations
  selectCell: (row: number, col: number, sheetId?: string) => void;
  selectRange: (startRow: number, startCol: number, endRow: number, endCol: number, sheetId?: string) => void;
  clearSelection: () => void;
  
  // Editing operations
  startEditing: (row: number, col: number) => void;
  stopEditing: (save?: boolean) => Promise<void>;
  
  // UI operations
  setZoomLevel: (level: number) => void;
  toggleFormulaBar: () => void;
  toggleStatusBar: () => void;
  setError: (error: string | null) => void;
  
  // Viewport operations
  updateViewport: (viewport: Partial<ViewportState>) => void;
  updateScrollState: (scrollState: Partial<ScrollState>) => void;
  
  // Performance operations
  updateCacheStats: (stats: Partial<CacheStatistics>) => void;
  updatePerformanceMetrics: (metrics: Partial<PerformanceMetrics>) => void;
  
  // Utility operations
  clearCache: () => void;
  optimizeMemory: () => void;
}

// Create the store with middleware for better debugging and performance
export const useAppStore = create<AppState>()(
  subscribeWithSelector((set, get) => ({
    // Initial state
    sheets: [],
    activeSheetId: null,
    cells: new Map(),
    selectedCell: null,
    selectedRange: null,
    editingCell: null,
    isLoading: false,
    error: null,
    showFormulaBar: true,
    showStatusBar: true,
    zoomLevel: 100,
    cacheStats: {
      hitRate: 0,
      totalRequests: 0,
      cacheSize: 0,
      memoryUsage: 0,
    },
    performanceMetrics: {
      renderTime: 0,
      dataLoadTime: 0,
      formulaEvalTime: 0,
      totalCells: 0,
    },
    viewport: {
      startRow: 0,
      endRow: 50,
      startCol: 0,
      endCol: 20,
      visibleRows: 50,
      visibleCols: 20,
    },
    scrollState: {
      scrollTop: 0,
      scrollLeft: 0,
      isScrolling: false,
      lastScrollTime: 0,
    },

    // Actions
    actions: {
      // Sheet operations
      loadSheets: async () => {
        set({ isLoading: true, error: null });
        try {
          const sheets = await invoke<SheetMetadata[]>('get_all_sheets');
          set({ sheets, isLoading: false });
          
          // Set active sheet if none selected
          if (!get().activeSheetId && sheets.length > 0) {
            set({ activeSheetId: sheets[0].id });
          }
        } catch (error) {
          set({ error: error as string, isLoading: false });
        }
      },

      createSheet: async (name: string) => {
        set({ isLoading: true, error: null });
        try {
          const newSheet = await invoke<SheetMetadata>('create_sheet', { name });
          set(state => ({
            sheets: [...state.sheets, newSheet],
            activeSheetId: newSheet.id,
            isLoading: false,
          }));
        } catch (error) {
          set({ error: error as string, isLoading: false });
        }
      },

      deleteSheet: async (sheetId: string) => {
        set({ isLoading: true, error: null });
        try {
          await invoke('delete_sheet', { sheetId });
          set(state => {
            const newSheets = state.sheets.filter(s => s.id !== sheetId);
            const newActiveSheetId = state.activeSheetId === sheetId 
              ? (newSheets.length > 0 ? newSheets[0].id : null)
              : state.activeSheetId;
            
            return {
              sheets: newSheets,
              activeSheetId: newActiveSheetId,
              isLoading: false,
            };
          });
        } catch (error) {
          set({ error: error as string, isLoading: false });
        }
      },

      setActiveSheet: (sheetId: string) => {
        set({ 
          activeSheetId: sheetId,
          selectedCell: null,
          selectedRange: null,
          editingCell: null,
        });
        
        // Clear cells cache when switching sheets
        set({ cells: new Map() });
      },

      // Cell operations
      loadCellData: async (sheetId: string, startRow: number, endRow: number, startCol = 0, endCol = 50) => {
        const startTime = performance.now();
        
        try {
          const cellData = await invoke<CellData[]>('get_sheet_data', {
            sheetId,
            startRow,
            endRow,
            startCol,
            endCol,
          });

          const loadTime = performance.now() - startTime;
          
          set(state => {
            const newCells = new Map(state.cells);
            const now = Date.now();
            
            for (const cell of cellData) {
              const key = `${sheetId}-${cell.row}-${cell.col}`;
              newCells.set(key, {
                value: cell.value,
                formula: cell.formula,
                isFormula: cell.is_formula,
                format: cell.format,
                lastModified: now,
                isDirty: false,
              });
            }

            // Update performance metrics
            const newMetrics = {
              ...state.performanceMetrics,
              dataLoadTime: loadTime,
              totalCells: newCells.size,
            };

            return {
              cells: newCells,
              performanceMetrics: newMetrics,
            };
          });

          // Update cache stats
          get().actions.updateCacheStats({
            totalRequests: get().cacheStats.totalRequests + 1,
            cacheSize: get().cells.size,
          });

        } catch (error) {
          set({ error: error as string });
        }
      },

      updateCell: async (sheetId: string, row: number, col: number, value: string) => {
        const key = `${sheetId}-${row}-${col}`;
        
        // Optimistic update
        set(state => {
          const newCells = new Map(state.cells);
          const existingCell = newCells.get(key);
          
          newCells.set(key, {
            value,
            formula: value.startsWith('=') ? value : undefined,
            isFormula: value.startsWith('='),
            format: existingCell?.format,
            lastModified: Date.now(),
            isDirty: true,
          });
          
          return { cells: newCells };
        });

        try {
          // Update backend
          await invoke('update_cell', { sheetId, row, col, value });
          
          // Mark as clean
          set(state => {
            const newCells = new Map(state.cells);
            const cell = newCells.get(key);
            if (cell) {
              newCells.set(key, { ...cell, isDirty: false });
            }
            return { cells: newCells };
          });

        } catch (error) {
          // Revert optimistic update on error
          set(state => {
            const newCells = new Map(state.cells);
            const cell = newCells.get(key);
            if (cell) {
              newCells.delete(key); // Remove failed update
            }
            return { 
              cells: newCells,
              error: error as string,
            };
          });
        }
      },

      getCellValue: (sheetId: string, row: number, col: number) => {
        const key = `${sheetId}-${row}-${col}`;
        const cell = get().cells.get(key);
        return cell?.value || '';
      },

      // Selection operations
      selectCell: (row: number, col: number, sheetId?: string) => {
        const activeSheetId = sheetId || get().activeSheetId;
        if (!activeSheetId) return;

        set({
          selectedCell: { row, col, sheetId: activeSheetId },
          selectedRange: null,
          editingCell: null,
        });
      },

      selectRange: (startRow: number, startCol: number, endRow: number, endCol: number, sheetId?: string) => {
        const activeSheetId = sheetId || get().activeSheetId;
        if (!activeSheetId) return;

        set({
          selectedRange: { startRow, startCol, endRow, endCol, sheetId: activeSheetId },
          selectedCell: null,
          editingCell: null,
        });
      },

      clearSelection: () => {
        set({
          selectedCell: null,
          selectedRange: null,
          editingCell: null,
        });
      },

      // Editing operations
      startEditing: (row: number, col: number) => {
        const activeSheetId = get().activeSheetId;
        if (!activeSheetId) return;

        const key = `${activeSheetId}-${row}-${col}`;
        set({
          editingCell: key,
          selectedCell: { row, col, sheetId: activeSheetId },
          selectedRange: null,
        });
      },

      stopEditing: async (save = true) => {
        const editingCell = get().editingCell;
        if (!editingCell) return;

        if (save) {
          // Save logic would go here if needed
        }

        set({ editingCell: null });
      },

      // UI operations
      setZoomLevel: (level: number) => {
        const clampedLevel = Math.max(25, Math.min(400, level));
        set({ zoomLevel: clampedLevel });
      },

      toggleFormulaBar: () => {
        set(state => ({ showFormulaBar: !state.showFormulaBar }));
      },

      toggleStatusBar: () => {
        set(state => ({ showStatusBar: !state.showStatusBar }));
      },

      setError: (error: string | null) => {
        set({ error });
      },

      // Viewport operations
      updateViewport: (viewport: Partial<ViewportState>) => {
        set(state => ({
          viewport: { ...state.viewport, ...viewport }
        }));
      },

      updateScrollState: (scrollState: Partial<ScrollState>) => {
        set(state => ({
          scrollState: { ...state.scrollState, ...scrollState }
        }));
      },

      // Performance operations
      updateCacheStats: (stats: Partial<CacheStatistics>) => {
        set(state => ({
          cacheStats: { ...state.cacheStats, ...stats }
        }));
      },

      updatePerformanceMetrics: (metrics: Partial<PerformanceMetrics>) => {
        set(state => ({
          performanceMetrics: { ...state.performanceMetrics, ...metrics }
        }));
      },

      // Utility operations
      clearCache: () => {
        set({ 
          cells: new Map(),
          cacheStats: {
            hitRate: 0,
            totalRequests: 0,
            cacheSize: 0,
            memoryUsage: 0,
          }
        });
      },

      optimizeMemory: () => {
        const state = get();
        const { viewport, activeSheetId } = state;
        
        if (!activeSheetId) return;

        // Remove cells outside viewport with buffer
        const bufferRows = 100;
        const bufferCols = 50;
        const newCells = new Map();

        for (const [key, cell] of state.cells) {
          const [sheetId, rowStr, colStr] = key.split('-');
          const row = parseInt(rowStr);
          const col = parseInt(colStr);

          // Keep cells in active sheet within buffer range
          if (sheetId === activeSheetId &&
              row >= viewport.startRow - bufferRows &&
              row <= viewport.endRow + bufferRows &&
              col >= viewport.startCol - bufferCols &&
              col <= viewport.endCol + bufferCols) {
            newCells.set(key, cell);
          }
        }

        set({ 
          cells: newCells,
          cacheStats: {
            ...state.cacheStats,
            cacheSize: newCells.size,
            memoryUsage: newCells.size * 100, // Rough estimate
          }
        });
      },
    },
  }))
);

// Selectors for optimized component subscriptions
export const useSheets = () => useAppStore(state => state.sheets);
export const useActiveSheetId = () => useAppStore(state => state.activeSheetId);
export const useSelectedCell = () => useAppStore(state => state.selectedCell);
export const useSelectedRange = () => useAppStore(state => state.selectedRange);
export const useEditingCell = () => useAppStore(state => state.editingCell);
export const useIsLoading = () => useAppStore(state => state.isLoading);
export const useError = () => useAppStore(state => state.error);
export const useZoomLevel = () => useAppStore(state => state.zoomLevel);
export const useViewport = () => useAppStore(state => state.viewport);
export const useScrollState = () => useAppStore(state => state.scrollState);
export const useCacheStats = () => useAppStore(state => state.cacheStats);
export const usePerformanceMetrics = () => useAppStore(state => state.performanceMetrics);

// Action selectors
export const useSheetActions = () => useAppStore(state => ({
  loadSheets: state.actions.loadSheets,
  createSheet: state.actions.createSheet,
  deleteSheet: state.actions.deleteSheet,
  setActiveSheet: state.actions.setActiveSheet,
}));

export const useCellActions = () => useAppStore(state => ({
  loadCellData: state.actions.loadCellData,
  updateCell: state.actions.updateCell,
  getCellValue: state.actions.getCellValue,
}));

export const useSelectionActions = () => useAppStore(state => ({
  selectCell: state.actions.selectCell,
  selectRange: state.actions.selectRange,
  clearSelection: state.actions.clearSelection,
}));

export const useEditingActions = () => useAppStore(state => ({
  startEditing: state.actions.startEditing,
  stopEditing: state.actions.stopEditing,
}));

export const useUIActions = () => useAppStore(state => ({
  setZoomLevel: state.actions.setZoomLevel,
  toggleFormulaBar: state.actions.toggleFormulaBar,
  toggleStatusBar: state.actions.toggleStatusBar,
  setError: state.actions.setError,
}));

// Memory management hook
export const useMemoryOptimization = () => {
  const actions = useAppStore(state => state.actions);
  
  React.useEffect(() => {
    // Optimize memory every 30 seconds
    const interval = setInterval(() => {
      actions.optimizeMemory();
    }, 30000);

    return () => clearInterval(interval);
  }, [actions]);
};

// Performance monitoring hook
export const usePerformanceMonitoring = () => {
  const { updatePerformanceMetrics } = useAppStore(state => state.actions);
  
  const measurePerformance = React.useCallback((operation: string, fn: () => Promise<void> | void) => {
    return async () => {
      const startTime = performance.now();
      await fn();
      const endTime = performance.now();
      
      updatePerformanceMetrics({
        [operation]: endTime - startTime,
      });
    };
  }, [updatePerformanceMetrics]);

  return { measurePerformance };
};
