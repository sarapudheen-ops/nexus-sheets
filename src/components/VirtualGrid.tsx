import React, { useState, useEffect, useCallback, useRef, useMemo } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CellData, CellFormat } from '../types';
import { colIndexToLetter, isValidCoordinate, EXCEL_CONSTANTS } from '../utils/coordinates';

interface VirtualGridProps {
  sheetId: string;
  onCellSelect?: (row: number, col: number, value: string, formula?: string, isFormula?: boolean) => void;
}

interface CellInfo {
  value: string;
  formula?: string;
  isFormula: boolean;
  format?: CellFormat;
}

interface ViewportInfo {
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

interface RenderMetrics {
  totalRenderTime: number;
  cellsRendered: number;
  cacheHitRate: number;
  memoryUsage: number;
}

// Enhanced constants for better performance
const EXCEL_MAX_ROWS = EXCEL_CONSTANTS.MAX_ROWS; // 1,048,576
const EXCEL_MAX_COLS = EXCEL_CONSTANTS.MAX_COLS; // 16,384
const DEFAULT_ROW_HEIGHT = 22;
const DEFAULT_COLUMN_WIDTH = 88;
const HEADER_HEIGHT = 24;
const ROW_HEADER_WIDTH = 40;

// Performance optimization constants
const OVERSCAN_ROWS = 5;
const OVERSCAN_COLS = 3;
const SCROLL_DEBOUNCE_MS = 16; // ~60fps
const RENDER_BATCH_SIZE = 100;
const CACHE_SIZE_LIMIT = 10000;
const MEMORY_CLEANUP_THRESHOLD = 50000; // cells

export default function VirtualGrid({ sheetId, onCellSelect }: VirtualGridProps) {
  // Core state
  const [cells, setCells] = useState<Map<string, CellInfo>>(new Map());
  const [selectedCell, setSelectedCell] = useState<{ row: number; col: number } | null>(null);
  const [editingCell, setEditingCell] = useState<string | null>(null);
  
  // Viewport and scrolling state
  const [viewport, setViewport] = useState<ViewportInfo>({
    startRow: 0,
    endRow: 50,
    startCol: 0,
    endCol: 20,
    visibleRows: 50,
    visibleCols: 20,
  });
  
  const [scrollState, setScrollState] = useState<ScrollState>({
    scrollTop: 0,
    scrollLeft: 0,
    isScrolling: false,
    lastScrollTime: 0,
  });

  // Performance monitoring
  const [renderMetrics, setRenderMetrics] = useState<RenderMetrics>({
    totalRenderTime: 0,
    cellsRendered: 0,
    cacheHitRate: 0,
    memoryUsage: 0,
  });

  // Dynamic sizing
  const [rowHeights, setRowHeights] = useState<Map<number, number>>(new Map());
  const [columnWidths, setColumnWidths] = useState<Map<number, number>>(new Map());

  // Refs for DOM elements and performance
  const containerRef = useRef<HTMLDivElement>(null);
  const scrollRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const renderCacheRef = useRef<Map<string, ImageData>>(new Map());
  const loadingCacheRef = useRef<Set<string>>(new Set());
  const scrollTimeoutRef = useRef<NodeJS.Timeout | null>(null);

  // Memoized calculations for performance
  const totalHeight = useMemo(() => {
    let height = 0;
    for (let i = 0; i < EXCEL_MAX_ROWS; i++) {
      height += rowHeights.get(i) || DEFAULT_ROW_HEIGHT;
    }
    return height;
  }, [rowHeights]);

  const totalWidth = useMemo(() => {
    let width = 0;
    for (let i = 0; i < EXCEL_MAX_COLS; i++) {
      width += columnWidths.get(i) || DEFAULT_COLUMN_WIDTH;
    }
    return width;
  }, [columnWidths]);

  // Calculate visible range based on scroll position
  const calculateViewport = useCallback((scrollTop: number, scrollLeft: number, containerHeight: number, containerWidth: number): ViewportInfo => {
    let startRow = 0;
    let currentHeight = 0;
    
    // Find start row
    for (let i = 0; i < EXCEL_MAX_ROWS; i++) {
      const rowHeight = rowHeights.get(i) || DEFAULT_ROW_HEIGHT;
      if (currentHeight + rowHeight > scrollTop) {
        startRow = i;
        break;
      }
      currentHeight += rowHeight;
    }

    // Find end row
    let endRow = startRow;
    let remainingHeight = containerHeight;
    for (let i = startRow; i < EXCEL_MAX_ROWS && remainingHeight > 0; i++) {
      const rowHeight = rowHeights.get(i) || DEFAULT_ROW_HEIGHT;
      remainingHeight -= rowHeight;
      endRow = i;
    }

    // Find start column
    let startCol = 0;
    let currentWidth = 0;
    for (let i = 0; i < EXCEL_MAX_COLS; i++) {
      const colWidth = columnWidths.get(i) || DEFAULT_COLUMN_WIDTH;
      if (currentWidth + colWidth > scrollLeft) {
        startCol = i;
        break;
      }
      currentWidth += colWidth;
    }

    // Find end column
    let endCol = startCol;
    let remainingWidth = containerWidth;
    for (let i = startCol; i < EXCEL_MAX_COLS && remainingWidth > 0; i++) {
      const colWidth = columnWidths.get(i) || DEFAULT_COLUMN_WIDTH;
      remainingWidth -= colWidth;
      endCol = i;
    }

    // Add overscan for smooth scrolling
    const overscanStartRow = Math.max(0, startRow - OVERSCAN_ROWS);
    const overscanEndRow = Math.min(EXCEL_MAX_ROWS - 1, endRow + OVERSCAN_ROWS);
    const overscanStartCol = Math.max(0, startCol - OVERSCAN_COLS);
    const overscanEndCol = Math.min(EXCEL_MAX_COLS - 1, endCol + OVERSCAN_COLS);

    return {
      startRow: overscanStartRow,
      endRow: overscanEndRow,
      startCol: overscanStartCol,
      endCol: overscanEndCol,
      visibleRows: overscanEndRow - overscanStartRow + 1,
      visibleCols: overscanEndCol - overscanStartCol + 1,
    };
  }, [rowHeights, columnWidths]);

  // Optimized data loading with intelligent batching
  const loadCellData = useCallback(async (startRow: number, endRow: number, startCol: number, endCol: number) => {
    const loadKey = `${startRow}-${endRow}-${startCol}-${endCol}`;
    
    // Prevent duplicate loading
    if (loadingCacheRef.current.has(loadKey)) {
      return;
    }
    
    loadingCacheRef.current.add(loadKey);

    try {
      // Load data in optimized batches
      const batchPromises: Promise<CellData[]>[] = [];
      const rowBatchSize = Math.min(RENDER_BATCH_SIZE, endRow - startRow + 1);
      
      for (let batchStart = startRow; batchStart <= endRow; batchStart += rowBatchSize) {
        const batchEnd = Math.min(batchStart + rowBatchSize - 1, endRow);
        
        const promise = invoke<CellData[]>('get_sheet_data', {
          sheetId,
          startRow: batchStart,
          endRow: batchEnd,
          startCol,
          endCol,
        });
        
        batchPromises.push(promise);
      }

      // Wait for all batches to complete
      const batchResults = await Promise.all(batchPromises);
      const allCellData = batchResults.flat();

      // Update cell cache efficiently
      setCells(prevCells => {
        const newCells = new Map(prevCells);
        
        for (const cellData of allCellData) {
          // Only update if within our column range
          if (cellData.col >= startCol && cellData.col <= endCol) {
            const key = `${cellData.row}-${cellData.col}`;
            newCells.set(key, {
              value: cellData.value,
              formula: cellData.formula,
              isFormula: cellData.is_formula,
              format: cellData.format,
            });
          }
        }

        // Memory management: remove old cells if cache is too large
        if (newCells.size > CACHE_SIZE_LIMIT) {
          const keysToRemove: string[] = [];
          let removeCount = 0;
          const maxRemove = newCells.size - CACHE_SIZE_LIMIT + 1000; // Remove extra for efficiency
          
          for (const [key] of newCells) {
            const [rowStr, colStr] = key.split('-');
            const row = parseInt(rowStr);
            const col = parseInt(colStr);
            
            // Remove cells outside current viewport with some buffer
            const bufferRows = OVERSCAN_ROWS * 3;
            const bufferCols = OVERSCAN_COLS * 3;
            
            if (row < startRow - bufferRows || row > endRow + bufferRows ||
                col < startCol - bufferCols || col > endCol + bufferCols) {
              keysToRemove.push(key);
              removeCount++;
              
              if (removeCount >= maxRemove) break;
            }
          }
          
          keysToRemove.forEach(key => newCells.delete(key));
        }

        return newCells;
      });

      // Update render metrics
      setRenderMetrics(prev => ({
        ...prev,
        cellsRendered: allCellData.length,
        memoryUsage: cells.size,
        cacheHitRate: (cells.size / (cells.size + allCellData.length)) * 100,
      }));

    } catch (error) {
      console.error('Failed to load cell data:', error);
    } finally {
      loadingCacheRef.current.delete(loadKey);
    }
  }, [sheetId, cells.size]);

  // Debounced scroll handler for performance
  const handleScroll = useCallback((event: React.UIEvent<HTMLDivElement>) => {
    const target = event.currentTarget;
    const scrollTop = target.scrollTop;
    const scrollLeft = target.scrollLeft;
    const currentTime = Date.now();

    // Update scroll state
    setScrollState(prev => ({
      scrollTop,
      scrollLeft,
      isScrolling: true,
      lastScrollTime: currentTime,
    }));

    // Clear existing timeout
    if (scrollTimeoutRef.current) {
      clearTimeout(scrollTimeoutRef.current);
    }

    // Debounce scroll end detection
    scrollTimeoutRef.current = setTimeout(() => {
      setScrollState(prev => ({ ...prev, isScrolling: false }));
    }, 150);

    // Throttle viewport calculations and data loading
    const timeSinceLastScroll = currentTime - scrollState.lastScrollTime;
    if (timeSinceLastScroll >= SCROLL_DEBOUNCE_MS) {
      const containerRect = target.getBoundingClientRect();
      const newViewport = calculateViewport(
        scrollTop,
        scrollLeft,
        containerRect.height - HEADER_HEIGHT,
        containerRect.width - ROW_HEADER_WIDTH
      );

      // Only update if viewport changed significantly
      const rowDiff = Math.abs(newViewport.startRow - viewport.startRow);
      const colDiff = Math.abs(newViewport.startCol - viewport.startCol);
      
      if (rowDiff > 2 || colDiff > 1) {
        setViewport(newViewport);
        
        // Load data for new viewport
        loadCellData(
          newViewport.startRow,
          newViewport.endRow,
          newViewport.startCol,
          newViewport.endCol
        );
      }
    }
  }, [calculateViewport, viewport, scrollState.lastScrollTime, loadCellData]);

  // Initialize viewport and load initial data
  useEffect(() => {
    if (containerRef.current) {
      const rect = containerRef.current.getBoundingClientRect();
      const initialViewport = calculateViewport(0, 0, rect.height - HEADER_HEIGHT, rect.width - ROW_HEADER_WIDTH);
      setViewport(initialViewport);
      loadCellData(initialViewport.startRow, initialViewport.endRow, initialViewport.startCol, initialViewport.endCol);
    }
  }, [calculateViewport, loadCellData]);

  // Optimized cell rendering with canvas for better performance
  const renderCell = useCallback((row: number, col: number, x: number, y: number, width: number, height: number, ctx: CanvasRenderingContext2D) => {
    const key = `${row}-${col}`;
    const cellInfo = cells.get(key);
    
    // Clear cell area
    ctx.clearRect(x, y, width, height);
    
    // Draw cell background
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(x, y, width, height);
    
    // Draw cell border
    ctx.strokeStyle = '#e0e0e0';
    ctx.lineWidth = 1;
    ctx.strokeRect(x, y, width, height);
    
    // Draw cell content
    if (cellInfo && cellInfo.value) {
      ctx.fillStyle = '#000000';
      ctx.font = '12px Arial';
      ctx.textAlign = 'left';
      ctx.textBaseline = 'middle';
      
      // Truncate text if too long
      let displayText = cellInfo.value;
      const maxWidth = width - 8; // 4px padding on each side
      const textWidth = ctx.measureText(displayText).width;
      
      if (textWidth > maxWidth) {
        while (ctx.measureText(displayText + '...').width > maxWidth && displayText.length > 0) {
          displayText = displayText.slice(0, -1);
        }
        displayText += '...';
      }
      
      ctx.fillText(displayText, x + 4, y + height / 2);
    }
    
    // Highlight selected cell
    if (selectedCell && selectedCell.row === row && selectedCell.col === col) {
      ctx.strokeStyle = '#0066cc';
      ctx.lineWidth = 2;
      ctx.strokeRect(x, y, width, height);
    }
  }, [cells, selectedCell]);

  // High-performance canvas-based rendering
  const renderGrid = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas || !containerRef.current) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const startTime = performance.now();
    const containerRect = containerRef.current.getBoundingClientRect();
    
