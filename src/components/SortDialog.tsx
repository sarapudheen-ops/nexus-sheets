import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface SortDialogProps {
  isOpen: boolean;
  onClose: () => void;
  onSortApplied: () => void;
  sheetId: string;
  selection: {
    start: { row: number; col: number };
    end: { row: number; col: number };
  };
}

export default function SortDialog({ isOpen, onClose, onSortApplied, sheetId, selection }: SortDialogProps) {
  const [column, setColumn] = useState(selection.start.col);
  const [direction, setDirection] = useState<"asc" | "desc">("asc");

  const handleSort = async () => {
    try {
      await invoke("sort_range", {
        sheetId,
        startRow: selection.start.row,
        startCol: selection.start.col,
        endRow: selection.end.row,
        endCol: selection.end.col,
        criteria: {
          column: column,
          order: direction,
        },
      });
      onSortApplied();
    } catch (error) {
      console.error("Failed to sort range:", error);
    }
  };

  if (!isOpen) return null;

  return (
    <div className="modal-overlay">
      <div className="modal">
        <div className="modal-header">
          <h2>Sort Range</h2>
          <button onClick={onClose}>&times;</button>
        </div>
        <div className="modal-body">
          <label>
            Sort by column:
            <input
              type="number"
              value={column}
              onChange={(e) => setColumn(parseInt(e.target.value))}
              min={selection.start.col}
              max={selection.end.col}
            />
          </label>
          <label>
            Direction:
            <select value={direction} onChange={(e) => setDirection(e.target.value as "asc" | "desc")}>
              <option value="asc">Ascending</option>
              <option value="desc">Descending</option>
            </select>
          </label>
        </div>
        <div className="modal-footer">
          <button onClick={onClose}>Cancel</button>
          <button onClick={handleSort}>Sort</button>
        </div>
      </div>
    </div>
  );
}
