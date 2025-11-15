import React, { memo, useMemo, useCallback } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { GridCoreProps, CellInfo } from './types';
import { GridHeader } from './GridHeader';
import { GridRow } from './GridRow';
import { GridCell } from './GridCell';
import { useGridPerformance } from './hooks/useGridPerformance';
import { GRID_CONSTANTS } from './constants';

/**
 * High-performance Grid Core Component
 * Optimized for large datasets with virtual scrolling
 */
export const GridCore = memo<GridCoreProps>(({
  sheetId,
  cells,
  selectedCell,
  selectedRange,
  onCellSelect,
  onCellEdit,
  scrollRef,
  containerRef,
  className
}) => {
  // Performance monitoring and optimization
  const { 
    isScrolling, 
    renderMetrics, 
    optimizedCells 
  } = useGridPerformance(cells, selectedCell, selectedRange);

  // Memoized virtualizer configuration
  const rowVirtualizer = useMemo(() => 
    useVirtualizer({
      count: GRID_CONSTANTS.TOTAL_ROWS,
      getScrollElement: () => scrollRef.current,
      estimateSize: () => GRID_CONSTANTS.ROW_HEIGHT,
      overscan: isScrolling ? 2 : 5, // Reduce overscan during scrolling
      measureElement: (element) => element?.getBoundingClientRect().height ?? GRID_CONSTANTS.ROW_HEIGHT,
    }), 
    [scrollRef, isScrolling]
  );

  // Memoized column configuration
  const columnConfig = useMemo(() => ({
    count: GRID_CONSTANTS.TOTAL_COLS,
    width: GRID_CONSTANTS.COLUMN_WIDTH,
    headerHeight: GRID_CONSTANTS.HEADER_HEIGHT
  }), []);

  // Optimized cell renderer with memoization
  const renderCell = useCallback((rowIndex: number, colIndex: number) => {
    const cellKey = `${rowIndex}-${colIndex}`;
    const cellInfo = optimizedCells.get(cellKey);
    
    return (
      <GridCell
        key={cellKey}
        rowIndex={rowIndex}
        colIndex={colIndex}
        cellInfo={cellInfo}
        isSelected={selectedCell?.row === rowIndex && selectedCell?.col === colIndex}
        isInRange={selectedRange && 
          rowIndex >= selectedRange.startRow && rowIndex <= selectedRange.endRow &&
          colIndex >= selectedRange.startCol && colIndex <= selectedRange.endCol}
        onSelect={onCellSelect}
        onEdit={onCellEdit}
        isScrolling={isScrolling}
      />
    );
  }, [optimizedCells, selectedCell, selectedRange, onCellSelect, onCellEdit, isScrolling]);

  // Memoized virtual items to prevent unnecessary re-renders
  const virtualItems = useMemo(() => 
    rowVirtualizer.getVirtualItems(), 
    [rowVirtualizer.range?.startIndex, rowVirtualizer.range?.endIndex]
  );

  return (
    <div 
      ref={containerRef}
      className={`grid-core ${className || ''}`}
      style={{
        width: '100%',
        height: '100%',
        position: 'relative',
        overflow: 'hidden',
        contain: 'layout style paint', // CSS containment for performance
      }}
    >
      {/* Column Headers - Memoized */}
      <GridHeader
        type="column"
        config={columnConfig}
        selectedRange={selectedRange}
        onHeaderClick={onCellSelect}
      />

      {/* Virtual Grid Container */}
      <div
        ref={scrollRef}
        className="grid-scroll-container"
        style={{
          height: `calc(100% - ${GRID_CONSTANTS.HEADER_HEIGHT}px)`,
          overflow: 'auto',
          position: 'relative',
          willChange: isScrolling ? 'scroll-position' : 'auto', // Optimize for scrolling
        }}
      >
        {/* Virtual Content */}
        <div
          style={{
            height: `${rowVirtualizer.getTotalSize()}px`,
            width: `${GRID_CONSTANTS.TOTAL_COLS * GRID_CONSTANTS.COLUMN_WIDTH}px`,
            position: 'relative',
          }}
        >
          {virtualItems.map((virtualRow) => (
            <GridRow
              key={virtualRow.key}
              virtualRow={virtualRow}
              columnConfig={columnConfig}
              renderCell={renderCell}
              isScrolling={isScrolling}
            />
          ))}
        </div>
      </div>

      {/* Performance Debug Info (Development only) */}
      {process.env.NODE_ENV === 'development' && (
        <div className="grid-debug-info" style={{
          position: 'absolute',
          top: 0,
          right: 0,
          background: 'rgba(0,0,0,0.8)',
          color: 'white',
          padding: '4px 8px',
          fontSize: '10px',
          fontFamily: 'monospace',
          pointerEvents: 'none',
          zIndex: 1000
        }}>
          Rendered: {virtualItems.length} rows | 
          Cells: {optimizedCells.size} | 
          FPS: {renderMetrics.fps}
        </div>
      )}
    </div>
  );
});

GridCore.displayName = 'GridCore';
