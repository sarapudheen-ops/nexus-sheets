import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface FilterDialogProps {
  isOpen: boolean;
  onClose: () => void;
  onFilterApplied: () => void;
  sheetId: string;
  selection: {
    start: { row: number; col: number };
    end: { row: number; col: number };
  };
}

export default function FilterDialog({ isOpen, onClose, onFilterApplied, sheetId, selection }: FilterDialogProps) {
  const [column, setColumn] = useState(selection.start.col);
  const [criteria, setCriteria] = useState("");

  const handleFilter = async () => {
    try {
      await invoke("apply_filter", {
        sheetId,
        startRow: selection.start.row,
        endRow: selection.end.row,
        criteria: {
          column: column,
          value: criteria,
        },
      });
      onFilterApplied();
    } catch (error) {
      console.error("Failed to apply filter:", error);
    }
  };

  const handleClearFilter = async () => {
    try {
      await invoke("clear_filter", { sheetId });
      onFilterApplied();
    } catch (error) {
      console.error("Failed to clear filter:", error);
    }
  };

  if (!isOpen) return null;

  return (
    <div className="modal-overlay">
      <div className="modal">
        <div className="modal-header">
          <h2>Filter</h2>
          <button onClick={onClose}>&times;</button>
        </div>
        <div className="modal-body">
          <label>
            Filter column:
            <input
              type="number"
              value={column}
              onChange={(e) => setColumn(parseInt(e.target.value))}
              min={selection.start.col}
              max={selection.end.col}
            />
          </label>
          <label>
            Criteria (contains):
            <input type="text" value={criteria} onChange={(e) => setCriteria(e.target.value)} />
          </label>
        </div>
        <div className="modal-footer">
          <button onClick={onClose}>Cancel</button>
          <button onClick={handleClearFilter}>Clear Filter</button>
          <button onClick={handleFilter}>Filter</button>
        </div>
      </div>
    </div>
  );
}