    // Set canvas size
    canvas.width = containerRect.width;
    canvas.height = containerRect.height;
    
    // Clear canvas
    ctx.clearRect(0, 0, canvas.width, canvas.height);

    // Render column headers
    let currentX = ROW_HEADER_WIDTH - scrollState.scrollLeft;
    for (let col = viewport.startCol; col <= viewport.endCol; col++) {
      const colWidth = columnWidths.get(col) || DEFAULT_COLUMN_WIDTH;
      
      if (currentX + colWidth > ROW_HEADER_WIDTH && currentX < canvas.width) {
        // Draw header background
        ctx.fillStyle = '#f5f5f5';
        ctx.fillRect(currentX, 0, colWidth, HEADER_HEIGHT);
        
        // Draw header border
        ctx.strokeStyle = '#d0d0d0';
        ctx.lineWidth = 1;
        ctx.strokeRect(currentX, 0, colWidth, HEADER_HEIGHT);
        
        // Draw header text
        ctx.fillStyle = '#333333';
        ctx.font = '11px Arial';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(colIndexToLetter(col), currentX + colWidth / 2, HEADER_HEIGHT / 2);
      }
      
      currentX += colWidth;
    }

    // Render row headers and cells
    let currentY = HEADER_HEIGHT - scrollState.scrollTop;
    for (let row = viewport.startRow; row <= viewport.endRow; row++) {
      const rowHeight = rowHeights.get(row) || DEFAULT_ROW_HEIGHT;
      
      if (currentY + rowHeight > HEADER_HEIGHT && currentY < canvas.height) {
        // Draw row header
        ctx.fillStyle = '#f5f5f5';
        ctx.fillRect(0, currentY, ROW_HEADER_WIDTH, rowHeight);
        
        ctx.strokeStyle = '#d0d0d0';
        ctx.lineWidth = 1;
        ctx.strokeRect(0, currentY, ROW_HEADER_WIDTH, rowHeight);
        
        ctx.fillStyle = '#333333';
        ctx.font = '11px Arial';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText((row + 1).toString(), ROW_HEADER_WIDTH / 2, currentY + rowHeight / 2);
        
        // Render cells in this row
        let cellX = ROW_HEADER_WIDTH - scrollState.scrollLeft;
        for (let col = viewport.startCol; col <= viewport.endCol; col++) {
          const colWidth = columnWidths.get(col) || DEFAULT_COLUMN_WIDTH;
          
          if (cellX + colWidth > ROW_HEADER_WIDTH && cellX < canvas.width) {
            renderCell(row, col, cellX, currentY, colWidth, rowHeight, ctx);
          }
          
          cellX += colWidth;
        }
      }
      
      currentY += rowHeight;
    }

