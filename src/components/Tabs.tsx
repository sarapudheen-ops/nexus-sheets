import { useState, useRef, useEffect } from "react";
import { SheetMetadata } from "../types";

interface TabsProps {
  sheets: SheetMetadata[];
  activeSheetId: string;
  onTabClick: (id: string) => void;
  onAddSheet: () => void;
  onDeleteSheet: (id: string) => void;
  onRenameSheet: (id: string, newName: string) => void;
  onReorderSheets: (sheetId: string, newIndex: number) => void;
  onDuplicateSheet: (id: string) => void;
  onHideSheet: (id: string) => void;
  onUnhideSheet: (id: string) => void;
  onSetTabColor: (id: string, color: string) => void;
  hiddenSheets?: string[]; // List of hidden sheet IDs
}

export default function Tabs({
  sheets,
  activeSheetId,
  onTabClick,
  onAddSheet,
  onDeleteSheet,
  onRenameSheet,
  onReorderSheets,
  onDuplicateSheet,
  onHideSheet,
  onUnhideSheet,
  onSetTabColor,
  hiddenSheets,
}: TabsProps) {
  const [renamingSheetId, setRenamingSheetId] = useState<string | null>(null);
  const [contextMenu, setContextMenu] = useState<{ 
    sheetId: string; 
    x: number; 
    y: number 
  } | null>(null);
  const [containerContextMenu, setContainerContextMenu] = useState<{ 
    x: number; 
    y: number 
  } | null>(null);
  const contextMenuRef = useRef<HTMLDivElement>(null);
  const containerContextMenuRef = useRef<HTMLDivElement>(null);

  // Close context menu when clicking outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (contextMenuRef.current && !contextMenuRef.current.contains(event.target as Node)) {
        setContextMenu(null);
      }
      if (containerContextMenuRef.current && !containerContextMenuRef.current.contains(event.target as Node)) {
        setContainerContextMenu(null);
      }
    };

    document.addEventListener("mousedown", handleClickOutside);
    return () => {
      document.removeEventListener("mousedown", handleClickOutside);
    };
  }, []);
  const [newSheetName, setNewSheetName] = useState<string>("");
  
  const startRename = (sheetId: string, currentName: string) => {
    setRenamingSheetId(sheetId);
    setNewSheetName(currentName);
  };
  
  const finishRename = (sheetId: string) => {
    if (newSheetName.trim() && newSheetName !== sheets.find(s => s.id === sheetId)?.name) {
      onRenameSheet(sheetId, newSheetName);
    }
    setRenamingSheetId(null);
  };
  
  const cancelRename = () => {
    setRenamingSheetId(null);
  };
  
  const handleKeyDown = (e: React.KeyboardEvent, sheetId: string) => {
    if (e.key === "Enter") {
      finishRename(sheetId);
    } else if (e.key === "Escape") {
      cancelRename();
    }
  };

  const handleDragStart = (e: React.DragEvent, sheetId: string) => {
    e.dataTransfer.setData("text/plain", sheetId);
  };

  const handleTabDragOver = (e: React.DragEvent, _sheetId: string) => {
    e.preventDefault(); // Necessary to allow drop
    e.currentTarget.classList.add('drag-over');
  };

  const handleTabDragLeave = (e: React.DragEvent) => {
    e.currentTarget.classList.remove('drag-over');
  };

  const handleTabDrop = (e: React.DragEvent, targetSheetId: string) => {
    e.preventDefault();
    e.currentTarget.classList.remove('drag-over');
    
    const draggedSheetId = e.dataTransfer.getData("text/plain");
    
    // Don't try to reorder if it's the same sheet or no drag actually happened
    if (draggedSheetId === targetSheetId) return;
    
    // Find the indices of the dragged and target sheet
    const draggedIndex = sheets.findIndex(sheet => sheet.id === draggedSheetId);
    const targetIndex = sheets.findIndex(sheet => sheet.id === targetSheetId);
    
    if (draggedIndex !== -1 && targetIndex !== -1) {
      // Calculate the new position based on drop location
      // If dropped to the right of target, place after target
      // If dropped to the left of target, place before target
      const rect = e.currentTarget.getBoundingClientRect();
      const x = e.clientX - rect.left;
      
      let newIndex = targetIndex;
      if (x > rect.width / 2) { // If dropped to the right half of the target tab
        newIndex = Math.min(targetIndex + 1, sheets.length - 1);
      } else { // If dropped to the left half of the target tab
        newIndex = Math.max(targetIndex - 1, 0);
      }
      
      // If newIndex is the same as the dragged sheet's position, no need to reorder
      if (newIndex !== draggedIndex) {
        onReorderSheets(draggedSheetId, newIndex);
      }
    }
  };

  // Filter out hidden sheets from the visible sheets list (if we want to hide them completely)
  // But for now, let's keep them visible as per standard behavior
  // The hidden sheets list will be used in the context menu for unhide functionality
  const hiddenSheetsList = hiddenSheets || [];
  
  return (
    <div 
      className="tabs-container"
      onContextMenu={(e) => {
        // Only show container context menu if not clicking on a specific sheet
        if (e.target === e.currentTarget) {
          e.preventDefault();
          setContainerContextMenu({
            x: e.clientX,
            y: e.clientY
          });
        }
      }}
    >
      {sheets.map((sheet) => (
        renamingSheetId === sheet.id ? (
          <input
            key={sheet.id}
            type="text"
            value={newSheetName}
            onChange={(e) => setNewSheetName(e.target.value)}
            onBlur={() => finishRename(sheet.id)}
            onKeyDown={(e) => handleKeyDown(e, sheet.id)}
            autoFocus
            className="sheet-rename-input"
            onClick={(e) => e.stopPropagation()}
            style={{
              height: "28px",
              padding: "2px 8px",
              margin: "6px 2px",
              border: "2px solid #4a90e2",
              borderRadius: "3px",
              fontSize: "14px",
              backgroundColor: "#2a2a2a",
              color: "white",
              outline: "none",
              width: "120px",
            }}
            onFocus={(e) => e.target.select()} // Select all text when focused
          />
        ) : (
            <button
              className={`tab ${sheet.id === activeSheetId ? "active" : ""}`}
              onClick={() => onTabClick(sheet.id)}
              onDoubleClick={() => startRename(sheet.id, sheet.name)}
              onContextMenu={(e) => {
                e.preventDefault();
                setContextMenu({
                  sheetId: sheet.id,
                  x: e.clientX,
                  y: e.clientY
                });
              }}
              draggable
              onDragStart={(e) => handleDragStart(e, sheet.id)}
              onDragOver={(e) => handleTabDragOver(e, sheet.id)}
              onDragLeave={handleTabDragLeave}
              onDrop={(e) => handleTabDrop(e, sheet.id)}
              style={{
                borderLeft: sheet.tab_color ? `4px solid ${sheet.tab_color}` : undefined,
              }}
            >
              {sheet.name}
              {hiddenSheetsList.includes(sheet.id) && (
                <span style={{ fontSize: "10px", marginLeft: "4px", opacity: 0.7 }}>(Hidden)</span>
              )}
            </button>
        )
      ))}
      <button className="tab-add" onClick={onAddSheet}>
        +
      </button>
      
      {/* Context menu for tabs */}
      {contextMenu && (
        <div
          ref={contextMenuRef}
          style={{
            position: "fixed",
            left: `${contextMenu.x}px`,
            top: `${contextMenu.y}px`,
            backgroundColor: "#2a2a2a",
            border: "1px solid #444",
            borderRadius: "4px",
            padding: "4px 0",
            zIndex: 1000,
            minWidth: "150px",
            boxShadow: "0 4px 12px rgba(0,0,0,0.5)",
          }}
        >
          <div
            onClick={() => {
              onDuplicateSheet(contextMenu.sheetId);
              setContextMenu(null);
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
            Duplicate
          </div>
          <div
            onClick={() => {
              // Check if sheet is currently hidden
              // For now, we'll assume a simple toggle - in a real implementation
              // you'd need to know the hidden state from the backend
              // For now, just call hideSheet
              onHideSheet(contextMenu.sheetId);
              setContextMenu(null);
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
            Hide
          </div>
          <div
            onClick={() => {
              // Open color picker dialog
              const newColor = prompt("Enter hex color (e.g. #FF0000):", "#FFFFFF");
              if (newColor) {
                onSetTabColor(contextMenu.sheetId, newColor);
              }
              setContextMenu(null);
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
            Set Tab Color
          </div>
          <div
            onClick={() => {
              startRename(contextMenu.sheetId, sheets.find(s => s.id === contextMenu.sheetId)?.name || "");
              setContextMenu(null);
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
            Rename
          </div>
          <div
            onClick={() => {
              onDeleteSheet(contextMenu.sheetId);
              setContextMenu(null);
            }}
            style={{
              padding: "8px 12px",
              cursor: "pointer",
              fontSize: "13px",
              color: "#e74c3c",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#3a3a3a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            Delete
          </div>
        </div>
      )}
      
      {/* Container context menu for hidden sheets */}
      {containerContextMenu && (
        <div
          ref={containerContextMenuRef}
          style={{
            position: "fixed",
            left: `${containerContextMenu.x}px`,
            top: `${containerContextMenu.y}px`,
            backgroundColor: "#2a2a2a",
            border: "1px solid #444",
            borderRadius: "4px",
            padding: "4px 0",
            zIndex: 1000,
            minWidth: "150px",
            boxShadow: "0 4px 12px rgba(0,0,0,0.5)",
          }}
        >
          <div
            style={{
              padding: "8px 12px",
              fontSize: "13px",
              color: "#aaa",
              borderBottom: "1px solid #333",
            }}
          >
            Hidden Sheets:
          </div>
          {hiddenSheetsList.length > 0 ? (
            hiddenSheetsList.map((sheetId) => {
              const sheet = sheets.find(s => s.id === sheetId);
              return sheet ? (
                <div
                  key={sheetId}
                  onClick={() => {
                    onUnhideSheet(sheetId);
                    setContainerContextMenu(null);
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
                  {sheet.name}
                </div>
              ) : null;
            })
          ) : (
            <div
              style={{
                padding: "8px 12px",
                fontSize: "13px",
                color: "#777",
                fontStyle: "italic",
              }}
            >
              No hidden sheets
            </div>
          )}
        </div>
      )}
    </div>
  );
}
