import React, { useState, useEffect, useRef, useCallback, useMemo } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { GridCore } from './grid/GridCore';
import { CellInfo, GridState } from './grid/types';
import { memoryManager } from '../utils/MemoryManager';
import { errorHandler, ErrorUtils } from '../utils/ErrorHandler';
import { securitySanitizer } from '../utils/SecuritySanitizer';
import { accessibilityManager } from '../utils/AccessibilityManager';
import { enhancedFormulaEngine } from '../utils/EnhancedFormulaEngine';
import { PerformanceMonitor } from './PerformanceMonitor';
import { CellData } from '../types';

interface OptimizedGridProps {
  sheetId: string;
  onCellSelect?: (row: number, col: number, value: string, formula?: string, isFormula?: boolean) => void;
}

/**
 * Production-ready optimized Grid component
 * Integrates all performance, security, and accessibility improvements
 */
export const OptimizedGrid: React.FC<OptimizedGridProps> = ({ sheetId, onCellSelect }) => {
  // Core state management
  const [gridState, setGridState] = useState<GridState>({
    cells: new Map(),
    selectedCell: null,
    selectedRange: null,
    editingCell: null,
    isDragging: false,
    isScrolling: false,
    clipboardRange: null
  });

  // Performance monitoring
  const [showPerformanceMonitor, setShowPerformanceMonitor] = useState(
    process.env.NODE_ENV === 'development'
  );

  // Refs for DOM elements
  const scrollRef = useRef<HTMLDivElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);

  // Memoized cell data optimized for performance
  const optimizedCells = useMemo(() => {
    return memoryManager.getCell.bind(memoryManager);
  }, []);

  // Load data with comprehensive error handling and security
  const loadData = useCallback(
    ErrorUtils.wrapAsync(async (startRow: number, endRow: number) => {
      try {
        const data = await invoke<CellData[]>('get_sheet_data', {
          sheetId,
          startRow,
          endRow,
        });

        const newCells = new Map<string, CellInfo>();

        for (const cell of data) {
          // Security sanitization
          const valueResult = securitySanitizer.sanitizeCellValue(cell.value);
          if (valueResult.blocked) {
            errorHandler.handleError(
              `Security threat in cell ${cell.row}-${cell.col}: ${valueResult.threats.join(', ')}`,
              { cell, threats: valueResult.threats }
            );
            continue;
          }

          // Formula security check
          let sanitizedFormula = cell.formula;
          if (cell.formula) {
            const formulaResult = securitySanitizer.sanitizeFormula(cell.formula);
            if (formulaResult.blocked) {
              errorHandler.handleError(
                `Dangerous formula blocked in cell ${cell.row}-${cell.col}`,
                { cell, threats: formulaResult.threats }
              );
              sanitizedFormula = undefined;
            } else {
              sanitizedFormula = formulaResult.sanitizedContent;
            }
          }

          const cellInfo: CellInfo = {
            value: valueResult.sanitizedContent,
            formula: sanitizedFormula,
            isFormula: Boolean(sanitizedFormula),
            format: cell.format,
            locked: false
          };

          const key = `${cell.row}-${cell.col}`;
          newCells.set(key, cellInfo);
        }

        // Use memory manager for efficient storage
        memoryManager.setBatchCells(newCells);

        setGridState(prev => ({
          ...prev,
          cells: newCells
        }));

        // Announce to screen readers
        accessibilityManager.announceToUser(
          `Loaded ${data.length} cells from rows ${startRow} to ${endRow}`
        );

      } catch (error) {
        errorHandler.handleError(error as Error, {
          operation: 'loadData',
          startRow,
          endRow,
          sheetId
        });
      }
    }, { operation: 'loadData', sheetId }),
    [sheetId]
  );

  // Enhanced cell selection with accessibility
  const handleCellSelect = useCallback(
    ErrorUtils.wrapSync((row: number, col: number, value: string, formula?: string, isFormula?: boolean) => {
      // Coordinate validation
      if (row < 0 || col < 0) {
        errorHandler.handleError('Invalid cell coordinates', { row, col });
        return;
      }

      setGridState(prev => ({
        ...prev,
        selectedCell: { row, col },
        selectedRange: null,
        editingCell: null
      }));

      // Accessibility announcement
      const cellRef = `${String.fromCharCode(65 + col)}${row + 1}`;
      const announcement = `Selected cell ${cellRef}${value ? `, value: ${value}` : ', empty'}`;
      accessibilityManager.announceToUser(announcement);

      // Call parent callback
      onCellSelect?.(row, col, value, formula, isFormula);
    }, { operation: 'cellSelect' }),
    [onCellSelect]
  );

  // Enhanced cell editing with formula engine
  const handleCellEdit = useCallback(
    ErrorUtils.wrapAsync(async (row: number, col: number, newValue: string) => {
      try {
        // Security sanitization
        const sanitizedValue = securitySanitizer.sanitizeCellValue(newValue);
        if (sanitizedValue.blocked) {
          accessibilityManager.announceToUser('Input blocked due to security concerns', 'assertive');
          return;
        }

        let processedValue = sanitizedValue.sanitizedContent;
        let isFormula = false;

        // Handle formula evaluation
        if (processedValue.startsWith('=')) {
          isFormula = true;
          const formulaResult = await enhancedFormulaEngine.evaluateFormula(
            processedValue,
            {
              cellValues: gridState.cells,
              namedRanges: new Map(),
              currentCell: `${row}-${col}`,
              calculationDepth: 0,
              maxDepth: 100
            }
          );

          if (formulaResult.error) {
            accessibilityManager.announceToUser(`Formula error: ${formulaResult.error}`, 'assertive');
            return;
          }

          // Use calculated value for display, keep formula
          processedValue = formulaResult.value;
        }

        // Update backend
        await invoke('update_cell', {
          sheetId,
          row,
          col,
          value: processedValue,
          formula: isFormula ? newValue : undefined
        });

        // Update local state
        const key = `${row}-${col}`;
        const cellInfo: CellInfo = {
          value: processedValue,
          formula: isFormula ? newValue : undefined,
          isFormula,
          locked: false
        };

        memoryManager.setCell(key, cellInfo);

        setGridState(prev => ({
          ...prev,
          cells: new Map(prev.cells).set(key, cellInfo),
          editingCell: null
        }));

        // Invalidate formula cache for dependent cells
        enhancedFormulaEngine.invalidateCell(key);

        // Accessibility announcement
        accessibilityManager.announceToUser(`Cell updated with value: ${processedValue}`);

      } catch (error) {
        errorHandler.handleError(error as Error, {
          operation: 'cellEdit',
          row,
          col,
          newValue
        });
      }
    }, { operation: 'cellEdit' }),
    [sheetId, gridState.cells]
  );

  // Keyboard navigation integration
  useEffect(() => {
    const handleGridNavigation = (event: CustomEvent) => {
      const { direction } = event.detail;
      
      if (!gridState.selectedCell) return;
      
      const { row, col } = gridState.selectedCell;
      let newRow = row;
      let newCol = col;

      switch (direction) {
        case 'up':
          newRow = Math.max(0, row - 1);
          break;
        case 'down':
          newRow = row + 1;
          break;
        case 'left':
          newCol = Math.max(0, col - 1);
          break;
        case 'right':
          newCol = col + 1;
          break;
        case 'rowStart':
          newCol = 0;
          break;
        case 'rowEnd':
          newCol = 100; // Could be made dynamic
          break;
        case 'sheetStart':
          newRow = 0;
          newCol = 0;
          break;
      }

      if (newRow !== row || newCol !== col) {
        const cellInfo = memoryManager.getCell(`${newRow}-${newCol}`);
        handleCellSelect(
          newRow, 
          newCol, 
          cellInfo?.value || '', 
          cellInfo?.formula, 
          cellInfo?.isFormula
        );
      }
    };

    document.addEventListener('gridNavigate', handleGridNavigation as EventListener);
    
    return () => {
      document.removeEventListener('gridNavigate', handleGridNavigation as EventListener);
    };
  }, [gridState.selectedCell, handleCellSelect]);

  // Memory management and cleanup
  useEffect(() => {
    const cleanup = () => {
      memoryManager.checkAndGC();
      enhancedFormulaEngine.clearCache();
    };

    const interval = setInterval(cleanup, 30000); // Every 30 seconds
    
    return () => {
      clearInterval(interval);
      cleanup();
    };
  }, []);

  // Initial data load
  useEffect(() => {
    loadData(0, 100); // Load first 100 rows
  }, [loadData]);

  return (
    <div 
      ref={containerRef}
      style={{
        width: '100%',
        height: '100%',
        position: 'relative',
        overflow: 'hidden'
      }}
      role="application"
      aria-label="Spreadsheet Grid"
    >
      {/* Main Grid Component */}
      <GridCore
        sheetId={sheetId}
        cells={gridState.cells}
        selectedCell={gridState.selectedCell}
        selectedRange={gridState.selectedRange}
        onCellSelect={handleCellSelect}
        onCellEdit={handleCellEdit}
        scrollRef={scrollRef}
        containerRef={containerRef}
        className="optimized-grid"
      />

      {/* Performance Monitor (Development) */}
      {showPerformanceMonitor && (
        <PerformanceMonitor
          isVisible={showPerformanceMonitor}
          onClose={() => setShowPerformanceMonitor(false)}
        />
      )}

      {/* Performance Toggle (Development) */}
      {process.env.NODE_ENV === 'development' && (
        <button
          onClick={() => setShowPerformanceMonitor(!showPerformanceMonitor)}
          style={{
            position: 'fixed',
            bottom: 20,
            right: 20,
            padding: '8px 12px',
            backgroundColor: '#333',
            color: '#fff',
            border: '1px solid #555',
            borderRadius: 4,
            cursor: 'pointer',
            fontSize: 12,
            zIndex: 9999
          }}
          title="Toggle Performance Monitor"
        >
          📊 Perf
        </button>
      )}

      {/* Accessibility Skip Links */}
      <div className="sr-only">
        <a href="#grid-container" onClick={() => containerRef.current?.focus()}>
          Skip to grid content
        </a>
      </div>
    </div>
  );
};

export default OptimizedGrid;
