import { useState } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import { GoalSeekParams, GoalSeekResult } from "../types";

interface GoalSeekDialogProps {
  sheetId: string;
  isOpen: boolean;
  onClose: () => void;
}

const GoalSeekDialog = ({ sheetId, isOpen, onClose }: GoalSeekDialogProps) => {
  const [targetCell, setTargetCell] = useState<string>(""); // e.g. "A1"
  const [targetValue, setTargetValue] = useState<string>("");
  const [changingCell, setChangingCell] = useState<string>(""); // e.g. "B1"
  const [result, setResult] = useState<GoalSeekResult | null>(null);
  const [isLoading, setIsLoading] = useState(false);

  if (!isOpen) {
    return null;
  }

  const handleRun = async () => {
    try {
      setIsLoading(true);
      
      // Convert cell references to row/col indices
      const targetCellRef = parseCellReference(targetCell);
      const changingCellRef = parseCellReference(changingCell);
      
      if (!targetCellRef || !changingCellRef) {
        alert("Invalid cell reference. Use format like 'A1'");
        return;
      }
      
      const params: GoalSeekParams = {
        target_cell_row: targetCellRef.row,
        target_cell_col: targetCellRef.col,
        target_value: parseFloat(targetValue),
        changing_cell_row: changingCellRef.row,
        changing_cell_col: changingCellRef.col,
      };

      // Call the goal seek command
      const result = await invoke<GoalSeekResult>("goal_seek", {
        sheetId,
        targetCellRow: params.target_cell_row,
        targetCellCol: params.target_cell_col,
        targetValue: params.target_value,
        changingCellRow: params.changing_cell_row,
        changingCellCol: params.changing_cell_col,
      });
      
      setResult(result);
    } catch (error) {
      console.error("Goal seek failed:", error);
      alert(`Goal seek failed: ${error}`);
    } finally {
      setIsLoading(false);
    }
  };

  const parseCellReference = (cellRef: string): { row: number; col: number } | null => {
    const match = cellRef.match(/^([A-Z]+)(\d+)$/i);
    if (!match) return null;

    const [, colStr, rowStr] = match;
    const row = parseInt(rowStr, 10) - 1; // Convert to 0-based index
    const col = colStringToNumber(colStr.toUpperCase());
    
    if (isNaN(row) || isNaN(col)) return null;
    
    return { row, col };
  };

  const colStringToNumber = (colStr: string): number => {
    let num = 0;
    for (let i = 0; i < colStr.length; i++) {
      num = num * 26 + (colStr.charCodeAt(i) - 'A'.charCodeAt(0) + 1);
    }
    return num - 1; // Convert to 0-based index
  };

  // const colNumberToString = (col: number): string => {
  //   let str = '';
  //   let n = col + 1;
  //   while (n > 0) {
  //     n--;
  //     str = String.fromCharCode(n % 26 + 'A'.charCodeAt(0)) + str;
  //     n = Math.floor(n / 26);
  //   }
  //   return str;
  // };

  // Helper function to convert cell indices to string format (e.g., A1)
  // const cellIndexToString = (row: number, col: number): string => {
  //   return `${colNumberToString(col)}${row + 1}`;
  // };

  const resetForm = () => {
    setTargetCell("");
    setTargetValue("");
    setChangingCell("");
    setResult(null);
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h2>Goal Seek</h2>
          <button className="close-button" onClick={() => { onClose(); resetForm(); }}>×</button>
        </div>
        <div className="modal-body">
          <div style={{ marginBottom: '15px' }}>
            <label style={{ display: 'block', marginBottom: '5px' }}>
              Target Cell (e.g., A1):
            </label>
            <input
              type="text"
              value={targetCell}
              onChange={(e) => setTargetCell(e.target.value.toUpperCase())}
              placeholder="A1"
              style={{ width: '100px', padding: '5px' }}
              disabled={isLoading}
            />
          </div>
          
          <div style={{ marginBottom: '15px' }}>
            <label style={{ display: 'block', marginBottom: '5px' }}>
              Target Value:
            </label>
            <input
              type="number"
              value={targetValue}
              onChange={(e) => setTargetValue(e.target.value)}
              placeholder="0"
              style={{ width: '100px', padding: '5px' }}
              disabled={isLoading}
            />
          </div>
          
          <div style={{ marginBottom: '15px' }}>
            <label style={{ display: 'block', marginBottom: '5px' }}>
              Changing Cell (e.g., B1):
            </label>
            <input
              type="text"
              value={changingCell}
              onChange={(e) => setChangingCell(e.target.value.toUpperCase())}
              placeholder="B1"
              style={{ width: '100px', padding: '5px' }}
              disabled={isLoading}
            />
          </div>
          
          {result && (
            <div style={{ marginTop: '15px', padding: '10px', backgroundColor: '#f0f0f0', borderRadius: '4px' }}>
              <h3>Result:</h3>
              <p>Success: {result.success ? 'Yes' : 'No'}</p>
              <p>Iterations: {result.iterations}</p>
              {result.success ? (
                <p>Achieved Value: {result.achieved_value.toFixed(4)}</p>
              ) : (
                <p>Error: {result.error}</p>
              )}
            </div>
          )}
        </div>
        <div className="modal-footer" style={{ display: 'flex', gap: '10px', justifyContent: 'flex-end' }}>
          <button onClick={() => { onClose(); resetForm(); }} disabled={isLoading}>Cancel</button>
          <button onClick={handleRun} disabled={isLoading}>
            {isLoading ? 'Running...' : 'Run Goal Seek'}
          </button>
        </div>
      </div>
    </div>
  );
};

export default GoalSeekDialog;