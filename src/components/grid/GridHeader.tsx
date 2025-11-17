import React, { memo, useMemo, useCallback } from 'react';
import { GridHeaderProps } from './types';
import { CSS_CLASSES, GRID_CONSTANTS } from './constants';
import { colIndexToLetter } from '../../utils/coordinates';

/**
 * Optimized Grid Header component for columns
 */
export const GridHeader = memo<GridHeaderProps>(({
  type,
  config,
  selectedRange,
  onHeaderClick
}) => {
  // Memoized header styles
  const headerStyles = useMemo((): React.CSSProperties => ({
    position: 'sticky',
    top: 0,
    left: 0,
    height: `${config.headerHeight || GRID_CONSTANTS.HEADER_HEIGHT}px`,
    width: '100%',
    backgroundColor: '#1a1a1a',
    borderBottom: '1px solid #333',
    display: 'flex',
    zIndex: 10,
    contain: 'layout style paint'
  }), [config.headerHeight]);

  // Memoized corner cell
  const cornerCell = useMemo(() => (
    <div
      style={{
        width: `${GRID_CONSTANTS.ROW_HEADER_WIDTH}px`,
        height: '100%',
        backgroundColor: '#2a2a2a',
        border: '1px solid #333',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        fontSize: '11px',
        color: '#ccc',
        userSelect: 'none'
      }}
      role="columnheader"
    >
      ⚏
    </div>
  ), []);

  // Optimized header cell renderer
  const renderHeaderCell = useCallback((index: number) => {
    const isSelected = !!(selectedRange &&
      index >= selectedRange.startCol && 
      index <= selectedRange.endCol);

    const handleClick = () => {
      onHeaderClick(0, index, '');
    };

    return (
      <div
        key={index}
        style={{
          width: `${config.width || GRID_CONSTANTS.COLUMN_WIDTH}px`,
          height: '100%',
          backgroundColor: isSelected ? '#0078d4' : '#2a2a2a',
          border: '1px solid #333',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          fontSize: '11px',
          color: isSelected ? '#ffffff' : '#ccc',
          fontWeight: 500,
          cursor: 'pointer',
          userSelect: 'none',
          transition: 'background-color 0.1s ease'
        }}
        onClick={handleClick}
        onMouseEnter={(e) => {
          if (!isSelected) {
            e.currentTarget.style.backgroundColor = '#3a3a3a';
          }
        }}
        onMouseLeave={(e) => {
          if (!isSelected) {
            e.currentTarget.style.backgroundColor = '#2a2a2a';
          }
        }}
        role="columnheader"
        aria-selected={isSelected}
        tabIndex={0}
      >
        {colIndexToLetter(index)}
      </div>
    );
  }, [config.width, selectedRange, onHeaderClick]);

  // Memoized header cells
  const headerCells = useMemo(() => {
    const cells = [];
    const count = Math.min(config.count, GRID_CONSTANTS.TOTAL_COLS);
    
    for (let i = 0; i < count; i++) {
      cells.push(renderHeaderCell(i));
    }
    
    return cells;
  }, [config.count, renderHeaderCell]);

  if (type !== 'column') {
    return null; // Only column headers for now
  }

  return (
    <div
      className={CSS_CLASSES.GRID_HEADER}
      style={headerStyles}
      role="row"
    >
      {cornerCell}
      <div
        style={{
          display: 'flex',
          overflow: 'hidden'
        }}
      >
        {headerCells}
      </div>
    </div>
  );
});

GridHeader.displayName = 'GridHeader';
