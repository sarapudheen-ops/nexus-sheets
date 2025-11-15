/**
 * Coordinate System Utilities for Nexus Sheets
 * 
 * This module provides consistent coordinate conversion between:
 * - Excel-style references (A1, B2, etc.) - 1-based
 * - Internal grid coordinates (0-based)
 * - Display coordinates (1-based for users)
 */

export interface CellCoordinate {
  row: number;
  col: number;
}

export interface ExcelReference {
  col: string;
  row: number;
}

/**
 * Convert column index (0-based) to Excel column letters (A, B, ..., Z, AA, AB, ...)
 */
export function colIndexToLetter(colIndex: number): string {
  if (colIndex < 0) {
    throw new Error(`Invalid column index: ${colIndex}. Must be >= 0`);
  }

  let result = '';
  let col = colIndex + 1; // Convert to 1-based for calculation

  while (col > 0) {
    col -= 1;
    result = String.fromCharCode(65 + (col % 26)) + result;
    col = Math.floor(col / 26);
  }

  return result;
}

/**
 * Convert Excel column letters (A, B, ..., Z, AA, AB, ...) to column index (0-based)
 */
export function colLetterToIndex(letters: string): number {
  if (!letters || !/^[A-Za-z]+$/.test(letters)) {
    throw new Error(`Invalid column letters: ${letters}`);
  }

  let col = 0;
  const upperLetters = letters.toUpperCase();
  
  for (let i = 0; i < upperLetters.length; i++) {
    const charCode = upperLetters.charCodeAt(i) - 65; // A=0, B=1, etc.
    col = col * 26 + charCode + 1;
  }
  
  return col - 1; // Convert back to 0-based
}

/**
 * Convert internal coordinates (0-based) to Excel reference (A1, B2, etc.)
 */
export function coordsToExcelRef(row: number, col: number): string {
  if (row < 0 || col < 0) {
    throw new Error(`Invalid coordinates: row=${row}, col=${col}. Must be >= 0`);
  }

  const colLetter = colIndexToLetter(col);
  const rowNumber = row + 1; // Convert to 1-based for display
  
  return `${colLetter}${rowNumber}`;
}

/**
 * Parse Excel reference (A1, B2, etc.) to internal coordinates (0-based)
 */
export function excelRefToCoords(ref: string): CellCoordinate {
  if (!ref || typeof ref !== 'string') {
    throw new Error(`Invalid cell reference: ${ref}`);
  }

  // Remove $ signs for absolute references
  const cleanRef = ref.replace(/\$/g, '').trim().toUpperCase();
  
  // Match pattern: letters followed by numbers
  const match = cleanRef.match(/^([A-Z]+)(\d+)$/);
  if (!match) {
    throw new Error(`Invalid cell reference format: ${ref}`);
  }

  const [, colLetters, rowStr] = match;
  
  try {
    const col = colLetterToIndex(colLetters);
    const row = parseInt(rowStr, 10);
    
    if (row < 1) {
      throw new Error(`Invalid row number: ${row}. Must be >= 1`);
    }
    
    return {
      row: row - 1, // Convert to 0-based
      col: col
    };
  } catch (error) {
    throw new Error(`Failed to parse cell reference ${ref}: ${error}`);
  }
}

/**
 * Parse Excel range (A1:B10) to coordinate bounds
 */
export function parseExcelRange(range: string): {
  startRow: number;
  startCol: number;
  endRow: number;
  endCol: number;
} {
  if (!range || typeof range !== 'string') {
    throw new Error(`Invalid range: ${range}`);
  }

  const parts = range.split(':');
  if (parts.length !== 2) {
    throw new Error(`Invalid range format: ${range}. Expected format: A1:B10`);
  }

  const startCoords = excelRefToCoords(parts[0]);
  const endCoords = excelRefToCoords(parts[1]);

  return {
    startRow: Math.min(startCoords.row, endCoords.row),
    startCol: Math.min(startCoords.col, endCoords.col),
    endRow: Math.max(startCoords.row, endCoords.row),
    endCol: Math.max(startCoords.col, endCoords.col)
  };
}

