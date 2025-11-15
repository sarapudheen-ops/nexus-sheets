import { useState, useEffect, useCallback, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useVirtualizer } from "@tanstack/react-virtual";
import Sparkline from "./Sparkline";
import { CellData, CellFormat, ConditionalFormatResult, ValidationConfig, Comment, FreezePane, Hyperlink, Sparkline as SparklineType } from "../types";
import HyperlinkDialog from "./HyperlinkDialog";
import { colIndexToLetter, isValidCoordinate, EXCEL_CONSTANTS } from "../utils/coordinates";

// Define the props interface for the Grid component
interface GridProps {
  sheetId: string;
  onCellSelect?: (row: number, col: number, value: string, formula?: string, isFormula?: boolean) => void;
}

// Define grid constants (Excel-compatible scale)
const TOTAL_ROWS = EXCEL_CONSTANTS.MAX_ROWS; // Full Excel compatibility: 1,048,576 rows
const TOTAL_COLS = EXCEL_CONSTANTS.MAX_COLS; // Full Excel compatibility: 16,384 columns
const ROW_HEIGHT = 22;   // Height of each row in pixels (was 25)
const COLUMN_WIDTH = 88; // Width of each column in pixels (was 100)
const HEADER_HEIGHT = 24; // Height of column header in pixels (was 30)
const ROW_HEADER_WIDTH = 40; // Width of row header in pixels (was 50)

interface CellInfo {
  value: string;
  formula?: string;
  isFormula: boolean;
  format?: CellFormat;
  conditionalFormat?: ConditionalFormatResult;
  validation?: ValidationConfig;
  comment?: Comment;
  hyperlink?: Hyperlink;
  sparkline?: SparklineType;
  locked?: boolean;
}

