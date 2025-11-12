import { useState } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import { DataTableResult } from "../types";

interface DataTableDialogProps {
  sheetId: string;
  isOpen: boolean;
  onClose: () => void;
}

const DataTableDialog = ({ sheetId, isOpen, onClose }: DataTableDialogProps) => {
  const [resultCell, setResultCell] = useState<string>(""); // e.g. "A1"
  const [inputCell, setInputCell] = useState<string>(""); // e.g. "B1"
  const [inputType, setInputType] = useState<"row" | "column" | "two_variable">("row");
  const [inputValues, setInputValues] = useState<string>(""); // comma-separated values
  const [inputCell2, setInputCell2] = useState<string>(""); // for two-variable
  const [inputValues2, setInputValues2] = useState<string>(""); // for two-variable
  const [result, setResult] = useState<DataTableResult | null>(null);
  const [isLoading, setIsLoading] = useState(false);

  if (!isOpen) {
    return null;
  }

  const handleRun = async () => {
    try {
      setIsLoading(true);

      // Parse input cells
      const resultCellRef = parseCellReference(resultCell);
      const inputCellRef = parseCellReference(inputCell);

      if (!resultCellRef || !inputCellRef) {
        alert("Invalid cell reference. Use format like 'A1'");
        return;
      }

      // Parse input values
      const inputValArray = inputValues
        .split(',')
        .map(val => val.trim())
        .filter(val => val !== '')
        .map(val => parseFloat(val));

      if (inputValArray.some(isNaN)) {
        alert("Invalid input values. Please enter numbers separated by commas.");
        return;
      }

      // Parse additional values for two-variable
      let inputValArray2: number[] = [];
      if (inputType === "two_variable") {
        const input2Ref = parseCellReference(inputCell2);
        if (!input2Ref) {
          alert("Invalid second input cell reference. Use format like 'A1'");
          return;
        }

        inputValArray2 = inputValues2
          .split(',')
          .map(val => val.trim())
          .filter(val => val !== '')
          .map(val => parseFloat(val));

        if (inputValArray2.some(isNaN)) {
          alert("Invalid secondary input values. Please enter numbers separated by commas.");
          return;
        }
      }

      // Call the data table command
      const result = await invoke<DataTableResult>("create_data_table", {
        sheetId,
        resultCellRow: resultCellRef.row,
        resultCellCol: resultCellRef.col,
        inputCellRow: inputCellRef.row,
        inputCellCol: inputCellRef.col,
        inputValues: inputValArray,
        inputType,
        inputValues2: inputType === "two_variable" ? inputValArray2 : undefined,
        inputCell2Row: inputType === "two_variable" ? parseCellReference(inputCell2)?.row : undefined,
        inputCell2Col: inputType === "two_variable" ? parseCellReference(inputCell2)?.col : undefined,
      });

      setResult(result);
    } catch (error) {
      console.error("Data table creation failed:", error);
      alert(`Data table creation failed: ${error}`);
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

  const resetForm = () => {
    setResultCell("");
    setInputCell("");
    setInputType("row");
    setInputValues("");
    setInputCell2("");
    setInputValues2("");
    setResult(null);
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h2>Data Table</h2>
          <button className="close-button" onClick={() => { onClose(); resetForm(); }}>×</button>
        </div>
        <div className="modal-body">
          <div style={{ marginBottom: '15px' }}>
            <label style={{ display: 'block', marginBottom: '5px' }}>
              Result Cell Formula (e.g., A1):
            </label>
            <input
              type="text"
              value={resultCell}
              onChange={(e) => setResultCell(e.target.value.toUpperCase())}
              placeholder="A1"
              style={{ width: '100px', padding: '5px' }}
              disabled={isLoading}
            />
          </div>

          <div style={{ marginBottom: '15px' }}>
            <label style={{ display: 'block', marginBottom: '5px' }}>
              Input Cell (e.g., B1):
            </label>
            <input
              type="text"
              value={inputCell}
              onChange={(e) => setInputCell(e.target.value.toUpperCase())}
              placeholder="B1"
              style={{ width: '100px', padding: '5px' }}
              disabled={isLoading}
            />
          </div>

          <div style={{ marginBottom: '15px' }}>
            <label style={{ display: 'block', marginBottom: '5px' }}>
              Input Type:
            </label>
            <select
              value={inputType}
              onChange={(e) => setInputType(e.target.value as "row" | "column" | "two_variable")}
              style={{ padding: '5px' }}
              disabled={isLoading}
            >
              <option value="row">Row Input</option>
              <option value="column">Column Input</option>
              <option value="two_variable">Two Variable</option>
            </select>
          </div>

          <div style={{ marginBottom: '15px' }}>
            <label style={{ display: 'block', marginBottom: '5px' }}>
              Input Values (comma separated):
            </label>
            <input
              type="text"
              value={inputValues}
              onChange={(e) => setInputValues(e.target.value)}
              placeholder="1,2,3,4,5"
              style={{ width: '200px', padding: '5px' }}
              disabled={isLoading}
            />
          </div>

          {inputType === "two_variable" && (
            <>
              <div style={{ marginBottom: '15px' }}>
                <label style={{ display: 'block', marginBottom: '5px' }}>
                  Second Input Cell (e.g., C1):
                </label>
                <input
                  type="text"
                  value={inputCell2}
                  onChange={(e) => setInputCell2(e.target.value.toUpperCase())}
                  placeholder="C1"
                  style={{ width: '100px', padding: '5px' }}
                  disabled={isLoading}
                />
              </div>

              <div style={{ marginBottom: '15px' }}>
                <label style={{ display: 'block', marginBottom: '5px' }}>
                  Second Input Values (comma separated):
                </label>
                <input
                  type="text"
                  value={inputValues2}
                  onChange={(e) => setInputValues2(e.target.value)}
                  placeholder="10,20,30"
                  style={{ width: '200px', padding: '5px' }}
                  disabled={isLoading}
                />
              </div>
            </>
          )}

          {result && (
            <div style={{ marginTop: '15px', padding: '10px', backgroundColor: '#f0f0f0', borderRadius: '4px' }}>
              <h3>Results:</h3>
              <p>Success: {result.success ? 'Yes' : 'No'}</p>
              {result.success && (
                <div>
                  <table style={{ borderCollapse: 'collapse', width: '100%', marginTop: '10px' }}>
                    <tbody>
                      {result.results.map((row, rowIndex) => (
                        <tr key={rowIndex}>
                          {row.map((val, colIndex) => (
                            <td
                              key={colIndex}
                              style={{
                                border: '1px solid #ccc',
                                padding: '4px',
                                textAlign: 'right',
                                backgroundColor: rowIndex === 0 ? '#e0e0e0' : '#fff'
                              }}
                            >
                              {val !== null && val !== undefined ? (typeof val === 'number' ? val.toFixed(4) : String(val)) : ''}
                            </td>
                          ))}
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
              {result.error && (
                <p style={{ color: 'red' }}>Error: {result.error}</p>
              )}
            </div>
          )}
        </div>
        <div className="modal-footer" style={{ display: 'flex', gap: '10px', justifyContent: 'flex-end' }}>
          <button onClick={() => { onClose(); resetForm(); }} disabled={isLoading}>
            Cancel
          </button>
          <button onClick={handleRun} disabled={isLoading}>
            {isLoading ? 'Creating...' : 'Create Table'}
          </button>
        </div>
      </div>
    </div>
  );
};

export default DataTableDialog;