/**
 * Convert coordinate bounds to Excel range string
 */
export function coordsToExcelRange(
  startRow: number,
  startCol: number,
  endRow: number,
  endCol: number
): string {
  const startRef = coordsToExcelRef(startRow, startCol);
  const endRef = coordsToExcelRef(endRow, endCol);
  return `${startRef}:${endRef}`;
}

/**
 * Validate if coordinates are within valid bounds
 */
export function isValidCoordinate(row: number, col: number, maxRows = 1048576, maxCols = 16384): boolean {
  return row >= 0 && col >= 0 && row < maxRows && col < maxCols;
}

/**
 * Get the next cell coordinate in a given direction
 */
export function getNextCell(
  row: number, 
  col: number, 
  direction: 'up' | 'down' | 'left' | 'right',
  maxRows = 1048576,
  maxCols = 16384
): CellCoordinate | null {
  let newRow = row;
  let newCol = col;

  switch (direction) {
    case 'up':
      newRow = row - 1;
      break;
    case 'down':
      newRow = row + 1;
      break;
    case 'left':
      newCol = col - 1;
      break;
    case 'right':
      newCol = col + 1;
      break;
  }

  if (isValidCoordinate(newRow, newCol, maxRows, maxCols)) {
    return { row: newRow, col: newCol };
  }

  return null;
}

/**
 * Calculate the distance between two cells
 */
export function getCellDistance(
  row1: number, col1: number,
  row2: number, col2: number
): { rowDiff: number; colDiff: number; totalCells: number } {
  const rowDiff = Math.abs(row2 - row1);
  const colDiff = Math.abs(col2 - col1);
  const totalCells = (rowDiff + 1) * (colDiff + 1);

  return { rowDiff, colDiff, totalCells };
}

/**
 * Check if a coordinate is within a range
 */
export function isCoordinateInRange(
  row: number,
  col: number,
  startRow: number,
  startCol: number,
  endRow: number,
  endCol: number
): boolean {
  return row >= startRow && row <= endRow && col >= startCol && col <= endCol;
}

/**
 * Normalize a range to ensure start <= end
 */
export function normalizeRange(
  startRow: number,
  startCol: number,
  endRow: number,
  endCol: number
): { startRow: number; startCol: number; endRow: number; endCol: number } {
  return {
    startRow: Math.min(startRow, endRow),
    startCol: Math.min(startCol, endCol),
    endRow: Math.max(startRow, endRow),
    endCol: Math.max(startCol, endCol)
  };
}

/**
 * Convert screen coordinates to cell coordinates (for virtual scrolling)
 */
export function screenToCellCoords(
  screenX: number,
  screenY: number,
  cellWidth: number,
  cellHeight: number,
  scrollLeft: number,
  scrollTop: number,
  headerWidth: number,
  headerHeight: number
): CellCoordinate {
  const adjustedX = screenX - headerWidth + scrollLeft;
  const adjustedY = screenY - headerHeight + scrollTop;

  const col = Math.floor(adjustedX / cellWidth);
  const row = Math.floor(adjustedY / cellHeight);

  return {
    row: Math.max(0, row),
    col: Math.max(0, col)
  };
}

/**
 * Convert cell coordinates to screen coordinates (for virtual scrolling)
 */
export function cellToScreenCoords(
  row: number,
  col: number,
  cellWidth: number,
  cellHeight: number,
  scrollLeft: number,
  scrollTop: number,
  headerWidth: number,
  headerHeight: number
): { x: number; y: number } {
  const x = col * cellWidth - scrollLeft + headerWidth;
  const y = row * cellHeight - scrollTop + headerHeight;

  return { x, y };
}

// Export commonly used constants
export const EXCEL_CONSTANTS = {
  MAX_ROWS: 1048576,
  MAX_COLS: 16384,
  MAX_COL_LETTER: 'XFD', // Column 16384
  FIRST_COL: 'A',
  FIRST_ROW: 1
} as const;