    // Update render metrics
    const renderTime = performance.now() - startTime;
    setRenderMetrics(prev => ({
      ...prev,
      totalRenderTime: renderTime,
    }));
  }, [viewport, scrollState, rowHeights, columnWidths, renderCell]);

  // Render grid when viewport or data changes
  useEffect(() => {
    renderGrid();
  }, [renderGrid]);

  // Handle cell selection
  const handleCellClick = useCallback((event: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const x = event.clientX - rect.left;
    const y = event.clientY - rect.top;

    // Skip if clicking on headers
    if (x < ROW_HEADER_WIDTH || y < HEADER_HEIGHT) return;

    // Calculate cell coordinates
    let col = viewport.startCol;
    let currentX = ROW_HEADER_WIDTH - scrollState.scrollLeft;
    
    while (col <= viewport.endCol) {
      const colWidth = columnWidths.get(col) || DEFAULT_COLUMN_WIDTH;
      if (x >= currentX && x < currentX + colWidth) break;
      currentX += colWidth;
      col++;
    }

    let row = viewport.startRow;
    let currentY = HEADER_HEIGHT - scrollState.scrollTop;
    
    while (row <= viewport.endRow) {
      const rowHeight = rowHeights.get(row) || DEFAULT_ROW_HEIGHT;
      if (y >= currentY && y < currentY + rowHeight) break;
      currentY += rowHeight;
      row++;
    }

    // Validate coordinates
    if (isValidCoordinate(row, col, EXCEL_MAX_ROWS, EXCEL_MAX_COLS)) {
      setSelectedCell({ row, col });
      
      // Call parent callback
      if (onCellSelect) {
        const key = `${row}-${col}`;
        const cellInfo = cells.get(key);
        onCellSelect(
          row,
          col,
          cellInfo?.value || '',
          cellInfo?.formula,
          cellInfo?.isFormula || false
        );
      }
    }
  }, [viewport, scrollState, rowHeights, columnWidths, cells, onCellSelect]);

  // Performance monitoring component
  const PerformanceMonitor = () => (
    <div style={{
      position: 'absolute',
      top: 10,
      right: 10,
      background: 'rgba(0,0,0,0.8)',
      color: 'white',
      padding: '8px',
      borderRadius: '4px',
      fontSize: '11px',
      fontFamily: 'monospace',
      zIndex: 1000,
    }}>
      <div>Render: {renderMetrics.totalRenderTime.toFixed(1)}ms</div>
      <div>Cells: {renderMetrics.cellsRendered}</div>
      <div>Cache: {renderMetrics.cacheHitRate.toFixed(1)}%</div>
      <div>Memory: {renderMetrics.memoryUsage}</div>
      <div>Viewport: {viewport.startRow}-{viewport.endRow} × {viewport.startCol}-{viewport.endCol}</div>
    </div>
  );

  return (
    <div
      ref={containerRef}
      style={{
        width: '100%',
        height: '100%',
        position: 'relative',
        overflow: 'hidden',
      }}
    >
      {/* Scrollable container */}
      <div
        ref={scrollRef}
        style={{
          width: '100%',
          height: '100%',
          overflow: 'auto',
          position: 'absolute',
        }}
        onScroll={handleScroll}
      >
        {/* Virtual content area to enable scrolling */}
        <div
          style={{
            width: totalWidth + ROW_HEADER_WIDTH,
            height: totalHeight + HEADER_HEIGHT,
            position: 'relative',
          }}
        />
      </div>

      {/* Canvas for high-performance rendering */}
      <canvas
        ref={canvasRef}
        style={{
          position: 'absolute',
          top: 0,
          left: 0,
          pointerEvents: 'auto',
          cursor: 'cell',
        }}
        onClick={handleCellClick}
      />

      {/* Performance monitor (development only) */}
      {process.env.NODE_ENV === 'development' && <PerformanceMonitor />}
    </div>
  );
}
