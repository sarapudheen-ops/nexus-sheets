import React, { memo, useMemo, useCallback } from 'react';
import { GridCellProps } from './types';
import { CSS_CLASSES } from './constants';

/**
 * Highly optimized Grid Cell component with memoization
 * Only re-renders when props actually change
 */
export const GridCell = memo<GridCellProps>(({
  rowIndex,
  colIndex,
  cellInfo,
  isSelected,
  isInRange,
  onSelect,
  onEdit,
  isScrolling
}) => {
  // Memoized cell styles to prevent recalculation
  const cellStyles = useMemo(() => {
    const baseStyles: React.CSSProperties = {
      position: 'absolute',
      left: `${colIndex * 88}px`,
      top: 0,
      width: '88px',
      height: '22px',
      border: '1px solid #333',
      backgroundColor: isSelected ? '#0078d4' : isInRange ? '#0078d420' : '#1e1e1e',
      color: isSelected ? '#ffffff' : '#e0e0e0',
      padding: '2px 4px',
      fontSize: '12px',
      lineHeight: '18px',
      overflow: 'hidden',
      textOverflow: 'ellipsis',
      whiteSpace: 'nowrap',
      cursor: 'cell',
      userSelect: 'none',
      // Performance optimizations
      contain: 'layout style paint',
      willChange: isScrolling ? 'transform' : 'auto'
    };

    // Apply conditional formatting if present
    if (cellInfo?.conditionalFormat) {
      const format = cellInfo.conditionalFormat;
      if (format.backgroundColor) {
        baseStyles.backgroundColor = format.backgroundColor;
      }
      if (format.textColor) {
        baseStyles.color = format.textColor;
      }
    }

    // Apply cell formatting if present
    if (cellInfo?.format) {
      const format = cellInfo.format;
      if (format.background) {
        baseStyles.backgroundColor = format.background;
      }
      if (format.text_format?.color) {
        baseStyles.color = format.text_format.color;
      }
      if (format.text_format?.bold) {
        baseStyles.fontWeight = 'bold';
      }
      if (format.text_format?.italic) {
        baseStyles.fontStyle = 'italic';
      }
    }

    return baseStyles;
  }, [
    colIndex, 
    isSelected, 
    isInRange, 
    isScrolling,
    cellInfo?.conditionalFormat,
    cellInfo?.format
  ]);

  // Memoized display value with formatting
  const displayValue = useMemo(() => {
    if (!cellInfo) return '';
    
    // Show formula in edit mode, value otherwise
    const rawValue = cellInfo.isFormula && cellInfo.formula ? cellInfo.formula : cellInfo.value;
    
    // Apply number formatting if present
    if (cellInfo.format?.number_format && !isNaN(Number(cellInfo.value))) {
      const num = Number(cellInfo.value);
      switch (cellInfo.format.number_format) {
        case 'Currency':
          return new Intl.NumberFormat('en-US', { 
            style: 'currency', 
            currency: 'USD' 
          }).format(num);
        case 'Percentage':
          return new Intl.NumberFormat('en-US', { 
            style: 'percent',
            minimumFractionDigits: 2
          }).format(num / 100);
        default:
          return rawValue;
      }
    }
    
    return rawValue;
  }, [cellInfo]);

  // Optimized click handler
  const handleClick = useCallback((event: React.MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
    
    // Don't handle clicks during scrolling for performance
    if (isScrolling) return;
    
    onSelect(
      rowIndex, 
      colIndex, 
      cellInfo?.value || '', 
      cellInfo?.formula, 
      cellInfo?.isFormula || false
    );
  }, [rowIndex, colIndex, cellInfo, onSelect, isScrolling]);

  // Optimized double-click handler for editing
  const handleDoubleClick = useCallback((event: React.MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
    
    if (isScrolling) return;
    
    onEdit(rowIndex, colIndex, cellInfo?.value || '');
  }, [rowIndex, colIndex, cellInfo?.value, onEdit, isScrolling]);

  // Memoized class names
  const className = useMemo(() => {
    const classes = [CSS_CLASSES.GRID_CELL];
    
    if (isSelected) classes.push(CSS_CLASSES.SELECTED);
    if (isInRange) classes.push(CSS_CLASSES.IN_RANGE);
    if (isScrolling) classes.push(CSS_CLASSES.SCROLLING);
    if (cellInfo?.locked) classes.push('locked');
    if (cellInfo?.isFormula) classes.push('formula');
    
    return classes.join(' ');
  }, [isSelected, isInRange, isScrolling, cellInfo?.locked, cellInfo?.isFormula]);

  return (
    <div
      className={className}
      style={cellStyles}
      onClick={handleClick}
      onDoubleClick={handleDoubleClick}
      title={cellInfo?.comment?.text || displayValue}
      role="gridcell"
      aria-selected={isSelected}
      aria-rowindex={rowIndex + 1}
      aria-colindex={colIndex + 1}
      tabIndex={isSelected ? 0 : -1}
    >
      {displayValue}
      
      {/* Formula indicator */}
      {cellInfo?.isFormula && (
        <div
          style={{
            position: 'absolute',
            top: 0,
            left: 0,
            width: 0,
            height: 0,
            borderLeft: '4px solid transparent',
            borderRight: '4px solid transparent',
            borderTop: '4px solid #4CAF50',
            pointerEvents: 'none'
          }}
          aria-hidden="true"
        />
      )}
      
      {/* Comment indicator */}
      {cellInfo?.comment && (
        <div
          style={{
            position: 'absolute',
            top: 0,
            right: 0,
            width: 0,
            height: 0,
            borderLeft: '4px solid transparent',
            borderBottom: '4px solid transparent',
            borderRight: '4px solid #FF9800',
            pointerEvents: 'none'
          }}
          aria-hidden="true"
        />
      )}
      
      {/* Hyperlink indicator */}
      {cellInfo?.hyperlink && (
        <div
          style={{
            position: 'absolute',
            bottom: 0,
            left: 0,
            right: 0,
            height: '1px',
            backgroundColor: '#2196F3',
            pointerEvents: 'none'
          }}
          aria-hidden="true"
        />
      )}
    </div>
  );
}, (prevProps, nextProps) => {
  // Custom comparison function for optimal re-rendering
  return (
    prevProps.rowIndex === nextProps.rowIndex &&
    prevProps.colIndex === nextProps.colIndex &&
    prevProps.isSelected === nextProps.isSelected &&
    prevProps.isInRange === nextProps.isInRange &&
    prevProps.isScrolling === nextProps.isScrolling &&
    prevProps.cellInfo?.value === nextProps.cellInfo?.value &&
    prevProps.cellInfo?.formula === nextProps.cellInfo?.formula &&
    prevProps.cellInfo?.isFormula === nextProps.cellInfo?.isFormula &&
    JSON.stringify(prevProps.cellInfo?.format) === JSON.stringify(nextProps.cellInfo?.format) &&
    JSON.stringify(prevProps.cellInfo?.conditionalFormat) === JSON.stringify(nextProps.cellInfo?.conditionalFormat)
  );
});

GridCell.displayName = 'GridCell';
