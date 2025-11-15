import React, { memo, useMemo } from 'react';
import { GridRowProps } from './types';
import { CSS_CLASSES, GRID_CONSTANTS } from './constants';

/**
 * Optimized Grid Row component with virtual rendering
 * Renders only visible cells for performance
 */
export const GridRow = memo<GridRowProps>(({
  virtualRow,
  columnConfig,
  renderCell,
  isScrolling
}) => {
  // Memoized row styles
  const rowStyles = useMemo((): React.CSSProperties => ({
    position: 'absolute',
    top: 0,
    left: 0,
    height: `${virtualRow.size}px`,
    width: '100%',
    transform: `translateY(${virtualRow.start}px)`,
    contain: 'layout style paint', // CSS containment for performance
    willChange: isScrolling ? 'transform' : 'auto'
  }), [virtualRow.start, virtualRow.size, isScrolling]);

  // Calculate visible column range for performance
  const visibleColumns = useMemo(() => {
    // In a real implementation, you'd calculate based on scroll position
    // For now, render all columns but this could be optimized further
    const startCol = 0;
    const endCol = Math.min(columnConfig.count, GRID_CONSTANTS.TOTAL_COLS);
    
    return { startCol, endCol };
  }, [columnConfig.count]);

  // Memoized cells to prevent unnecessary re-renders
  const cells = useMemo(() => {
    const cellElements = [];
    
    for (let colIndex = visibleColumns.startCol; colIndex < visibleColumns.endCol; colIndex++) {
      cellElements.push(renderCell(virtualRow.index, colIndex));
    }
    
    return cellElements;
  }, [virtualRow.index, visibleColumns, renderCell]);

  return (
    <div
      className={`${CSS_CLASSES.GRID_ROW} ${CSS_CLASSES.VIRTUAL_ITEM}`}
      style={rowStyles}
      data-index={virtualRow.index}
      role="row"
      aria-rowindex={virtualRow.index + 1}
    >
      {/* Row header */}
      <div
        style={{
          position: 'absolute',
          left: 0,
          top: 0,
          width: `${GRID_CONSTANTS.ROW_HEADER_WIDTH}px`,
          height: '100%',
          backgroundColor: '#2a2a2a',
          border: '1px solid #333',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          fontSize: '11px',
          color: '#ccc',
          fontWeight: 500,
          userSelect: 'none',
          zIndex: 1
        }}
        role="rowheader"
      >
        {virtualRow.index + 1}
      </div>

      {/* Cells container */}
      <div
        style={{
          marginLeft: `${GRID_CONSTANTS.ROW_HEADER_WIDTH}px`,
          position: 'relative',
          height: '100%'
        }}
      >
        {cells}
      </div>
    </div>
  );
}, (prevProps, nextProps) => {
  // Custom comparison for optimal re-rendering
  return (
    prevProps.virtualRow.index === nextProps.virtualRow.index &&
    prevProps.virtualRow.start === nextProps.virtualRow.start &&
    prevProps.virtualRow.size === nextProps.virtualRow.size &&
    prevProps.isScrolling === nextProps.isScrolling &&
    prevProps.columnConfig.count === nextProps.columnConfig.count
  );
});

GridRow.displayName = 'GridRow';