export default function Grid({ sheetId, onCellSelect }: GridProps) {
  const [cells, setCells] = useState<Map<string, CellInfo>>(new Map());
  const [editingCell, setEditingCell] = useState<string | null>(null);
  const [selectedCell, setSelectedCell] = useState<{ row: number; col: number } | null>(null);
  const [selectedRange, setSelectedRange] = useState<{ startRow: number; startCol: number; endRow: number; endCol: number } | null>(null);
  const [clipboardRange, setClipboardRange] = useState<{ startRow: number; startCol: number; endRow: number; endCol: number; isCut: boolean } | null>(null);
  const [, setValidationError] = useState<string | null>(null);
  const [showDropdown, setShowDropdown] = useState(false);
  const [filteredRows] = useState<Set<number>>(new Set());
  const [, setShowSortMenu] = useState<{ col: number; x: number; y: number } | null>(null);
  const [, setShowFilterMenu] = useState<{ col: number; x: number; y: number } | null>(null);
  const [showRowContextMenu, setShowRowContextMenu] = useState<{ row: number; x: number; y: number } | null>(null);
  const [showColumnContextMenu, setShowColumnContextMenu] = useState<{ col: number; x: number; y: number } | null>(null);
  const [showCellContextMenu, setShowCellContextMenu] = useState<{ row: number; col: number; x: number; y: number } | null>(null);
  const [hiddenRows, setHiddenRows] = useState<Set<number>>(new Set());
  const [hiddenColumns, setHiddenColumns] = useState<Set<number>>(new Set());
  const [columnWidths, setColumnWidths] = useState<Map<number, number>>(new Map());
  const [rowHeights, setRowHeights] = useState<Map<number, number>>(new Map());
  const [, setResizingColumn] = useState<number | null>(null);
  const [, setResizingRow] = useState<number | null>(null);
  const [, setResizeStartX] = useState<number>(0);
  const [, setResizeStartY] = useState<number>(0);
  const [, setResizeStartWidth] = useState<number>(0);
  const [, setResizeStartHeight] = useState<number>(0);
  const [freezePanes, setFreezePanes] = useState<FreezePane | null>(null);
  const [isHyperlinkDialogOpen, setIsHyperlinkDialogOpen] = useState(false);
  const [hyperlinkDialogCell, setHyperlinkDialogCell] = useState<{ row: number; col: number } | null>(null);
  const [sparklineData, setSparklineData] = useState<Map<string, number[]>>(new Map());
  const [lockedCells] = useState<Set<string>>(new Set());
  // Drag selection state
  const [isDragging, setIsDragging] = useState(false);
  const [dragStart, setDragStart] = useState<{ row: number; col: number } | null>(null);
  const [showFillOptions, setShowFillOptions] = useState<{ x: number; y: number; range: { startRow: number; startCol: number; endRow: number; endCol: number }; direction: "down" | "right" } | null>(null);
  const dropdownRef = useRef<HTMLDivElement>(null);
  const sortMenuRef = useRef<HTMLDivElement>(null);
  const filterMenuRef = useRef<HTMLDivElement>(null);
  const rowContextMenuRef = useRef<HTMLDivElement>(null);
  const columnContextMenuRef = useRef<HTMLDivElement>(null);
  const cellContextMenuRef = useRef<HTMLDivElement>(null);
  const fillOptionsRef = useRef<HTMLDivElement>(null);
  const scrollRef = useRef<HTMLDivElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);

  // Load freeze panes configuration
  useEffect(() => {
    const loadFreezePanes = async () => {
      try {
        const freezeConfig = await invoke<FreezePane | null>(
          "get_freeze_panes",
          { sheetId }
        );
        setFreezePanes(freezeConfig);
      } catch (error) {
        console.warn("Failed to load freeze panes:", error);
      }
    };

    loadFreezePanes();
  }, [sheetId]);

  // Global mouse up handler to stop dragging
  useEffect(() => {
    const handleGlobalMouseUp = () => {
      if (isDragging) {
        setIsDragging(false);
        setDragStart(null);
      }
    };

    document.addEventListener('mouseup', handleGlobalMouseUp);

    return () => {
      document.removeEventListener('mouseup', handleGlobalMouseUp);
    };
  }, [isDragging]);

  // Close fill options when clicking outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (fillOptionsRef.current && !fillOptionsRef.current.contains(event.target as Node)) {
        setShowFillOptions(null);
      }
    };

    document.addEventListener("mousedown", handleClickOutside);
    return () => {
      document.removeEventListener("mousedown", handleClickOutside);
    };
  }, []);

  const loadData = useCallback(
    async (startRow: number, endRow: number) => {
      try {
        // Validate and clamp coordinates
        const validStartRow = Math.max(0, Math.min(startRow, TOTAL_ROWS - 1));
        const validEndRow = Math.max(validStartRow, Math.min(endRow, TOTAL_ROWS - 1));
        
        if (!isValidCoordinate(validStartRow, 0, TOTAL_ROWS, TOTAL_COLS) || 
            !isValidCoordinate(validEndRow, 0, TOTAL_ROWS, TOTAL_COLS)) {
          console.warn('Invalid row range for data loading:', { startRow, endRow, validStartRow, validEndRow });
          return;
        }

        // PERFORMANCE OPTIMIZATION: Load all data in parallel batches instead of per-cell
        const [data, conditionalFormats, validations, comments] = await Promise.all([
          // Main cell data
          invoke<CellData[]>("get_sheet_data", {
            sheetId,
            startRow: validStartRow,
            endRow: validEndRow,
          }),
          // Batch load conditional formats for the range
          invoke<ConditionalFormatResult[]>("get_conditional_formats_range", {
            sheetId,
            startRow: validStartRow,
            endRow: validEndRow,
            startCol: 0,
            endCol: TOTAL_COLS - 1,
          }).catch(() => []), // Fallback to empty array if not implemented
          // Batch load validations for the range  
          invoke<ValidationConfig[]>("get_validations_range", {
            sheetId,
            startRow: validStartRow,
            endRow: validEndRow,
            startCol: 0,
            endCol: TOTAL_COLS - 1,
          }).catch(() => []), // Fallback to empty array if not implemented
          // Batch load comments for the range
          invoke<Comment[]>("get_comments_range", {
            sheetId,
            startRow: validStartRow,
            endRow: validEndRow,
            startCol: 0,
            endCol: TOTAL_COLS - 1,
          }).catch(() => []), // Fallback to empty array if not implemented
        ]);

        // Create lookup maps for O(1) access
        const formatMap = new Map<string, ConditionalFormatResult>();
        const validationMap = new Map<string, ValidationConfig>();
        const commentMap = new Map<string, Comment>();

        conditionalFormats.forEach(format => {
          if (format.row !== undefined && format.col !== undefined) {
            formatMap.set(`${format.row}-${format.col}`, format);
          }
        });

        validations.forEach(validation => {
          if (validation.row !== undefined && validation.col !== undefined) {
            validationMap.set(`${validation.row}-${validation.col}`, validation);
          }
        });

        comments.forEach(comment => {
          if (comment.row !== undefined && comment.col !== undefined) {
            commentMap.set(`${comment.row}-${comment.col}`, comment);
          }
        });

        const newCells = new Map(cells);

        // Process cell data with O(1) lookups instead of individual API calls
        for (const cell of data) {
          const key = `${cell.row}-${cell.col}`;

          // Handle sparkline data (only if needed)
          if (cell.sparkline) {
            try {
              const sData = await invoke<number[]>("get_sparkline_data", {
                sheetId,
                dataRange: cell.sparkline.data_range,
              });
              const newSparklineData = new Map(sparklineData);
              newSparklineData.set(key, sData);
              setSparklineData(newSparklineData);
            } catch (error) {
              console.warn("Failed to get sparkline data:", error);
            }
          }

          newCells.set(key, {
            value: cell.value,
            formula: cell.formula,
            isFormula: cell.is_formula,
            format: cell.format,
            conditionalFormat: formatMap.get(key),
            validation: validationMap.get(key),
            comment: commentMap.get(key),
            hyperlink: cell.hyperlink,
            sparkline: cell.sparkline,
            locked: undefined, // We'll handle this on-demand for performance
          });
        }

        setCells(newCells);
      } catch (error) {
        console.error("Failed to load data:", error);
      }
    },
    [sheetId]
  );

  const rowVirtualizer = useVirtualizer({
    count: TOTAL_ROWS,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: 20, // Increased overscan for smoother scrolling with large datasets
    scrollBehavior: 'auto', // Optimize for performance
  });

  // Ensure initial visible data is loaded before any scroll occurs
  useEffect(() => {
    // Load larger initial dataset for better UX with Excel-scale grid
    const start = 0;
    const end = Math.min(TOTAL_ROWS - 1, 200); // Load 200 rows initially instead of 100
    loadData(start, end);
  }, [sheetId, loadData]);

  // Debounce data loading to avoid excessive API calls during rapid scrolling
  useEffect(() => {
    const visibleRows = rowVirtualizer.getVirtualItems();
    if (visibleRows.length > 0) {
      const start = visibleRows[0].index;
      const end = visibleRows[visibleRows.length - 1].index;

      // Create a debounced version of loadData with optimized timing
      const timeoutId = setTimeout(() => {
        loadData(start, end);
      }, 50); // Reduced to 50ms for better responsiveness with batch loading

      // Cleanup function to cancel the timeout if the effect runs again quickly
      return () => clearTimeout(timeoutId);
    }
  }, [rowVirtualizer.getVirtualItems(), loadData]);

  // Close menus when clicking outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (sortMenuRef.current && !sortMenuRef.current.contains(event.target as Node)) {
        setShowSortMenu(null);
      }
      if (filterMenuRef.current && !filterMenuRef.current.contains(event.target as Node)) {
        setShowFilterMenu(null);
      }
      if (rowContextMenuRef.current && !rowContextMenuRef.current.contains(event.target as Node)) {
        setShowRowContextMenu(null);
      }
      if (columnContextMenuRef.current && !columnContextMenuRef.current.contains(event.target as Node)) {
        setShowColumnContextMenu(null);
      }
      if (cellContextMenuRef.current && !cellContextMenuRef.current.contains(event.target as Node)) {
        setShowCellContextMenu(null);
      }
    };

    document.addEventListener("mousedown", handleClickOutside);
    return () => {
      document.removeEventListener("mousedown", handleClickOutside);
    };
  }, []);

  // Helper function to get cell style based on formatting
  const getCellStyle = (cellInfo?: CellInfo): React.CSSProperties => {
    if (!cellInfo || !cellInfo.format) return {};
    
    const style: React.CSSProperties = {};
    
    if (cellInfo.format.text_format?.bold) style.fontWeight = 'bold';
    if (cellInfo.format.text_format?.italic) style.fontStyle = 'italic';
    if (cellInfo.format.text_format?.underline) style.textDecoration = 'underline';
    if (cellInfo.format.text_format?.color) style.color = cellInfo.format.text_format.color;
    if (cellInfo.format.background) style.backgroundColor = cellInfo.format.background;
    if (cellInfo.format.alignment?.horizontal) style.textAlign = cellInfo.format.alignment.horizontal.toLowerCase() as 'left' | 'center' | 'right' | 'justify';
    if (cellInfo.format.alignment?.vertical) style.verticalAlign = cellInfo.format.alignment.vertical.toLowerCase() as 'top' | 'middle' | 'bottom';
    
    return style;
  };

  // Helper function to update a cell
  const updateCell = async (row: number, col: number, value: string) => {
    try {
      // Validate the cell if it has validation
      const cellKey = `${row}-${col}`;
      const cellInfo = cells.get(cellKey);
      if (cellInfo?.validation) {
        const isValid = await invoke<boolean>("validate_cell", {
          sheetId,
          row,
          col,
          value
        });
        
        if (!isValid) {
          const validationMessage = await invoke<string>("get_validation_message", {
            sheetId,
            row,
            col
          });
          setValidationError(validationMessage);
          return;
        } else {
          setValidationError(null);
        }
      }

      // Update the cell value
      const newCells = new Map(cells);
      const existingCell = newCells.get(cellKey);
      
      if (existingCell) {
        newCells.set(cellKey, {
          ...existingCell,
          value,
          isFormula: value.trim().startsWith("="),
          formula: value.trim().startsWith("=") ? value : undefined
        });
      } else {
        newCells.set(cellKey, {
          value,
          isFormula: value.trim().startsWith("="),
          formula: value.trim().startsWith("=") ? value : undefined
        } as CellInfo);
      }
      
      setCells(newCells);

      // Save to backend
      await invoke("update_cell", {
        sheetId,
        row,
        col,
        value
      });
    
    } catch (error) {
      console.error("Failed to update cell:", error);
      setValidationError("Failed to update cell");
    }
  };

  // Handle hyperlink click
  const handleHyperlinkClick = async (e: React.MouseEvent, hyperlink: Hyperlink | undefined) => {
    if (!hyperlink) return;
    
    e.preventDefault();
    
    try {
      if (hyperlink.link_type && 'Url' in hyperlink.link_type) {
        window.open(hyperlink.link_type.Url, '_blank');
      } else if (hyperlink.link_type && 'Email' in hyperlink.link_type) {
        window.open(`mailto:${hyperlink.link_type.Email}`, '_blank');
      } else if (hyperlink.link_type && 'CellReference' in hyperlink.link_type) {
        // Handle cell reference navigation
        console.log("Navigating to cell reference:", hyperlink.link_type.CellReference);
      } else if (hyperlink.link_type && 'SheetReference' in hyperlink.link_type) {
        // Handle sheet reference navigation
        console.log("Navigating to sheet reference:", hyperlink.link_type.SheetReference);
      }
    } catch (error) {
      console.error("Failed to handle hyperlink:", error);
    }
  };

  // Handle hyperlink hover
  const handleHyperlinkHover = (e: React.MouseEvent, hyperlink: Hyperlink | undefined) => {
    if (!hyperlink) return;
    
    if (hyperlink.link_type && 'Url' in hyperlink.link_type) {
      const target = e.currentTarget as HTMLElement;
      target.style.cursor = 'pointer';
    }
  };

  // Handle auto-fit columns
  const handleAutoFitColumns = async (startCol: number, endCol: number) => {
    try {
      for (let col = startCol; col <= endCol; col++) {
        // Calculate optimal width based on content
        let maxWidth = 0;
        const visibleRows = rowVirtualizer.getVirtualItems();
        
        for (const virtualRow of visibleRows) {
          const cellKey = `${virtualRow.index}-${col}`;
          const cellInfo = cells.get(cellKey);
          if (cellInfo) {
            // In a real implementation, calculate width based on content
            const contentWidth = Math.min((cellInfo.value?.length || 0) * 8, 300);
            maxWidth = Math.max(maxWidth, contentWidth, 50);
          }
        }
        
        if (maxWidth > 0) {
          const newColumnWidths = new Map(columnWidths);
          newColumnWidths.set(col, Math.max(maxWidth + 10, COLUMN_WIDTH));
          setColumnWidths(newColumnWidths);
        }
      }
      
      // Update backend
      await invoke("auto_fit_columns", {
        sheetId,
        startCol,
        endCol
      });
    } catch (error) {
      console.error("Failed to auto-fit columns:", error);
    }
  };

  // Handle auto-fit rows
  const handleAutoFitRows = async (startRow: number, endRow: number) => {
    try {
      for (let row = startRow; row <= endRow; row++) {
        // Calculate optimal height based on content
        let maxHeight = ROW_HEIGHT;
        for (let col = 0; col < TOTAL_COLS; col++) {
          const cellKey = `${row}-${col}`;
          const cellInfo = cells.get(cellKey);
          if (cellInfo) {
            // In a real implementation, calculate height based on content
            const contentHeight = Math.ceil((cellInfo.value?.length || 0) / 10) * 20;
            maxHeight = Math.max(maxHeight, contentHeight, ROW_HEIGHT);
          }
        }
        
        if (maxHeight > ROW_HEIGHT) {
          const newRowHeights = new Map(rowHeights);
          newRowHeights.set(row, maxHeight);
          setRowHeights(newRowHeights);
        }
      }
      
      // Update backend
      await invoke("auto_fit_rows", {
        sheetId,
        startRow,
        endRow
      });
    } catch (error) {
      console.error("Failed to auto-fit rows:", error);
    }
  };

  // Handle fill down
  const handleFillDown = async (range: { startRow: number; startCol: number; endRow: number; endCol: number }) => {
    try {
      // Get source values
      const sourceValues: string[] = [];
      for (let col = range.startCol; col <= range.endCol; col++) {
        const sourceCellKey = `${range.startRow}-${col}`;
        const sourceCell = cells.get(sourceCellKey);
        sourceValues.push(sourceCell?.value || "");
      }
      
      // Fill down to target cells
      for (let row = range.startRow + 1; row <= range.endRow; row++) {
        for (let col = range.startCol; col <= range.endCol; col++) {
          const targetCellKey = `${row}-${col}`;
          const value = sourceValues[col - range.startCol];
          
          // Update local state
          const newCells = new Map(cells);
          const existingCell = newCells.get(targetCellKey);
          if (existingCell) {
            newCells.set(targetCellKey, {
              ...existingCell,
              value,
              isFormula: value.trim().startsWith("="),
              formula: value.trim().startsWith("=") ? value : undefined
            });
          } else {
            newCells.set(targetCellKey, {
              value,
              isFormula: value.trim().startsWith("="),
              formula: value.trim().startsWith("=") ? value : undefined
            } as CellInfo);
          }
          setCells(newCells);
          
          // Save to backend
          await invoke("update_cell", {
            sheetId,
            row,
            col,
            value
          });
        }
      }
    } catch (error) {
      console.error("Failed to fill down:", error);
    }
  };

  // Handle fill right
  const handleFillRight = async (range: { startRow: number; startCol: number; endRow: number; endCol: number }) => {
    try {
      // Get source values
      const sourceValues: string[] = [];
      for (let row = range.startRow; row <= range.endRow; row++) {
        const sourceCellKey = `${row}-${range.startCol}`;
        const sourceCell = cells.get(sourceCellKey);
        sourceValues.push(sourceCell?.value || "");
      }
      
      // Fill right to target cells
      for (let col = range.startCol + 1; col <= range.endCol; col++) {
        for (let row = range.startRow; row <= range.endRow; row++) {
          const targetCellKey = `${row}-${col}`;
          const value = sourceValues[row - range.startRow];
          
          // Update local state
          const newCells = new Map(cells);
          const existingCell = newCells.get(targetCellKey);
          if (existingCell) {
            newCells.set(targetCellKey, {
              ...existingCell,
              value,
              isFormula: value.trim().startsWith("="),
              formula: value.trim().startsWith("=") ? value : undefined
            });
          } else {
            newCells.set(targetCellKey, {
              value,
              isFormula: value.trim().startsWith("="),
              formula: value.trim().startsWith("=") ? value : undefined
            } as CellInfo);
          }
          setCells(newCells);
          
          // Save to backend
          await invoke("update_cell", {
            sheetId,
            row,
            col,
            value
          });
        }
      }
    } catch (error) {
      console.error("Failed to fill right:", error);
    }
  };

  // Handle insert rows
  const handleInsertRows = async (startRow: number, count: number) => {
    try {
      // Update backend
      await invoke("insert_rows", {
        sheetId,
        startRow,
        count
      });
      
      // Update local state to reflect the insertion
      setHiddenRows(prev => new Set(prev));
      
      // Reload data after insertion
      const visibleRows = rowVirtualizer.getVirtualItems();
      if (visibleRows.length > 0) {
        const firstVisible = visibleRows[0].index;
        const lastVisible = visibleRows[visibleRows.length - 1].index;
        await loadData(firstVisible, Math.min(lastVisible + count, TOTAL_ROWS - 1));
      }
    } catch (error) {
      console.error("Failed to insert rows:", error);
    }
  };

  // Handle insert columns
  const handleInsertColumns = async (startCol: number, count: number) => {
    try {
      // Update backend
      await invoke("insert_columns", {
        sheetId,
        startCol,
        count
      });
      
      // Update local state to reflect the insertion
      setHiddenColumns(prev => new Set(prev));
      
      // Reload data after insertion
      const visibleRows = rowVirtualizer.getVirtualItems();
      if (visibleRows.length > 0) {
        const firstVisible = visibleRows[0].index;
        const lastVisible = visibleRows[visibleRows.length - 1].index;
        await loadData(firstVisible, lastVisible);
      }
    } catch (error) {
      console.error("Failed to insert columns:", error);
    }
  };

  // Handle delete rows
  const handleDeleteRows = async (startRow: number, count: number) => {
    try {
      // Update backend
      await invoke("delete_rows", {
        sheetId,
        startRow,
        count
      });
      
      // Update local state to reflect the deletion
      const newCells = new Map(cells);
      for (let r = startRow; r < startRow + count && r < TOTAL_ROWS; r++) {
        for (let c = 0; c < TOTAL_COLS; c++) {
          newCells.delete(`${r}-${c}`);
        }
      }
      setCells(newCells);
      
      // Update hidden rows if necessary
      setHiddenRows(prev => {
        const newSet = new Set(prev);
        for (let r = startRow; r < startRow + count && r < TOTAL_ROWS; r++) {
          newSet.delete(r);
        }
        return newSet;
      });
    } catch (error) {
      console.error("Failed to delete rows:", error);
    }
  };

  // Handle delete columns
  const handleDeleteColumns = async (startCol: number, count: number) => {
    try {
      // Update backend
      await invoke("delete_columns", {
        sheetId,
        startCol,
        count
      });
      
      // Update local state to reflect the deletion
      const newCells = new Map(cells);
      for (let r = 0; r < TOTAL_ROWS; r++) {
        for (let c = startCol; c < startCol + count && c < TOTAL_COLS; c++) {
          newCells.delete(`${r}-${c}`);
        }
      }
      setCells(newCells);
      
      // Update hidden columns if necessary
      setHiddenColumns(prev => {
        const newSet = new Set(prev);
        for (let c = startCol; c < startCol + count && c < TOTAL_COLS; c++) {
          newSet.delete(c);
        }
        return newSet;
      });
    } catch (error) {
      console.error("Failed to delete columns:", error);
    }
  };

  // Handle clipboard operations
  const handleCopy = async () => {
    if (!selectedRange && !selectedCell) return;
    
    try {
      let range = selectedRange;
      if (!range && selectedCell) {
        range = {
          startRow: selectedCell.row,
          startCol: selectedCell.col,
          endRow: selectedCell.row,
          endCol: selectedCell.col
        };
      }
      
      if (range) {
        setClipboardRange({
          ...range,
          isCut: false
        });
        
        // Copy data to clipboard using the backend
        const data = await invoke<string[][]>("copy_range", {
          sheetId,
          startRow: range.startRow,
          startCol: range.startCol, 
          endRow: range.endRow,
          endCol: range.endCol
        });
        
        // In a real browser environment, you'd use navigator.clipboard.writeText
        // For now, we'll just store it in state
        console.log("Copied data:", data);
      }
    } catch (error) {
      console.error("Failed to copy:", error);
    }
  };

  const handleCut = async () => {
    if (!selectedRange && !selectedCell) return;
    
    try {
      let range = selectedRange;
      if (!range && selectedCell) {
        range = {
          startRow: selectedCell.row,
          startCol: selectedCell.col,
          endRow: selectedCell.row,
          endCol: selectedCell.col
        };
      }
      
      if (range) {
        setClipboardRange({
          ...range,
          isCut: true
        });
      }
    } catch (error) {
      console.error("Failed to cut:", error);
    }
  };

  const handlePaste = async () => {
    if (!clipboardRange || !selectedCell) return;
    
    try {
      const pasteStartRow = selectedCell.row;
      const pasteStartCol = selectedCell.col;
      const rangeRows = clipboardRange.endRow - clipboardRange.startRow + 1;
      const rangeCols = clipboardRange.endCol - clipboardRange.startCol + 1;
      
      // Paste data from backend
      await invoke("paste_range", {
        sheetId,
        sourceStartRow: clipboardRange.startRow,
        sourceStartCol: clipboardRange.startCol,
        destStartRow: pasteStartRow,
        destStartCol: pasteStartCol,
        rows: rangeRows,
        cols: rangeCols,
        isCut: clipboardRange.isCut
      });
      
      // If it was a cut operation, clear the clipboard range
      if (clipboardRange.isCut) {
        setClipboardRange(null);
      }
      
      // Reload data in the relevant area
      const visibleRows = rowVirtualizer.getVirtualItems();
      if (visibleRows.length > 0) {
        const firstVisible = visibleRows[0].index;
        const lastVisible = visibleRows[visibleRows.length - 1].index;
        await loadData(Math.min(firstVisible, pasteStartRow), 
                      Math.max(lastVisible, pasteStartRow + rangeRows - 1));
      }
    } catch (error) {
      console.error("Failed to paste:", error);
    }
  };

  // Keyboard navigation and shortcuts
  useEffect(() => {
    const handleKeyDown = async (e: KeyboardEvent) => {
      // Only handle shortcuts when not editing a cell
      if (editingCell) return;

      // Arrow key navigation
      if (selectedCell) {
        let newRow = selectedCell.row;
        let newCol = selectedCell.col;

        switch (e.key) {
          case "ArrowUp":
            e.preventDefault();
            newRow = Math.max(0, selectedCell.row - 1);
            break;
          case "ArrowDown":
            e.preventDefault();
            newRow = Math.min(TOTAL_ROWS - 1, selectedCell.row + 1);
            break;
          case "ArrowLeft":
            e.preventDefault();
            newCol = Math.max(0, selectedCell.col - 1);
            break;
          case "ArrowRight":
            e.preventDefault();
            newCol = Math.min(TOTAL_COLS - 1, selectedCell.col + 1);
            break;
          case "Tab":
            e.preventDefault();
            if (e.shiftKey) {
              // Shift+Tab moves left
              newCol = Math.max(0, selectedCell.col - 1);
            } else {
              // Tab moves right
              newCol = Math.min(TOTAL_COLS - 1, selectedCell.col + 1);
            }
            break;
          case "Enter":
            e.preventDefault();
            if (e.shiftKey) {
              // Shift+Enter moves up
              newRow = Math.max(0, selectedCell.row - 1);
            } else {
              // Enter moves down
              newRow = Math.min(TOTAL_ROWS - 1, selectedCell.row + 1);
            }
            break;
          case "F2":
            e.preventDefault();
            // Enter edit mode
            setEditingCell(`${selectedCell.row}-${selectedCell.col}`);
            return;
          case "Delete":
            e.preventDefault();
            // Clear cell contents
            if (selectedCell) {
              // Update the cell with empty value
              await updateCell(selectedCell.row, selectedCell.col, "");
            }
            return;
          case "d":
          case "D":
            if (e.ctrlKey || e.metaKey) {
              e.preventDefault();
              // Ctrl+D to fill down
              if (selectedRange) {
                // Fill down from the top part of the range to the bottom
                await handleFillDown(selectedRange);
              } else if (selectedCell) {
                // If no range is selected, fill down from current cell to the row below
                const range = {
                  startRow: selectedCell.row,
                  startCol: selectedCell.col,
                  endRow: selectedCell.row + 1,
                  endCol: selectedCell.col
                };
                await handleFillDown(range);
              }
            }
            return;
          case "r":
          case "R":
            if (e.ctrlKey || e.metaKey) {
              e.preventDefault();
              // Ctrl+R to fill right
              if (selectedRange) {
                // Fill right from the left part of the range to the right
                await handleFillRight(selectedRange);
              } else if (selectedCell) {
                // If no range is selected, fill right from current cell to the column to the right
                const range = {
                  startRow: selectedCell.row,
                  startCol: selectedCell.col,
                  endRow: selectedCell.row,
                  endCol: selectedCell.col + 1
                };
                await handleFillRight(range);
              }
            }
            return;
          case "End":
            if (e.ctrlKey || e.metaKey) {
              // Ctrl+End goes to bottom-right of data
              e.preventDefault();
              newRow = TOTAL_ROWS - 1;
              newCol = TOTAL_COLS - 1;
            } else if (e.shiftKey) {
              // Shift+End - extend selection to end of row
              e.preventDefault();
              if (selectedRange) {
                setSelectedRange({
                  ...selectedRange,
                  endCol: TOTAL_COLS - 1
                });
              } else if (selectedCell) {
                setSelectedRange({
                  startRow: selectedCell.row,
                  startCol: selectedCell.col,
                  endRow: selectedCell.row,
                  endCol: TOTAL_COLS - 1
                });
              }
            } else {
              // End key - go to end of row
              e.preventDefault();
              newCol = TOTAL_COLS - 1;
            }
            break;
          case "Home":
            if (e.ctrlKey || e.metaKey) {
              // Ctrl+Home goes to A1
              e.preventDefault();
              newRow = 0;
              newCol = 0;
            } else if (e.shiftKey) {
              // Shift+Home - extend selection to beginning of row
              e.preventDefault();
              if (selectedRange) {
                setSelectedRange({
                  ...selectedRange,
                  endCol: 0
                });
              } else if (selectedCell) {
                setSelectedRange({
                  startRow: selectedCell.row,
                  startCol: selectedCell.col,
                  endRow: selectedCell.row,
                  endCol: 0
                });
              }
            } else {
              // Home key - go to beginning of row
              e.preventDefault();
              newCol = 0;
            }
            break;
          case "a":
          case "A":
            if (e.ctrlKey || e.metaKey) {
              e.preventDefault();
              // Ctrl+A to select all cells
              setSelectedRange({
                startRow: 0,
                startCol: 0,
                endRow: TOTAL_ROWS - 1,
                endCol: TOTAL_COLS - 1
              });
              return;
            }
            break;
          case "b":
          case "B":
            if (e.ctrlKey || e.metaKey) {
              e.preventDefault();
              // Ctrl+B for bold formatting
              await toggleBoldFormat();
              return;
            }
            break;
          case "i":
          case "I":
            if (e.ctrlKey || e.metaKey) {
              e.preventDefault();
              // Ctrl+I for italic formatting
              await toggleItalicFormat();
              return;
            }
            break;
          case "u":
          case "U":
            if (e.ctrlKey || e.metaKey) {
              e.preventDefault();
              // Ctrl+U for underline formatting
              await toggleUnderlineFormat();
              return;
            }
            break;
          case " ":
            // Space bar - if on row/column header, might select entire row/column
            if (e.ctrlKey || e.metaKey) {
              // Could use this for special selection operations in the future
            }
            break;
          case "PageUp":
            e.preventDefault();
            // Move up by approximately the viewport height (about 10 rows as default, but can adjust)
            // For a more precise implementation, we'd calculate the actual visible rows
            const pageUpRow = Math.max(0, selectedCell.row - 10);
            newRow = pageUpRow;
            // Scroll to bring the new selection into view
            rowVirtualizer.scrollToIndex(pageUpRow, { align: "start" });
            break;
          case "PageDown":
            e.preventDefault();
            // Move down by approximately the viewport height (about 10 rows as default, but can adjust)
            const pageDownRow = Math.min(TOTAL_ROWS - 1, selectedCell.row + 10);
            newRow = pageDownRow;
            // Scroll to bring the new selection into view
            rowVirtualizer.scrollToIndex(pageDownRow, { align: "end" });
            break;
        }

        // Handle arrow keys for navigation and Ctrl+Arrow for data boundaries
        if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(e.key) && (e.ctrlKey || e.metaKey)) {
          e.preventDefault();
          // Find the actual data boundaries
          switch (e.key) {
            case "ArrowUp":
              // Find the first non-empty cell above, if none found, go to top row
              let foundUp = false;
              for (let r = selectedCell.row - 1; r >= 0; r--) {
                const cellKey = `${r}-${selectedCell.col}`;
                const cell = cells.get(cellKey);
                if (cell && cell.value && cell.value.trim() !== "") {
                  newRow = r;
                  foundUp = true;
                  break;
                }
              }
              if (!foundUp) newRow = 0;
              break;
            case "ArrowDown":
              // Find the first non-empty cell below, if none found, go to bottom row
              let foundDown = false;
              for (let r = selectedCell.row + 1; r < TOTAL_ROWS; r++) {
                const cellKey = `${r}-${selectedCell.col}`;
                const cell = cells.get(cellKey);
                if (cell && cell.value && cell.value.trim() !== "") {
                  newRow = r;
                  foundDown = true;
                  break;
                }
              }
              if (!foundDown) newRow = TOTAL_ROWS - 1;
              break;
            case "ArrowLeft":
              // Find the first non-empty cell to the left, if none found, go to column A
              let foundLeft = false;
              for (let c = selectedCell.col - 1; c >= 0; c--) {
                const cellKey = `${selectedCell.row}-${c}`;
                const cell = cells.get(cellKey);
                if (cell && cell.value && cell.value.trim() !== "") {
                  newCol = c;
                  foundLeft = true;
                  break;
                }
              }
              if (!foundLeft) newCol = 0;
              break;
            case "ArrowRight":
              // Find the first non-empty cell to the right, if none found, go to last column
              let foundRight = false;
              for (let c = selectedCell.col + 1; c < TOTAL_COLS; c++) {
                const cellKey = `${selectedCell.row}-${c}`;
                const cell = cells.get(cellKey);
                if (cell && cell.value && cell.value.trim() !== "") {
                  newCol = c;
                  foundRight = true;
                  break;
                }
              }
              if (!foundRight) newCol = TOTAL_COLS - 1;
              break;
          }
        }

        // Update selected cell
        if (newRow !== selectedCell.row || newCol !== selectedCell.col) {
          setSelectedCell({ row: newRow, col: newCol });
          // Ensure the new cell is visible in the virtualized view
          rowVirtualizer.scrollToIndex(newRow, { align: "auto" });
        }
      }

      // Handle clipboard operations
      if (e.ctrlKey || e.metaKey) {
        if (e.key === "c") {
          // Copy
          e.preventDefault();
          await handleCopy();
        } else if (e.key === "x") {
          // Cut
          e.preventDefault();
          await handleCut();
        } else if (e.key === "v") {
          // Paste
          e.preventDefault();
          await handlePaste();
        }
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => {
      window.removeEventListener("keydown", handleKeyDown);
    };
  }, [editingCell, selectedCell, selectedRange, rowVirtualizer]);

  // Helper functions for formatting
  const toggleBoldFormat = async () => {
    if (!selectedCell) return;

    try {
      // Get current format
      const currentFormat = await invoke<any>("get_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col
      });

      // Toggle bold
      const newFormat = {
        ...currentFormat,
        font_bold: !currentFormat?.font_bold
      };

      // Update format
      await invoke("set_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
        format: newFormat
      });

      // Update local state
      const cellKey = `${selectedCell.row}-${selectedCell.col}`;
      const newCells = new Map(cells);
      const cellInfo = newCells.get(cellKey);
      if (cellInfo) {
        newCells.set(cellKey, {
          ...cellInfo,
          format: newFormat
        });
        setCells(newCells);
      }
    } catch (error) {
      console.error("Failed to toggle bold:", error);
    }
  };

  const toggleItalicFormat = async () => {
    if (!selectedCell) return;

    try {
      // Get current format
      const currentFormat = await invoke<any>("get_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col
      });

      // Toggle italic
      const newFormat = {
        ...currentFormat,
        font_italic: !currentFormat?.font_italic
      };

      // Update format
      await invoke("set_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
        format: newFormat
      });

      // Update local state
      const cellKey = `${selectedCell.row}-${selectedCell.col}`;
      const newCells = new Map(cells);
      const cellInfo = newCells.get(cellKey);
      if (cellInfo) {
        newCells.set(cellKey, {
          ...cellInfo,
          format: newFormat
        });
        setCells(newCells);
      }
    } catch (error) {
      console.error("Failed to toggle italic:", error);
    }
  };

  const toggleUnderlineFormat = async () => {
    if (!selectedCell) return;

    try {
      // Get current format
      const currentFormat = await invoke<any>("get_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col
      });

      // Toggle underline
      const newFormat = {
        ...currentFormat,
        font_underline: !currentFormat?.font_underline
      };

      // Update format
      await invoke("set_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
        format: newFormat
      });

      // Update local state
      const cellKey = `${selectedCell.row}-${selectedCell.col}`;
      const newCells = new Map(cells);
      const cellInfo = newCells.get(cellKey);
      if (cellInfo) {
        newCells.set(cellKey, {
          ...cellInfo,
          format: newFormat
        });
        setCells(newCells);
      }
    } catch (error) {
      console.error("Failed to toggle underline:", error);
    }
  };

  // Get list values for dropdown if cell has validation
  const getListValues = (cellInfo?: CellInfo): string[] => {
    if (!cellInfo || !cellInfo.validation) return [];
    
    if (cellInfo.validation.rule && 
        typeof cellInfo.validation.rule === 'object' && 
        'List' in cellInfo.validation.rule) {
      return (cellInfo.validation.rule as any).List?.values || [];
    }
    
    return [];
  };

  // Handle fill down with specific fill type
  // eslint-disable-next-line @typescript-eslint/no-unused-vars

  // Handle fill right with specific fill type
  // eslint-disable-next-line @typescript-eslint/no-unused-vars

  // Main render
  return (
    <div 
      className="grid-container"
      ref={containerRef}
      style={{
        width: '100%',
        height: '100%',
        position: 'relative',
        outline: 'none',
        backgroundColor: '#1e1e1e',
        color: '#e0e0e0',
        display: 'flex',
        flexDirection: 'column',
      }}
    >
      {/* Column Headers */}
      <div style={{
        display: "flex",
        height: `${HEADER_HEIGHT}px`,
        position: "sticky",
        top: 0,
        zIndex: 10,
        backgroundColor: "#1a1a1a"
      }}>
        {/* Corner cell */}
        <div
          style={{
            width: `${ROW_HEADER_WIDTH}px`,
            height: `${HEADER_HEIGHT}px`,
            backgroundColor: "#2a2a2a",
            border: "1px solid #444",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            fontWeight: "bold",
            fontSize: "13px",
            position: "sticky",
            left: 0,
            zIndex: 12,
          }}
        />
        {/* Column headers */}
        {Array.from({ length: TOTAL_COLS }).map((_, colIndex) => {
          if (hiddenColumns.has(colIndex)) return null;
          
          const colWidth = columnWidths.get(colIndex) || COLUMN_WIDTH;
          const isFrozenColumn = freezePanes && colIndex < freezePanes.column;
          
          // Calculate left position for frozen columns
          let frozenLeft = ROW_HEADER_WIDTH;
          if (isFrozenColumn) {
            for (let i = 0; i < colIndex; i++) {
              if (!hiddenColumns.has(i)) {
                frozenLeft += columnWidths.get(i) || COLUMN_WIDTH;
              }
            }
          }

          const isFinalFrozenColumn = isFrozenColumn && colIndex === freezePanes.column - 1;

          return (
            <div
              key={`header-${colIndex}`}
              className={`col-header ${selectedRange && selectedRange.startCol <= colIndex && selectedRange.endCol >= colIndex && selectedRange.startRow === 0 && selectedRange.endRow === TOTAL_ROWS - 1 ? 'selected' : ''}`}
              style={{
                width: `${colWidth}px`,
                height: `${HEADER_HEIGHT}px`,
                backgroundColor: isFrozenColumn 
                  ? "#1a1a1a"
                  : selectedRange && selectedRange.startCol <= colIndex && selectedRange.endCol >= colIndex
                    ? selectedRange.startRow === 0 && selectedRange.endRow === TOTAL_ROWS - 1
                      ? "#1e70bf"  // Full column selection
                      : "#4a90e2"  // Partial column in selection range
                    : "#2a2a2a",
                border: selectedRange && selectedRange.startCol <= colIndex && selectedRange.endCol >= colIndex
                  ? selectedRange.startRow === 0 && selectedRange.endRow === TOTAL_ROWS - 1
                    ? "2px solid #0078d4"  // Full column selection border
                    : "2px solid #005a9e"  // Partial selection border
                  : "1px solid #444",
                position: isFrozenColumn ? "sticky" : undefined,
                left: isFrozenColumn ? `${frozenLeft}px` : undefined,
                zIndex: isFrozenColumn ? 11 : undefined,
                borderRight: isFinalFrozenColumn ? "2px solid #4a90e2" : undefined,
                boxShadow: isFinalFrozenColumn ? "2px 0 4px rgba(0,0,0,0.3)" : undefined,
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                fontWeight: "bold",
                fontSize: "13px",
                cursor: "pointer",
                color: selectedRange && selectedRange.startCol <= colIndex && selectedRange.endCol >= colIndex
                  ? selectedRange.startRow === 0 && selectedRange.endRow === TOTAL_ROWS - 1
                    ? "white"  // Full column selection text color
                    : "#ffffff" // Partial selection text color
                  : "inherit",
              }}
              onMouseDown={(e) => {
                if (e.shiftKey && selectedCell) {
                  // Shift+click to extend selection to entire columns
                  const startCol = Math.min(selectedCell.col, colIndex);
                  const endCol = Math.max(selectedCell.col, colIndex);
                  setSelectedRange({
                    startRow: 0,
                    startCol,
                    endRow: TOTAL_ROWS - 1,
                    endCol
                  });
                } else if (e.ctrlKey) {
                  // Ctrl+click - could implement multi-column selection
                  // For now, just select entire column
                  setSelectedRange({
                    startRow: 0,
                    startCol: colIndex,
                    endRow: TOTAL_ROWS - 1,
                    endCol: colIndex
                  });
                } else {
                  // Click to select entire column
                  setSelectedRange({
                    startRow: 0,
                    startCol: colIndex,
                    endRow: TOTAL_ROWS - 1,
                    endCol: colIndex
                  });
                  setSelectedCell({ row: 0, col: colIndex });
                }
              }}
              onContextMenu={(e) => {
                e.preventDefault();
                setShowColumnContextMenu({ col: colIndex, x: e.clientX, y: e.clientY });
              }}
            >
              {colIndexToLetter(colIndex)}
              {/* Resize handle */}
              <div
                style={{
                  position: "absolute",
                  right: 0,
                  top: 0,
                  width: "4px",
                  height: "100%",
                  cursor: "col-resize",
                  backgroundColor: "transparent",
                }}
                onMouseDown={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  setResizingColumn(colIndex);
                  setResizeStartX(e.clientX);
                  setResizeStartWidth(colWidth);
                }}
                onDoubleClick={(e) => {
                  e.stopPropagation();
                  handleAutoFitColumns(colIndex, colIndex);
                }}
              />
            </div>
          );
        })}
        </div>
      
      {/* Grid container with virtualization */}
      <div
        className="virtual-grid"
        style={{
          flex: 1,
          overflow: "auto",
          position: "relative",
          height: "100%",
        }}
        ref={scrollRef}
      >
        {/* Render frozen rows if any */}
        {freezePanes && Array.from({ length: freezePanes.row }).map((_, rowIndex) => {
          if (hiddenRows.has(rowIndex)) return null;
          
          const rowHeight = rowHeights.get(rowIndex) || ROW_HEIGHT;

          return (
            <div
              key={`frozen-${rowIndex}`}
              className="row frozen-row"
              style={{
                position: "sticky",
                top: HEADER_HEIGHT + (rowIndex * rowHeight),
                zIndex: 8,
                display: "flex",
              }}
            >
              {/* Row header */}
              <div
                className={`row-header ${selectedRange && selectedRange.startRow <= rowIndex && selectedRange.endRow >= rowIndex && selectedRange.startCol === 0 && selectedRange.endCol === TOTAL_COLS - 1 ? 'selected' : ''}`}
                style={{
                  width: `${ROW_HEADER_WIDTH}px`,
                  height: `${rowHeight}px`,
                  backgroundColor: selectedRange && selectedRange.startRow <= rowIndex && selectedRange.endRow >= rowIndex && selectedRange.startCol === 0 && selectedRange.endCol === TOTAL_COLS - 1
                    ? "#1e70bf"  // Full row selection
                    : selectedRange && selectedRange.startRow <= rowIndex && selectedRange.endRow >= rowIndex
                      ? "#4a90e2"  // Partial row in selection range
                      : "#2a2a2a",
                  border: selectedRange && selectedRange.startRow <= rowIndex && selectedRange.endRow >= rowIndex && selectedRange.startCol === 0 && selectedRange.endCol === TOTAL_COLS - 1
                    ? "2px solid #0078d4"  // Full row selection border
                    : selectedRange && selectedRange.startRow <= rowIndex && selectedRange.endRow >= rowIndex
                      ? "2px solid #005a9e"  // Partial selection border
                      : "1px solid #444",
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                  fontWeight: "bold",
                  fontSize: "13px",
                  position: "sticky",
                  left: 0,
                  zIndex: 9,
                  cursor: "pointer",
                  color: selectedRange && selectedRange.startRow <= rowIndex && selectedRange.endRow >= rowIndex
                    ? selectedRange.startCol === 0 && selectedRange.endCol === TOTAL_COLS - 1
                      ? "white"  // Full row selection text color
                      : "#ffffff" // Partial selection text color
                    : "inherit",
                }}
                onMouseDown={(e) => {
                  if (e.shiftKey && selectedCell) {
                    // Shift+click to extend selection to entire rows
                    const startRow = Math.min(selectedCell.row, rowIndex);
                    const endRow = Math.max(selectedCell.row, rowIndex);
                    setSelectedRange({
                      startRow,
                      startCol: 0,
                      endRow,
                      endCol: TOTAL_COLS - 1
                    });
                  } else if (e.ctrlKey) {
                    // Ctrl+click - could implement multi-row selection
                    // For now, just select entire row
                    setSelectedRange({
                      startRow: rowIndex,
                      startCol: 0,
                      endRow: rowIndex,
                      endCol: TOTAL_COLS - 1
                    });
                  } else {
                    // Click to select entire row
                    setSelectedRange({
                      startRow: rowIndex,
                      startCol: 0,
                      endRow: rowIndex,
                      endCol: TOTAL_COLS - 1
                    });
                    setSelectedCell({ row: rowIndex, col: 0 });
                  }
                }}
                onContextMenu={(e) => {
                  e.preventDefault();
                  setShowRowContextMenu({ row: rowIndex, x: e.clientX, y: e.clientY });
                }}
              >
                {rowIndex + 1}
                
                {/* Resize handle */}
                <div
                  style={{
                    position: "absolute",
                    bottom: 0,
                    left: 0,
                    width: "100%",
                    height: "4px",
                    cursor: "row-resize",
                    backgroundColor: "transparent",
                  }}
                  onMouseDown={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    setResizingRow(rowIndex);
                    setResizeStartY(e.clientY);
                    setResizeStartHeight(rowHeight);
                  }}
                  onDoubleClick={(e) => {
                    e.stopPropagation();
                    handleAutoFitRows(rowIndex, rowIndex);
                  }}
                />
              </div>
              
              {/* Cells in the frozen row */}
              {Array.from({ length: TOTAL_COLS }).map((_, colIndex) => {
                if (hiddenColumns.has(colIndex)) return null;
                
                const cellKey = `${rowIndex}-${colIndex}`;
                const cellInfo = cells.get(cellKey);
                const isEditing = editingCell === cellKey;
                const isSelected = selectedCell?.row === rowIndex && selectedCell?.col === colIndex;
                
                // Check if this cell is in the selected range
                const isInSelectedRange = selectedRange &&
                  rowIndex >= selectedRange.startRow &&
                  rowIndex <= selectedRange.endRow &&
                  colIndex >= selectedRange.startCol &&
                  colIndex <= selectedRange.endCol;

                // Check if this cell is in the clipboard range
                const isInClipboard = clipboardRange &&
                  rowIndex >= clipboardRange.startRow &&
                  rowIndex <= clipboardRange.endRow &&
                  colIndex >= clipboardRange.startCol &&
                  colIndex <= clipboardRange.endCol;

                // When editing, show formula if it's a formula cell, otherwise show value
                const editValue = isEditing && cellInfo?.isFormula && cellInfo?.formula
                  ? cellInfo.formula
                  : cellInfo?.value || "";

                const colWidth = columnWidths.get(colIndex) || COLUMN_WIDTH;
                const isFrozenColumn = freezePanes && colIndex < freezePanes.column;

                // Calculate left position for frozen columns
                let frozenLeft = ROW_HEADER_WIDTH;
                if (isFrozenColumn) {
                  for (let i = 0; i < colIndex; i++) {
                    if (!hiddenColumns.has(i)) {
                      frozenLeft += columnWidths.get(i) || COLUMN_WIDTH;
                    }
                  }
                }

                const isFinalFrozenColumn = isFrozenColumn && colIndex === freezePanes.column - 1;

                const cellFormatStyle = getCellStyle(cellInfo);
                const cellStyle: React.CSSProperties = {
                  width: `${colWidth}px`,
                  height: `${rowHeight}px`,
                  position: isFrozenColumn ? "sticky" : undefined,
                  left: isFrozenColumn ? `${frozenLeft}px` : undefined,
                  zIndex: isFrozenColumn ? 10 : undefined,
                  borderRight: isFinalFrozenColumn ? "2px solid #4a90e2" : "1px solid #444",
                  boxShadow: isFinalFrozenColumn ? "2px 0 4px rgba(0,0,0,0.3)" : undefined,
                  ...cellFormatStyle,
                  backgroundColor: isFrozenColumn 
                    ? "#1a1a1a" 
                    : cellFormatStyle.backgroundColor || undefined,
                };

                // Add clipboard visual feedback
                if (isInClipboard) {
                  if (clipboardRange.isCut) {
                    cellStyle.border = "2px dashed #FF9800";
                    cellStyle.opacity = "0.6";
                  } else {
                    cellStyle.border = "2px dashed #4CAF50";
                  }
                }

                // Check if cell is locked by checking our lockedCells set
                const isCellLocked = lockedCells.has(cellKey);

                // Add visual indicator for locked cells
                if (isCellLocked) {
                  cellStyle.backgroundImage = "repeating-linear-gradient(45deg, transparent, transparent 2px, #888 2px, #888 4px)";
                  cellStyle.opacity = "0.9";
                }

                // Add visual indication for hyperlinked cells
                if (cellInfo?.hyperlink) {
                  cellStyle.color = "#0000FF";
                  cellStyle.textDecoration = "underline";
                }

                // Add selection visual feedback
                if (isSelected) {
                  // For the active selected cell - enhance the border
                  cellStyle.border = "2px solid #0078d4";
                  cellStyle.outline = "1px solid white";
                  cellStyle.zIndex = 12;  // Higher z-index for selection
                  cellStyle.position = "relative";

                  // Add a subtle background change to make it stand out
                  if (!cellStyle.backgroundColor) {
                    cellStyle.backgroundColor = "#f0f8ff";
                  }
                }

                // Add distinct styling for cells in the selected range (but not the active cell)
                if (isInSelectedRange && !isSelected) {
                  if (!cellStyle.backgroundColor) {
                    // Light highlighted background for range selection
                    cellStyle.backgroundColor = "#e6f3ff";
                  }
                  // Subtle border to indicate it's part of selection
                  if (!isSelected) {
                    cellStyle.border = "1px solid #4a90e2";
                  }
                }

                // Add border around the entire selected range
                if (selectedRange && isInSelectedRange) {
                  // Top border for the top row of the selection
                  if (rowIndex === selectedRange.startRow) {
                    cellStyle.borderTop = "2px solid #0078d4";
                  }
                  // Bottom border for the bottom row of the selection
                  if (rowIndex === selectedRange.endRow) {
                    cellStyle.borderBottom = "2px solid #0078d4";
                  }
                  // Left border for the left column of the selection
                  if (colIndex === selectedRange.startCol) {
                    cellStyle.borderLeft = "2px solid #0078d4";
                  }
                  // Right border for the right column of the selection
                  if (colIndex === selectedRange.endCol) {
                    cellStyle.borderRight = "2px solid #0078d4";
                  }
                }

                // Add distinct styling for header cells that are part of the selection
                if (selectedRange) {
                  // Highlight row header if this row is in the selected range
                  if (rowIndex >= selectedRange.startRow && rowIndex <= selectedRange.endRow) {
                    // This is handled in the row header section
                  }
                  // Highlight column header if this column is in the selected range
                  if (colIndex >= selectedRange.startCol && colIndex <= selectedRange.endCol) {
                    // This is handled in the column header section
                  }
                }

                // Render data bar background if present
                const dataBarStyle: React.CSSProperties | undefined = cellInfo?.conditionalFormat?.data_bar_percentage
                  ? {
                      position: "absolute",
                      left: 0,
                      top: 0,
                      height: "100%",
                      width: `${cellInfo.conditionalFormat.data_bar_percentage}%`,
                      backgroundColor: "#4CAF50",
                      opacity: 0.3,
                      pointerEvents: "none",
                      zIndex: 0,
                    }
                  : undefined;

                // Check if this cell has list validation
                const listValues = getListValues(cellInfo);

                return (
                  <div
                    key={cellKey}
                    style={{ position: "relative", display: "inline-block" }}
                    onMouseDown={(e) => {
                      // Handle cell selection
                      if (e.shiftKey && selectedCell) {
                        // Shift+Click to extend selection
                        if (selectedRange) {
                          setSelectedRange({
                            startRow: selectedRange.startRow,
                            startCol: selectedRange.startCol,
                            endRow: rowIndex,
                            endCol: colIndex
                          });
                        } else {
                          setSelectedRange({
                            startRow: selectedCell.row,
                            startCol: selectedCell.col,
                            endRow: rowIndex,
                            endCol: colIndex
                          });
                        }
                      } else if (e.ctrlKey) {
                        // Ctrl+Click to add current cell to selection as a new range (simplified multi-range implementation)
                        // For now, we'll just select the single cell, but in the future this could maintain multiple ranges
                        setSelectedCell({ row: rowIndex, col: colIndex });
                        // Preserve range if we want to have multiple selections (this would need more advanced logic)
                        if (selectedRange &&
                            !(rowIndex >= selectedRange.startRow && rowIndex <= selectedRange.endRow &&
                              colIndex >= selectedRange.startCol && colIndex <= selectedRange.endCol)) {
                          // If clicking outside the current range while holding Ctrl, we could implement multi-range selection
                          // For now, we'll just select the cell
                        }
                      } else {
                        // Validate coordinates before selection
                        if (!isValidCoordinate(rowIndex, colIndex, TOTAL_ROWS, TOTAL_COLS)) {
                          console.warn('Invalid cell coordinates for selection:', { rowIndex, colIndex });
                          return;
                        }
                        
                        // Start drag selection
                        setSelectedCell({ row: rowIndex, col: colIndex });
                        setSelectedRange(null);
                        setIsDragging(true);
                        setDragStart({ row: rowIndex, col: colIndex });
                        
                        // Call onCellSelect callback
                        if (onCellSelect) {
                          const cellInfo = cells.get(`${rowIndex}-${colIndex}`);
                          onCellSelect(
                            rowIndex, 
                            colIndex, 
                            cellInfo?.value || "",
                            cellInfo?.formula,
                            cellInfo?.isFormula || false
                          );
                        }
                      }
                    }}
                    onMouseEnter={() => {
                      // Update selection during drag if mouse is over a cell
                      if (isDragging && dragStart) {
                        setSelectedRange({
                          startRow: Math.min(dragStart.row, rowIndex),
                          startCol: Math.min(dragStart.col, colIndex),
                          endRow: Math.max(dragStart.row, rowIndex),
                          endCol: Math.max(dragStart.col, colIndex)
                        });
                      }
                    }}
                    onMouseUp={() => {
                      if (isDragging) {
                        setIsDragging(false);
                        setDragStart(null);
                      }
                    }}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      setShowCellContextMenu({ row: rowIndex, col: colIndex, x: e.clientX, y: e.clientY });
                    }}
                  >
                    {isEditing ? (
                      <div
                        style={{
                          ...cellStyle,
                          display: "flex",
                          alignItems: "center",
                          padding: "0 4px",
                          position: "relative",
                        }}
                      >
                        <input
                          type="text"
                          value={editValue}
                          onChange={(e) => {
                            const newCells = new Map(cells);
                            const cellInfo = cells.get(cellKey);
                            if (cellInfo) {
                              newCells.set(cellKey, {
                                ...cellInfo,
                                value: e.target.value,
                                isFormula: e.target.value.trim().startsWith("="),
                              } as CellInfo);
                              setCells(newCells);
                            }
                          }}
                          onKeyDown={(e) => {
                            if (e.key === "Enter") {
                              updateCell(rowIndex, colIndex, editValue);
                              e.currentTarget.blur();

                              setTimeout(() => {
                                if (selectedCell) {
                                  const nextRow = Math.min(TOTAL_ROWS - 1, selectedCell.row + 1);
                                  setSelectedCell({ row: nextRow, col: selectedCell.col });
                                }
                              }, 10);
                            } else if (e.key === "Escape") {
                              const newCells = new Map(cells);
                              if (cellInfo) {
                                newCells.set(cellKey, cellInfo);
                              }
                              setCells(newCells);
                              setValidationError(null);
                              e.currentTarget.blur();
                            } else if (e.key === "F2") {
                              e.preventDefault();
                            }
                          }}
                          autoFocus
                          style={{
                            width: "100%",
                            height: "100%",
                            border: "none",
                            outline: "none",
                            fontSize: "14px",
                            fontFamily: "Arial, sans-serif",
                            backgroundColor: "transparent",
                          }}
                        />
                        {/* Fill handle for the selected cell */}
                        {isSelected && !isEditing && (
                          <div
                            id={`fill-handle-${rowIndex}-${colIndex}`}
                            style={{
                              position: "absolute",
                              width: "8px",
                              height: "8px",
                              backgroundColor: "#0078d4",
                              border: "1px solid white",
                              right: "0",
                              bottom: "0",
                              cursor: "crosshair",
                              zIndex: 11,
                              boxShadow: "0 0 2px rgba(0,0,0,0.5)",
                            }}
                            onMouseDown={(e) => {
                              e.preventDefault();
                              // Set up the drag to fill functionality
                              setIsDragging(true);

                              // Use the current selected range as the starting point for fill
                              let fillStartRow = rowIndex;
                              let fillStartCol = colIndex;
                              let fillEndRow = rowIndex;
                              let fillEndCol = colIndex;
                              
                              if (selectedRange) {
                                fillStartRow = selectedRange.startRow;
                                fillStartCol = selectedRange.startCol;
                                fillEndRow = selectedRange.endRow;
                                fillEndCol = selectedRange.endCol;
                              }

                              // Store the initial range for later calculation
                              const initialRange = {
                                startRow: fillStartRow,
                                startCol: fillStartCol,
                                endRow: fillEndRow,
                                endCol: fillEndCol
                              };

                              const handleMouseMove = (moveEvent: MouseEvent) => {
                                // Calculate the cell under mouse position
                                const element = document.elementFromPoint(moveEvent.clientX, moveEvent.clientY);
                                if (element && element.classList.contains('cell')) {
                                  // This would require finding the corresponding row/col from the element
                                  // For now, we'll just show visual feedback by updating the range
                                  // We would need to calculate the row and column based on the mouse position
                                }
                              };

                              const handleMouseUp = async () => {
                                // Complete the fill operation
                                document.removeEventListener('mousemove', handleMouseMove);
                                document.removeEventListener('mouseup', handleMouseUp);
                                
                                setIsDragging(false);
                                setDragStart(null);

                                // Show fill options menu
                                setShowFillOptions({
                                  x: e.clientX,
                                  y: e.clientY,
                                  range: initialRange,
                                  direction: initialRange.endRow > initialRange.startRow ? "down" : "right"
                                });
                              };

                              document.addEventListener('mousemove', handleMouseMove);
                              document.addEventListener('mouseup', handleMouseUp);
                            }}
                          />
                        )}
                      </div>
                    ) : (
                      <div
                        className={`cell ${isSelected ? "selected" : ""} ${isInSelectedRange ? "selected-range" : ""} ${cellInfo?.isFormula ? "formula-cell" : ""} ${cellInfo?.comment ? "has-comment" : ""}`}
                        style={cellStyle}
                        onDoubleClick={() => setEditingCell(cellKey)}
                      >
                        {dataBarStyle && <div style={dataBarStyle} />}
                        {cellInfo?.sparkline ? (
                          <Sparkline
                            data={sparklineData.get(cellKey) || []}
                            type={cellInfo.sparkline.sparkline_type}
                            options={cellInfo.sparkline.options}
                            width={colWidth - 4}
                            height={rowHeight - 4}
                          />
                        ) : cellInfo?.hyperlink ? (
                          <a 
                            onClick={(e) => handleHyperlinkClick(e, cellInfo.hyperlink)} 
                            onMouseEnter={(e) => handleHyperlinkHover(e, cellInfo.hyperlink)} 
                            style={{color: '#0000FF', textDecoration: 'underline', cursor: 'pointer'}}
                          >
                            {cellInfo.hyperlink.display_text || cellInfo.value}
                          </a>
                        ) : (
                          cellInfo?.value
                        )}
                      </div>
                    )}
                    {isSelected && showDropdown && listValues.length > 0 && (
                      <div
                        ref={dropdownRef}
                        style={{
                          position: "absolute",
                          top: "100%",
                          left: 0,
                          backgroundColor: "#2a2a2a",
                          border: "1px solid #444",
                          borderRadius: "4px",
                          maxHeight: "200px",
                          overflowY: "auto",
                          zIndex: 1000,
                          minWidth: `${COLUMN_WIDTH}px`,
                        }}
                      >
                        {listValues.map((option: string, idx: number) => (
                          <div
                            key={idx}
                            style={{
                              padding: "8px 12px",
                              cursor: "pointer",
                              borderBottom: idx < listValues.length - 1 ? "1px solid #333" : "none",
                            }}
                            onMouseDown={(e) => {
                              e.preventDefault();
                              updateCell(rowIndex, colIndex, option);
                              setShowDropdown(false);
                            }}
                            onMouseEnter={(e) => {
                              e.currentTarget.style.backgroundColor = "#3a3a3a";
                            }}
                            onMouseLeave={(e) => {
                              e.currentTarget.style.backgroundColor = "transparent";
                            }}
                          >
                            {option}
                          </div>
                        ))}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          );
        })}
        
        {/* Render virtualized rows (non-frozen) */}
        {/* Frozen rows are skipped here since they're rendered separately above */}
        <div
          style={{
            height: `${TOTAL_ROWS * ROW_HEIGHT}px`,
            position: "relative",
            width: "100%",
          }}
        >
        {rowVirtualizer.getVirtualItems().map((virtualRow) => {
          // Skip frozen rows (already rendered), filtered rows, and hidden rows
          if ((freezePanes && virtualRow.index < freezePanes.row) ||
              filteredRows.has(virtualRow.index) ||
              hiddenRows.has(virtualRow.index)) {
            return null;
          }

          const rowHeight = rowHeights.get(virtualRow.index) || ROW_HEIGHT;

          return (
          <div
            key={virtualRow.index}
            className="row"
            style={{
              position: "absolute",
              top: 0,
              left: 0,
              width: "100%",
              height: `${rowHeight}px`,
              transform: `translateY(${virtualRow.start}px)`,
              display: "flex",
            }}
          >
            {/* Row header */}
            <div
              className={`row-header ${selectedRange && selectedRange.startRow <= virtualRow.index && selectedRange.endRow >= virtualRow.index && selectedRange.startCol === 0 && selectedRange.endCol === TOTAL_COLS - 1 ? 'selected' : ''}`}
              style={{
                width: `${ROW_HEADER_WIDTH}px`,
                height: `${rowHeight}px`,
                backgroundColor: selectedRange && selectedRange.startRow <= virtualRow.index && selectedRange.endRow >= virtualRow.index && selectedRange.startCol === 0 && selectedRange.endCol === TOTAL_COLS - 1
                  ? "#1e70bf"  // Full row selection
                  : selectedRange && selectedRange.startRow <= virtualRow.index && selectedRange.endRow >= virtualRow.index
                    ? "#4a90e2"  // Partial row in selection range
                    : "#2a2a2a",
                border: selectedRange && selectedRange.startRow <= virtualRow.index && selectedRange.endRow >= virtualRow.index && selectedRange.startCol === 0 && selectedRange.endCol === TOTAL_COLS - 1
                  ? "2px solid #0078d4"  // Full row selection border
                  : selectedRange && selectedRange.startRow <= virtualRow.index && selectedRange.endRow >= virtualRow.index
                    ? "2px solid #005a9e"  // Partial selection border
                    : "1px solid #444",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                fontWeight: "bold",
                fontSize: "13px",
                position: "sticky",
                left: 0,
                zIndex: 5,
                cursor: "pointer",
                color: selectedRange && selectedRange.startRow <= virtualRow.index && selectedRange.endRow >= virtualRow.index
                  ? selectedRange.startCol === 0 && selectedRange.endCol === TOTAL_COLS - 1
                    ? "white"  // Full row selection text color
                    : "#ffffff" // Partial selection text color
                  : "inherit",
              }}
              onMouseDown={(e) => {
                if (e.shiftKey && selectedCell) {
                  // Shift+click to extend selection to entire rows
                  const startRow = Math.min(selectedCell.row, virtualRow.index);
                  const endRow = Math.max(selectedCell.row, virtualRow.index);
                  setSelectedRange({
                    startRow,
                    startCol: 0,
                    endRow,
                    endCol: TOTAL_COLS - 1
                  });
                } else if (e.ctrlKey) {
                  // Ctrl+click - could implement multi-row selection
                  // For now, just select entire row
                  setSelectedRange({
                    startRow: virtualRow.index,
                    startCol: 0,
                    endRow: virtualRow.index,
                    endCol: TOTAL_COLS - 1
                  });
                } else {
                  // Click to select entire row
                  setSelectedRange({
                    startRow: virtualRow.index,
                    startCol: 0,
                    endRow: virtualRow.index,
                    endCol: TOTAL_COLS - 1
                  });
                  setSelectedCell({ row: virtualRow.index, col: 0 });
                }
              }}
              onContextMenu={(e) => {
                e.preventDefault();
                setShowRowContextMenu({ row: virtualRow.index, x: e.clientX - virtualRow.start, y: e.clientY });
              }}
            >
              {virtualRow.index + 1}

              {/* Resize handle */}
              <div
                style={{
                  position: "absolute",
                  bottom: 0,
                  left: 0,
                  width: "100%",
                  height: "4px",
                  cursor: "row-resize",
                  backgroundColor: "transparent",
                }}
                onMouseDown={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  setResizingRow(virtualRow.index);
                  setResizeStartY(e.clientY);
                  setResizeStartHeight(rowHeight);
                }}
                onDoubleClick={(e) => {
                  e.stopPropagation();
                  handleAutoFitRows(virtualRow.index, virtualRow.index);
                }}
              />
            </div>
            
            {/* Cells in the virtualized row */}
            {Array.from({ length: TOTAL_COLS }).map((_, colIndex) => {
              // Skip hidden columns
              if (hiddenColumns.has(colIndex)) return null;

              const cellKey = `${virtualRow.index}-${colIndex}`;
              const cellInfo = cells.get(cellKey);
              const isEditing = editingCell === cellKey;
              const isSelected = selectedCell?.row === virtualRow.index && selectedCell?.col === colIndex;

              // Check if this cell is in the selected range
              const isInSelectedRange = selectedRange &&
                virtualRow.index >= selectedRange.startRow &&
                virtualRow.index <= selectedRange.endRow &&
                colIndex >= selectedRange.startCol &&
                colIndex <= selectedRange.endCol;

              // Check if this cell is in the clipboard range
              const isInClipboard = clipboardRange &&
                virtualRow.index >= clipboardRange.startRow &&
                virtualRow.index <= clipboardRange.endRow &&
                colIndex >= clipboardRange.startCol &&
                colIndex <= clipboardRange.endCol;

              // When editing, show formula if it's a formula cell, otherwise show value
              const editValue = isEditing && cellInfo?.isFormula && cellInfo?.formula
                ? cellInfo.formula
                : cellInfo?.value || "";

              const colWidth = columnWidths.get(colIndex) || COLUMN_WIDTH;
              const isFrozenColumn = freezePanes && colIndex < freezePanes.column;

              // Calculate left position for frozen columns
              let frozenLeft = ROW_HEADER_WIDTH;
              if (isFrozenColumn) {
                for (let i = 0; i < colIndex; i++) {
                  if (!hiddenColumns.has(i)) {
                    frozenLeft += columnWidths.get(i) || COLUMN_WIDTH;
                  }
                }
              }

              const isFinalFrozenColumn = isFrozenColumn && colIndex === freezePanes.column - 1;

              const cellFormatStyle = getCellStyle(cellInfo);
              const cellStyle: React.CSSProperties = {
                width: `${colWidth}px`,
                height: `${rowHeight}px`,
                position: isFrozenColumn ? "sticky" : undefined,
                left: isFrozenColumn ? `${frozenLeft}px` : undefined,
                zIndex: isFrozenColumn ? 6 : undefined,
                borderRight: isFinalFrozenColumn ? "2px solid #4a90e2" : "1px solid #444",
                boxShadow: isFinalFrozenColumn ? "2px 0 4px rgba(0,0,0,0.3)" : undefined,
                ...cellFormatStyle,
                backgroundColor: isFrozenColumn 
                  ? "#1a1a1a" 
                  : cellFormatStyle.backgroundColor || undefined,
              };

              // Add clipboard visual feedback
              if (isInClipboard) {
                if (clipboardRange.isCut) {
                  cellStyle.border = "2px dashed #FF9800";
                  cellStyle.opacity = "0.6";
                } else {
                  cellStyle.border = "2px dashed #4CAF50";
                }
              }

              // Check if cell is locked by checking our lockedCells set
              const isCellLocked = lockedCells.has(cellKey);

              // Add visual indicator for locked cells
              if (isCellLocked) {
                cellStyle.backgroundImage = "repeating-linear-gradient(45deg, transparent, transparent 2px, #888 2px, #888 4px)";
                cellStyle.opacity = "0.9";
              }

              // Add visual indication for hyperlinked cells
              if (cellInfo?.hyperlink) {
                cellStyle.color = "#0000FF";
                cellStyle.textDecoration = "underline";
              }

              // Add selection visual feedback
              if (isSelected) {
                // For the active selected cell - enhance the border
                cellStyle.border = "2px solid #0078d4";
                cellStyle.outline = "1px solid white";
                cellStyle.zIndex = 10;  // Higher z-index for selection
                cellStyle.position = "relative";

                // Add a subtle background change to make it stand out
                if (!cellStyle.backgroundColor) {
                  cellStyle.backgroundColor = "#f0f8ff";
                }
              }

              // Add distinct styling for cells in the selected range (but not the active cell)
              if (isInSelectedRange && !isSelected) {
                if (!cellStyle.backgroundColor) {
                  cellStyle.backgroundColor = "#f8f8f8";
                }
              }

              // Add border around the entire selected range
              if (selectedRange && isInSelectedRange) {
                // Top border for the top row of the selection
                if (virtualRow.index === selectedRange.startRow) {
                  cellStyle.borderTop = "2px solid #0078d4";
                }
                // Bottom border for the bottom row of the selection
                if (virtualRow.index === selectedRange.endRow) {
                  cellStyle.borderBottom = "2px solid #0078d4";
                }
                // Left border for the left column of the selection
                if (colIndex === selectedRange.startCol) {
                  cellStyle.borderLeft = "2px solid #0078d4";
                }
                // Right border for the right column of the selection
                if (colIndex === selectedRange.endCol) {
                  cellStyle.borderRight = "2px solid #0078d4";
                }
              }

              // Render data bar background if present
              const dataBarStyle: React.CSSProperties | undefined = cellInfo?.conditionalFormat?.data_bar_percentage
                ? {
                    position: "absolute",
                    left: 0,
                    top: 0,
                    height: "100%",
                    width: `${cellInfo.conditionalFormat.data_bar_percentage}%`,
                    backgroundColor: "#4CAF50",
                    opacity: 0.3,
                    pointerEvents: "none",
                    zIndex: 0,
                  }
                : undefined;

              // Check if this cell has list validation
              const listValues = getListValues(cellInfo);

              return (
                <div
                  key={cellKey}
                  style={{ position: "relative", display: "inline-block" }}
                  onMouseDown={(e) => {
                    // Handle cell selection
                    if (e.shiftKey && selectedCell) {
                      // Shift+Click to extend selection
                      if (selectedRange) {
                        setSelectedRange({
                          startRow: selectedRange.startRow,
                          startCol: selectedRange.startCol,
                          endRow: virtualRow.index,
                          endCol: colIndex
                        });
                      } else {
                        setSelectedRange({
                          startRow: selectedCell.row,
                          startCol: selectedCell.col,
                          endRow: virtualRow.index,
                          endCol: colIndex
                        });
                      }
                    } else if (e.ctrlKey) {
                      // Ctrl+Click to add current cell to selection as a new range (simplified multi-range implementation)
                      // For now, we'll just select the single cell, but in the future this could maintain multiple ranges
                      setSelectedCell({ row: virtualRow.index, col: colIndex });
                      // Preserve range if we want to have multiple selections (this would need more advanced logic)
                      if (selectedRange &&
                          !(virtualRow.index >= selectedRange.startRow && virtualRow.index <= selectedRange.endRow &&
                            colIndex >= selectedRange.startCol && colIndex <= selectedRange.endCol)) {
                        // If clicking outside the current range while holding Ctrl, we could implement multi-range selection
                        // For now, we'll just select the cell
                      }
                    } else {
                      // Validate coordinates before selection
                      if (!isValidCoordinate(virtualRow.index, colIndex, TOTAL_ROWS, TOTAL_COLS)) {
                        console.warn('Invalid cell coordinates for selection:', { row: virtualRow.index, colIndex });
                        return;
                      }
                      
                      // Start drag selection
                      setSelectedCell({ row: virtualRow.index, col: colIndex });
                      setSelectedRange(null);
                      setIsDragging(true);
                      setDragStart({ row: virtualRow.index, col: colIndex });
                      
                      // Call onCellSelect callback
                      if (onCellSelect) {
                        const cellInfo = cells.get(`${virtualRow.index}-${colIndex}`);
                        onCellSelect(
                          virtualRow.index, 
                          colIndex, 
                          cellInfo?.value || "",
                          cellInfo?.formula,
                          cellInfo?.isFormula || false
                        );
                      }
                    }
                  }}
                  onMouseEnter={() => {
                    // Update selection during drag if mouse is over a cell
                    if (isDragging && dragStart) {
                      setSelectedRange({
                        startRow: Math.min(dragStart.row, virtualRow.index),
                        startCol: Math.min(dragStart.col, colIndex),
                        endRow: Math.max(dragStart.row, virtualRow.index),
                        endCol: Math.max(dragStart.col, colIndex)
                      });
                    }
                  }}
                  onMouseUp={() => {
                    if (isDragging) {
                      setIsDragging(false);
                      setDragStart(null);
                    }
                  }}
                  onContextMenu={(e) => {
                    e.preventDefault();
                    setShowCellContextMenu({ row: virtualRow.index, col: colIndex, x: e.clientX, y: e.clientY });
                  }}
                >
                  {isEditing ? (
                    <div
                      style={{
                        ...cellStyle,
                        display: "flex",
                        alignItems: "center",
                        padding: "0 4px",
                        position: "relative",
                      }}
                    >
                      <input
                        type="text"
                        value={editValue}
                        onChange={(e) => {
                          const newCells = new Map(cells);
                          const cellInfo = cells.get(cellKey);
                          if (cellInfo) {
                            newCells.set(cellKey, {
                              ...cellInfo,
                              value: e.target.value,
                              isFormula: e.target.value.trim().startsWith("="),
                            } as CellInfo);
                            setCells(newCells);
                          }
                        }}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") {
                            updateCell(virtualRow.index, colIndex, editValue);
                            e.currentTarget.blur();

                            setTimeout(() => {
                              if (selectedCell) {
                                const nextRow = Math.min(TOTAL_ROWS - 1, selectedCell.row + 1);
                                setSelectedCell({ row: nextRow, col: selectedCell.col });
                              }
                            }, 10);
                          } else if (e.key === "Escape") {
                            const newCells = new Map(cells);
                            if (cellInfo) {
                              newCells.set(cellKey, cellInfo);
                            }
                            setCells(newCells);
                            setValidationError(null);
                            e.currentTarget.blur();
                          } else if (e.key === "F2") {
                            e.preventDefault();
                          }
                        }}
                        autoFocus
                        style={{
                          width: "100%",
                          height: "100%",
                          border: "none",
                          outline: "none",
                          fontSize: "14px",
                          fontFamily: "Arial, sans-serif",
                          backgroundColor: "transparent",
                        }}
                      />
                      {/* Fill handle for the selected cell */}
                      {isSelected && !isEditing && (
                        <div
                          id={`fill-handle-${virtualRow.index}-${colIndex}`}
                          style={{
                            position: "absolute",
                            width: "8px",
                            height: "8px",
                            backgroundColor: "#0078d4",
                            border: "1px solid white",
                            right: "0",
                            bottom: "0",
                            cursor: "crosshair",
                            zIndex: 11,
                            boxShadow: "0 0 2px rgba(0,0,0,0.5)",
                          }}
                          onMouseDown={(e) => {
                            e.preventDefault();
                            // Set up the drag to fill functionality
                            setIsDragging(true);

                            // Use the current selected range as the starting point for fill
                            let fillStartRow = virtualRow.index;
                            let fillStartCol = colIndex;
                            let fillEndRow = virtualRow.index;
                            let fillEndCol = colIndex;
                            
                            if (selectedRange) {
                              fillStartRow = selectedRange.startRow;
                              fillStartCol = selectedRange.startCol;
                              fillEndRow = selectedRange.endRow;
                              fillEndCol = selectedRange.endCol;
                            }

                            // Store the initial range for later calculation
                            const initialRange = {
                              startRow: fillStartRow,
                              startCol: fillStartCol,
                              endRow: fillEndRow,
                              endCol: fillEndCol
                            };

                            const handleMouseMove = (moveEvent: MouseEvent) => {
                              // Calculate the cell under mouse position
                              const element = document.elementFromPoint(moveEvent.clientX, moveEvent.clientY);
                              if (element && element.classList.contains('cell')) {
                                // This would require finding the corresponding row/col from the element
                                // For now, we'll just show visual feedback by updating the range
                                // We would need to calculate the row and column based on the mouse position
                              }
                            };

                            const handleMouseUp = async () => {
                              // Complete the fill operation
                              document.removeEventListener('mousemove', handleMouseMove);
                              document.removeEventListener('mouseup', handleMouseUp);
                              
                              setIsDragging(false);
                              setDragStart(null);

                              // Show fill options menu
                              setShowFillOptions({
                                x: e.clientX,
                                y: e.clientY,
                                range: initialRange,
                                direction: initialRange.endRow > initialRange.startRow ? "down" : "right"
                              });
                            };

                            document.addEventListener('mousemove', handleMouseMove);
                            document.addEventListener('mouseup', handleMouseUp);
                          }}
                        />
                      )}
                    </div>
                  ) : (
                    <div
                      className={`cell ${isSelected ? "selected" : ""} ${isInSelectedRange ? "selected-range" : ""} ${cellInfo?.isFormula ? "formula-cell" : ""} ${cellInfo?.comment ? "has-comment" : ""}`}
                      style={cellStyle}
                      onDoubleClick={() => setEditingCell(cellKey)}
                    >
                      {dataBarStyle && <div style={dataBarStyle} />}
                      {cellInfo?.sparkline ? (
                        <Sparkline
                          data={sparklineData.get(cellKey) || []}
                          type={cellInfo.sparkline.sparkline_type}
                          options={cellInfo.sparkline.options}
                          width={colWidth - 4}
                          height={rowHeight - 4}
                        />
                      ) : cellInfo?.hyperlink ? (
                        <a 
                          onClick={(e) => handleHyperlinkClick(e, cellInfo.hyperlink)} 
                          onMouseEnter={(e) => handleHyperlinkHover(e, cellInfo.hyperlink)} 
                          style={{color: '#0000FF', textDecoration: 'underline', cursor: 'pointer'}}
                        >
                          {cellInfo.hyperlink.display_text || cellInfo.value}
                        </a>
                      ) : (
                        cellInfo?.value
                      )}
                    </div>
                  )}
                  {isSelected && showDropdown && listValues.length > 0 && (
                    <div
                      ref={dropdownRef}
                      style={{
                        position: "absolute",
                        top: "100%",
                        left: 0,
                        backgroundColor: "#2a2a2a",
                        border: "1px solid #444",
                        borderRadius: "4px",
                        maxHeight: "200px",
                        overflowY: "auto",
                        zIndex: 1000,
                        minWidth: `${COLUMN_WIDTH}px`,
                      }}
                    >
                      {listValues.map((option: string, idx: number) => (
                        <div
                          key={idx}
                          style={{
                            padding: "8px 12px",
                            cursor: "pointer",
                            borderBottom: idx < listValues.length - 1 ? "1px solid #333" : "none",
                          }}
                          onMouseDown={(e) => {
                            e.preventDefault();
                            updateCell(virtualRow.index, colIndex, option);
                            setShowDropdown(false);
                          }}
                          onMouseEnter={(e) => {
                            e.currentTarget.style.backgroundColor = "#3a3a3a";
                          }}
                          onMouseLeave={(e) => {
                            e.currentTarget.style.backgroundColor = "transparent";
                          }}
                        >
                          {option}
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              );
            })}
          </div>
          );
        })}
      </div>
      
      {/* Row context menu */}
      {showRowContextMenu && (
        <div
          ref={rowContextMenuRef}
          style={{
            position: "fixed",
            left: `${showRowContextMenu.x}px`,
            top: `${showRowContextMenu.y}px`,
            backgroundColor: "#2a2a2a",
            border: "1px solid #444",
            borderRadius: "4px",
            padding: "4px 0",
            zIndex: 10000,
            minWidth: "180px",
            boxShadow: "0 4px 12px rgba(0,0,0,0.5)",
          }}
        >
          <div
            onClick={() => handleInsertRows(showRowContextMenu.row, 1)}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Insert Row Above
          </div>
          <div
            onClick={() => handleInsertRows(showRowContextMenu.row + 1, 1)}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Insert Row Below
          </div>
          <div
            onClick={() => handleDeleteRows(showRowContextMenu.row, 1)}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Delete Row
          </div>
          <div
            onClick={() => setHiddenRows(prev => new Set(prev).add(showRowContextMenu.row))}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Hide Row
          </div>
          <div
            onClick={() => {
              // Set row height
              const height = prompt("Enter row height (px):", "25");
              if (height) {
                const newHeight = parseInt(height);
                if (!isNaN(newHeight) && newHeight > 0) {
                  const newRowHeights = new Map(rowHeights);
                  newRowHeights.set(showRowContextMenu.row, newHeight);
                  setRowHeights(newRowHeights);
                }
              }
            }}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Set Row Height
          </div>
        </div>
      )}
      
      {/* Column context menu */}
      {showColumnContextMenu && (
        <div
          ref={columnContextMenuRef}
          style={{
            position: "fixed",
            left: `${showColumnContextMenu.x}px`,
            top: `${showColumnContextMenu.y}px`,
            backgroundColor: "#2a2a2a",
            border: "1px solid #444",
            borderRadius: "4px",
            padding: "4px 0",
            zIndex: 10000,
            minWidth: "180px",
            boxShadow: "0 4px 12px rgba(0,0,0,0.5)",
          }}
        >
          <div
            onClick={() => handleInsertColumns(showColumnContextMenu.col, 1)}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Insert Column Left
          </div>
          <div
            onClick={() => handleInsertColumns(showColumnContextMenu.col + 1, 1)}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Insert Column Right
          </div>
          <div
            onClick={() => handleDeleteColumns(showColumnContextMenu.col, 1)}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Delete Column
          </div>
          <div
            onClick={() => setHiddenColumns(prev => new Set(prev).add(showColumnContextMenu.col))}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Hide Column
          </div>
          <div
            onClick={() => {
              // Set column width
              const width = prompt("Enter column width (px):", "100");
              if (width) {
                const newWidth = parseInt(width);
                if (!isNaN(newWidth) && newWidth > 0) {
                  const newColumnWidths = new Map(columnWidths);
                  newColumnWidths.set(showColumnContextMenu.col, newWidth);
                  setColumnWidths(newColumnWidths);
                }
              }
            }}
            style={{
              padding: "8px 16px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Set Column Width
          </div>
        </div>
      )}
      
      {/* Cell context menu */}
      {showCellContextMenu && (
        <div
          ref={cellContextMenuRef}
          style={{
            position: "fixed",
            top: `${showCellContextMenu.y}px`,
            left: `${showCellContextMenu.x}px`,
            backgroundColor: "#2a2a2a",
            border: "1px solid #444",
            borderRadius: "4px",
            padding: "4px 0",
            zIndex: 1000,
            minWidth: "150px",
          }}
        >
          <div
            onClick={() => {
              setHyperlinkDialogCell({ row: showCellContextMenu.row, col: showCellContextMenu.col });
              setIsHyperlinkDialogOpen(true);
              setShowCellContextMenu(null);
            }}
            style={{
              padding: "8px 12px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Edit Hyperlink
          </div>
        </div>
      )}

      {/* Hyperlink Dialog */}
      {isHyperlinkDialogOpen && hyperlinkDialogCell && (
        <HyperlinkDialog
          isOpen={isHyperlinkDialogOpen}
          onClose={() => setIsHyperlinkDialogOpen(false)}
          sheetId={sheetId}
          row={hyperlinkDialogCell.row}
          col={hyperlinkDialogCell.col}
        />
      )}

      {/* Fill options */}
      {showFillOptions && (
        <div
          ref={fillOptionsRef}
          style={{
            position: "fixed",
            left: `${showFillOptions.x}px`,
            top: `${showFillOptions.y}px`,
            backgroundColor: "#2a2a2a",
            border: "1px solid #444",
            borderRadius: "4px",
            padding: "4px 0",
            zIndex: 10000,
            minWidth: "150px",
            boxShadow: "0 4px 12px rgba(0,0,0,0.5)",
          }}
        >
          <div
            onClick={async () => {
              // Call backend fill_range command for actual fill operation
              try {
                if (showFillOptions.direction === "down") {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.endRow + 1,
                    targetStartCol: showFillOptions.range.startCol,
                    fillType: "copy",
                    fillDirection: "down",
                    count: 1  // This would be calculated based on selection
                  });
                } else {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.startRow,
                    targetStartCol: showFillOptions.range.endCol + 1,
                    fillType: "copy",
                    fillDirection: "right",
                    count: 1  // This would be calculated based on selection
                  });
                }
              } catch (error) {
                console.error("Failed to fill range:", error);
              }
              setShowFillOptions(null);
            }}
            style={{
              padding: "8px 12px",
              cursor: "pointer",
              fontSize: "13px",
              borderBottom: "1px solid #333",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Fill
          </div>
          <div
            onClick={async () => {
              // Fill with series
              try {
                if (showFillOptions.direction === "down") {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.endRow + 1,
                    targetStartCol: showFillOptions.range.startCol,
                    fillType: "series",
                    fillDirection: "down",
                    count: 1  // This would be calculated based on selection
                  });
                } else {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.startRow,
                    targetStartCol: showFillOptions.range.endCol + 1,
                    fillType: "series",
                    fillDirection: "right",
                    count: 1  // This would be calculated based on selection
                  });
                }
              } catch (error) {
                console.error("Failed to fill series:", error);
              }
              setShowFillOptions(null);
            }}
            style={{
              padding: "8px 12px",
              cursor: "pointer",
              fontSize: "13px",
              borderBottom: "1px solid #333",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Fill Series
          </div>
          <div
            onClick={async () => {
              // Fill with copy
              try {
                if (showFillOptions.direction === "down") {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.endRow + 1,
                    targetStartCol: showFillOptions.range.startCol,
                    fillType: "copy",
                    fillDirection: "down",
                    count: 1  // This would be calculated based on selection
                  });
                } else {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.startRow,
                    targetStartCol: showFillOptions.range.endCol + 1,
                    fillType: "copy",
                    fillDirection: "right",
                    count: 1  // This would be calculated based on selection
                  });
                }
              } catch (error) {
                console.error("Failed to copy cells:", error);
              }
              setShowFillOptions(null);
            }}
            style={{
              padding: "8px 12px",
              cursor: "pointer",
              fontSize: "13px",
              borderBottom: "1px solid #333",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Copy Cells
          </div>
          <div
            onClick={async () => {
              // Fill with formatting only
              try {
                if (showFillOptions.direction === "down") {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.endRow + 1,
                    targetStartCol: showFillOptions.range.startCol,
                    fillType: "formats_only",
                    fillDirection: "down",
                    count: 1  // This would be calculated based on selection
                  });
                } else {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.startRow,
                    targetStartCol: showFillOptions.range.endCol + 1,
                    fillType: "formats_only",
                    fillDirection: "right",
                    count: 1  // This would be calculated based on selection
                  });
                }
              } catch (error) {
                console.error("Failed to fill formatting only:", error);
              }
              setShowFillOptions(null);
            }}
            style={{
              padding: "8px 12px",
              cursor: "pointer",
              fontSize: "13px",
              borderBottom: "1px solid #333",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Fill Formatting Only
          </div>
          <div
            onClick={async () => {
              // Fill with values only
              try {
                if (showFillOptions.direction === "down") {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.endRow + 1,
                    targetStartCol: showFillOptions.range.startCol,
                    fillType: "values_only",
                    fillDirection: "down",
                    count: 1  // This would be calculated based on selection
                  });
                } else {
                  await invoke("fill_range_with_type", {
                    sheetId,
                    sourceStartRow: showFillOptions.range.startRow,
                    sourceStartCol: showFillOptions.range.startCol,
                    sourceEndRow: showFillOptions.range.endRow,
                    sourceEndCol: showFillOptions.range.endCol,
                    targetStartRow: showFillOptions.range.startRow,
                    targetStartCol: showFillOptions.range.endCol + 1,
                    fillType: "values_only",
                    fillDirection: "right",
                    count: 1  // This would be calculated based on selection
                  });
                }
              } catch (error) {
                console.error("Failed to fill values only:", error);
              }
              setShowFillOptions(null);
            }}
            style={{
              padding: "8px 12px",
              cursor: "pointer",
              fontSize: "13px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Fill Values Only
          </div>
        </div>
      )}
      </div>
    </div>
  );
}