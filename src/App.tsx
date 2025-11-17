import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { SheetMetadata, Chart as ChartType, PageSetup } from "./types";
import { coordsToExcelRef } from "./utils/coordinates";
import Grid from "./components/Grid";
import Tabs from "./components/Tabs";
import FormulaBar from "./components/FormulaBar";
import FormatToolbar from "./components/FormatToolbar";
import Chart from "./components/Chart";
import NameManager from "./components/NameManager";
import FindReplace from "./components/FindReplace";
import ChartDialog from "./components/ChartDialog";
import SheetProtection from "./components/SheetProtection";
import PrintPreview from "./components/PrintPreview";
import MenuBar from "./components/MenuBar";
import FormatCellsDialog from "./components/FormatCellsDialog";
import SortDialog from "./components/SortDialog";
import FilterDialog from "./components/FilterDialog";

function App() {
  const [sheets, setSheets] = useState<SheetMetadata[]>([]);
  const [activeSheetId, setActiveSheetId] = useState<string>("");
  const [loading, setLoading] = useState(true);
  const [selectedCell, setSelectedCell] = useState<{
    row: number;
    col: number;
    value: string;
    formula?: string;
    isFormula: boolean;
  } | null>(null);
  const [formulaBarValue, setFormulaBarValue] = useState("");
  const [charts, setCharts] = useState<ChartType[]>([]);
  const [isNameManagerOpen, setIsNameManagerOpen] = useState(false);
  const [findReplaceMode, setFindReplaceMode] = useState<"find" | "replace" | null>(null);
  const [isChartDialogOpen, setIsChartDialogOpen] = useState(false);
  const [editingChart, setEditingChart] = useState<ChartType | null>(null);
  const [isSheetProtectionOpen, setIsSheetProtectionOpen] = useState(false);
  const [isPrintPreviewOpen, setIsPrintPreviewOpen] = useState(false);
  const [isFormatCellsOpen, setIsFormatCellsOpen] = useState(false);
  const [isSortDialogOpen, setIsSortDialogOpen] = useState(false);
  const [isFilterDialogOpen, setIsFilterDialogOpen] = useState(false);
  const [selection, setSelection] = useState<{
    start: { row: number; col: number };
    end: { row: number; col: number };
  } | null>(null);

  useEffect(() => {
    loadSheets();
  }, []);

  useEffect(() => {
    if (activeSheetId) {
      loadCharts();
    }
  }, [activeSheetId]);

  // Keyboard shortcuts
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      // Ctrl+S for Save
      if (e.ctrlKey && e.key === "s") {
        e.preventDefault();
        handleSaveWorkbook();
      }
      // Ctrl+F for Find
      else if (e.ctrlKey && e.key === "f") {
        e.preventDefault();
        setFindReplaceMode("find");
      }
      // Ctrl+H for Replace
      else if (e.ctrlKey && e.key === "h") {
        e.preventDefault();
        setFindReplaceMode("replace");
      }
      // Ctrl+Z for Undo
      else if (e.ctrlKey && e.key === "z") {
        e.preventDefault();
        handleUndo();
      }
      // Ctrl+Y for Redo
      else if (e.ctrlKey && e.key === "y") {
        e.preventDefault();
        handleRedo();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, []);

  // Listen for print dialog and PDF export triggers from Tauri
  useEffect(() => {
    const unlistenPrint = listen("trigger-print-dialog", () => {
      window.print();
    });
    
    const unlistenPdf = listen("trigger-pdf-export", (_event) => {
      // For PDF export, we'll generate the HTML, show it in a new window, then print it to PDF
      // This is a browser feature - when print dialog opens, user can choose "Save as PDF"
      // For better PDF export experience, we could also use libraries like jsPDF
      
      // For now, we'll use the same approach as regular printing
      // But ideally, we'd have more sophisticated PDF handling
      window.print(); // This will open the print dialog where user can choose "Save as PDF"
    });

    return () => {
      unlistenPrint.then(un => un()).catch(() => {});
      unlistenPdf.then(un => un()).catch(() => {});
    };
  }, []);

  const loadSheets = async () => {
    try {
      const allSheets = await invoke<SheetMetadata[]>("get_all_sheets");
      if (!allSheets || allSheets.length === 0) {
        // Create a default sheet on first run to ensure grid renders
        const newSheetId = await invoke<string>("create_sheet", { name: "Sheet 1" });
        const refreshed = await invoke<SheetMetadata[]>("get_all_sheets");
        setSheets(refreshed);
        setActiveSheetId(newSheetId);
      } else {
        setSheets(allSheets);
        if (!activeSheetId) {
          setActiveSheetId(allSheets[0].id);
        }
      }
    } catch (error) {
      console.error("Failed to load sheets:", error);
    } finally {
      setLoading(false);
    }
  };

  const loadCharts = async () => {
    try {
      // Some backends may not accept sheetId; try with and then without.
      let sheetCharts: ChartType[] = [] as ChartType[];
      try {
        sheetCharts = await invoke<ChartType[]>("get_charts", { sheetId: activeSheetId });
      } catch {
        try {
          sheetCharts = await invoke<ChartType[]>("get_charts");
        } catch {
          sheetCharts = [] as ChartType[];
        }
      }
      setCharts(sheetCharts || []);
    } catch (error) {
      console.error("Failed to load charts:", error);
    }
  };

  const createSheet = async () => {
    try {
      const newSheetId = await invoke<string>("create_sheet", {
        name: `Sheet ${sheets.length + 1}`,
      });
      await loadSheets();
      setActiveSheetId(newSheetId);
    } catch (error) {
      console.error("Failed to create sheet:", error);
    }
  };

  const deleteSheet = async (sheetId: string) => {
    try {
      await invoke("delete_sheet", { sheetId });
      await loadSheets();
      if (activeSheetId === sheetId && sheets.length > 1) {
        setActiveSheetId(sheets.find((s) => s.id !== sheetId)?.id || "");
      }
    } catch (error) {
      console.error("Failed to delete sheet:", error);
    }
  };

  const renameSheet = async (sheetId: string, newName: string) => {
    try {
      await invoke("rename_sheet", { 
        sheetId, 
        newName 
      });
      await loadSheets();
    } catch (error) {
      console.error("Failed to rename sheet:", error);
      alert(`Rename failed: ${error}`);
    }
  };

  const reorderSheets = async (sheetId: string, newIndex: number) => {
    try {
      await invoke("reorder_sheets", { 
        sheetId, 
        newIndex 
      });
      await loadSheets();
    } catch (error) {
      console.error("Failed to reorder sheets:", error);
      alert(`Reorder failed: ${error}`);
    }
  };

  const duplicateSheet = async (sheetId: string) => {
    try {
      await invoke("duplicate_sheet", { 
        sheetId,
        newName: null  // Use default naming
      });
      await loadSheets();
    } catch (error) {
      console.error("Failed to duplicate sheet:", error);
      alert(`Duplicate failed: ${error}`);
    }
  };

  const hideSheet = async (sheetId: string) => {
    try {
      await invoke("hide_sheet", { sheetId });
      await loadSheets(); // Reload to reflect changes
    } catch (error) {
      console.error("Failed to hide sheet:", error);
      alert(`Hide failed: ${error}`);
    }
  };

  const unhideSheet = async (sheetId: string) => {
    try {
      await invoke("unhide_sheet", { sheetId });
      await loadSheets(); // Reload to reflect changes
    } catch (error) {
      console.error("Failed to unhide sheet:", error);
      alert(`Unhide failed: ${error}`);
    }
  };

  const setTabColor = async (sheetId: string, color: string) => {
    try {
      await invoke("set_sheet_tab_color", { 
        sheetId,
        color
      });
      await loadSheets(); // Reload to reflect changes
    } catch (error) {
      console.error("Failed to set tab color:", error);
      alert(`Set tab color failed: ${error}`);
    }
  };

  const handleCellSelect = (
    row: number,
    col: number,
    value: string,
    formula?: string,
    isFormula?: boolean
  ) => {
    // Validate coordinates before setting
    if (row < 0 || col < 0) {
      console.error('Invalid cell selection coordinates:', { row, col });
      return;
    }

    setSelectedCell({
      row,
      col,
      value,
      formula,
      isFormula: isFormula || false,
    });
    setFormulaBarValue(isFormula && formula ? formula : value);
  };

  const handleFormulaBarSubmit = async () => {
    if (selectedCell && activeSheetId) {
      try {
        await invoke("update_cell", {
          sheetId: activeSheetId,
          row: selectedCell.row,
          col: selectedCell.col,
          value: formulaBarValue,
        });
        // Trigger reload by clearing selected cell
        setSelectedCell(null);
      } catch (error) {
        console.error("Failed to update cell:", error);
        alert(`Error: ${error}`);
      }
    }
  };

  // Remove this function - now using coordsToExcelRef from utils

  const getCellRef = () => {
    if (!selectedCell) return "";
    try {
      return coordsToExcelRef(selectedCell.row, selectedCell.col);
    } catch (error) {
      console.error('Error converting coordinates to Excel reference:', error);
      return "A1";
    }
  };

  const handleNavigateToCell = (sheetId: string, row: number, col: number) => {
    // Validate coordinates
    if (row < 0 || col < 0) {
      console.error('Invalid cell coordinates:', { row, col });
      return;
    }

    // Switch to the sheet if needed
    if (sheetId !== activeSheetId) {
      setActiveSheetId(sheetId);
    }
    
    // Select the cell (Grid component will handle scrolling)
    setSelectedCell({
      row,
      col,
      value: "",
      isFormula: false,
    });
  };

  const handleUndo = async () => {
    try {
      const description = await invoke<string>("undo");
      console.log("Undid:", description);
      // Trigger grid refresh by clearing selected cell
      setSelectedCell(null);
    } catch (error) {
      console.error("Failed to undo:", error);
      // Don't show alert for "Nothing to undo" message
      if (error !== "Nothing to undo") {
        alert(`Error: ${error}`);
      }
    }
  };

  const handleRedo = async () => {
    try {
      const description = await invoke<string>("redo");
      console.log("Redid:", description);
      // Trigger grid refresh by clearing selected cell
      setSelectedCell(null);
    } catch (error) {
      console.error("Failed to redo:", error);
      // Don't show alert for "Nothing to redo" message
      if (error !== "Nothing to redo") {
        alert(`Error: ${error}`);
      }
    }
  };

  if (loading) {
    return (
      <div className="app">
        <div className="loading">Loading...</div>
      </div>
    );
  }

  const handleFormatApplied = () => {
    // Trigger grid refresh by clearing and resetting selected cell
    if (selectedCell) {
      const temp = selectedCell;
      setSelectedCell(null);
      setTimeout(() => setSelectedCell(temp), 0);
    }
  };

  const handleChartUpdate = async (chart: ChartType) => {
    try {
      await invoke("update_chart", {
        sheetId: activeSheetId,
        chartId: chart.id,
        chart,
      });
      await loadCharts();
    } catch (error) {
      console.error("Failed to update chart:", error);
    }
  };

  const handleChartDelete = async (chartId: string) => {
    try {
      await invoke("delete_chart", {
        sheetId: activeSheetId,
        chartId,
      });
      await loadCharts();
    } catch (error) {
      console.error("Failed to delete chart:", error);
    }
  };

  const handleChartEdit = (chart: ChartType) => {
    setEditingChart(chart);
    setIsChartDialogOpen(true);
  };

  const handleChartDialogClose = () => {
    setIsChartDialogOpen(false);
    setEditingChart(null);
  };

  const handleChartCreated = async () => {
    await loadCharts();
  };

  const handleImportFile = async () => {
    try {
      // Use the Tauri dialog to open file
      const filePath = await invoke<string | null>("open_file_dialog");
      
      if (filePath) {
        // Determine file type from extension
        const fileExt = filePath.toLowerCase().split('.').pop();
        let fileType = "excel"; // default
        
        if (fileExt === "csv") {
          fileType = "csv";
        } else if (fileExt === "xls") {
          fileType = "excel";
        }
        
        // Import the file
        await invoke("import_file", {
          filePath,
          fileType
        });
        
        // Reload sheets after import
        await loadSheets();
        alert("File imported successfully!");
      }
    } catch (error) {
      console.error("Failed to import file:", error);
      alert(`Import failed: ${error}`);
    }
  };

  const handleSaveWorkbook = async () => {
    try {
      // Use the Tauri dialog to save file with .kss extension
      const filePath = await invoke<string | null>("save_file_dialog", { 
        file_type: "native"  // native .kss format
      });
      
      if (filePath) {
        // Ensure the file has .kss extension
        const finalPath = filePath.endsWith('.kss') ? filePath : `${filePath}.kss`;
        
        // Save the workbook in native format
        await invoke("save_workbook", {
          filePath: finalPath
        });
        
        alert("Workbook saved successfully!");
      }
    } catch (error) {
      console.error("Failed to save workbook:", error);
      alert(`Save failed: ${error}`);
    }
  };

  const handleExportFile = async () => {
    try {
      // Use the Tauri dialog to save file
      const filePath = await invoke<string | null>("save_file_dialog", { 
        file_type: "excel"  // default to Excel
      });
      
      if (filePath) {
        // Determine file type from extension
        const fileExt = filePath.toLowerCase().split('.').pop();
        let fileType = "excel"; // default
        
        if (fileExt === "csv") {
          fileType = "csv";
        }
        
        // Export the file
        await invoke("export_file", {
          filePath,
          fileType
        });
        
        alert("File exported successfully!");
      }
    } catch (error) {
      console.error("Failed to export file:", error);
      alert(`Export failed: ${error}`);
    }
  };

  const handlePrint = async () => {
    try {
      // Get the current page setup for the sheet
      await invoke<PageSetup>("get_page_setup", {
        sheetId: activeSheetId
      });

      // Open print preview
      setIsPrintPreviewOpen(true);
    } catch (error) {
      console.error("Failed to get page setup for printing:", error);
      alert(`Print setup failed: ${error}`);
    }
  };

  const handleSortApplied = () => {
    setIsSortDialogOpen(false);
    loadSheets();
  };

  return (
    <div className="app">
      <MenuBar
        onNewSheet={createSheet}
        onOpen={handleImportFile}
        onSave={handleSaveWorkbook}
        onExport={handleExportFile}
        onPrint={handlePrint}
        onUndo={handleUndo}
        onRedo={handleRedo}
        onFind={() => setFindReplaceMode("find")}
        onReplace={() => setFindReplaceMode("replace")}
        onNameManager={() => setIsNameManagerOpen(true)}
        onChartDialog={() => setIsChartDialogOpen(true)}
        onSheetProtection={() => setIsSheetProtectionOpen(true)}
        onFormatCells={() => setIsFormatCellsOpen(true)}
        onSort={() => setIsSortDialogOpen(true)}
        onFilter={() => setIsFilterDialogOpen(true)}
      />
      <FormulaBar
        cellRef={getCellRef()}
        value={selectedCell?.value || ""}
        formula={selectedCell?.formula}
        isFormula={selectedCell?.isFormula || false}
        onValueChange={setFormulaBarValue}
        onSubmit={handleFormulaBarSubmit}
      />
      <FormatToolbar
        sheetId={activeSheetId}
        selectedCell={
          selectedCell ? { row: selectedCell.row, col: selectedCell.col } : null
        }
        onFormatApplied={handleFormatApplied}
      />
      <div className="toolbar">
        <button className="btn-primary icon-btn" onClick={handleUndo} title="Undo (Ctrl+Z)">↶</button>
        <button className="btn-primary icon-btn" onClick={handleRedo} title="Redo (Ctrl+Y)">↷</button>
        <button className="btn-primary icon-btn" onClick={() => setIsNameManagerOpen(true)} title="Name Manager">Nm</button>
        <button className="btn-primary icon-btn" onClick={() => setFindReplaceMode("find")} title="Find (Ctrl+F)">F</button>
        <button className="btn-primary icon-btn" onClick={() => setFindReplaceMode("replace")} title="Replace (Ctrl+H)">R</button>
        <button className="btn-primary icon-btn" onClick={() => setIsChartDialogOpen(true)} title="Create Chart">📊</button>
        <button className="btn-primary icon-btn" onClick={() => setIsSheetProtectionOpen(true)} title="Sheet Protection">🔒</button>
        <button className="btn-primary icon-btn" onClick={handleSaveWorkbook} title="Save Workbook">💾</button>
        <button className="btn-primary icon-btn" onClick={handleImportFile} title="Import File">📥</button>
        <button className="btn-primary icon-btn" onClick={handleExportFile} title="Export File">📤</button>
        <button className="btn-primary icon-btn" onClick={handlePrint} title="Print / Export PDF">🖨️</button>
      </div>
      <Tabs
        sheets={sheets}
        activeSheetId={activeSheetId}
        onTabClick={setActiveSheetId}
        onAddSheet={createSheet}
        onDeleteSheet={deleteSheet}
        onRenameSheet={renameSheet}
        onReorderSheets={reorderSheets}
        onDuplicateSheet={duplicateSheet}
        onHideSheet={hideSheet}
        onUnhideSheet={unhideSheet}
        onSetTabColor={setTabColor}
        hiddenSheets={sheets.filter(sheet => sheet.hidden).map(sheet => sheet.id)}
      />
      <div className="grid-container" style={{ position: 'relative' }}>
        {activeSheetId && (
          <>
            <Grid
              sheetId={activeSheetId}
              onCellSelect={handleCellSelect}
              onSelectionChange={(newSelection) => {
                if (newSelection) {
                  setSelection({
                    start: { row: newSelection.start_row, col: newSelection.start_col },
                    end: { row: newSelection.end_row, col: newSelection.end_col },
                  });
                } else {
                  setSelection(null);
                }
              }}
            />
            {charts.map((chart) => (
              <Chart
                key={chart.id}
                chart={chart}
                sheetId={activeSheetId}
                onUpdate={handleChartUpdate}
                onDelete={handleChartDelete}
                onEdit={handleChartEdit}
              />
            ))}
          </>
        )}
      </div>
      <NameManager
        isOpen={isNameManagerOpen}
        onClose={() => setIsNameManagerOpen(false)}
        sheets={sheets}
        currentSheetId={activeSheetId}
      />
      <FindReplace
        isOpen={findReplaceMode !== null}
        onClose={() => setFindReplaceMode(null)}
        mode={findReplaceMode || "find"}
        currentSheetId={activeSheetId}
        onNavigateToCell={handleNavigateToCell}
      />
      <ChartDialog
        isOpen={isChartDialogOpen}
        onClose={handleChartDialogClose}
        sheetId={activeSheetId}
        existingChart={editingChart}
        onChartCreated={handleChartCreated}
      />
      <SheetProtection
        isOpen={isSheetProtectionOpen}
        onClose={() => setIsSheetProtectionOpen(false)}
        sheetId={activeSheetId}
      />
      <PrintPreview
        sheetId={activeSheetId}
        isOpen={isPrintPreviewOpen}
        onClose={() => setIsPrintPreviewOpen(false)}
      />
      <FormatCellsDialog
        isOpen={isFormatCellsOpen}
        onClose={() => setIsFormatCellsOpen(false)}
        sheetId={activeSheetId}
        selectedCell={selectedCell}
        onFormatApplied={handleFormatApplied}
      />
      {selection && (
        <SortDialog
          isOpen={isSortDialogOpen}
          onClose={() => setIsSortDialogOpen(false)}
          sheetId={activeSheetId}
          selection={selection}
          onSortApplied={handleSortApplied}
        />
      )}
      {selection && (
        <FilterDialog
          isOpen={isFilterDialogOpen}
          onClose={() => setIsFilterDialogOpen(false)}
          onFilterApplied={() => {
            setIsFilterDialogOpen(false);
            // Add logic to refresh the grid
          }}
          sheetId={activeSheetId}
          selection={selection}
        />
      )}
    </div>
  );
}

export default App;
