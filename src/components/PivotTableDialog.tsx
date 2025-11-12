import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";

interface PivotTableDialogProps {
  isOpen: boolean;
  onClose: () => void;
  sheetId: string;
  sourceRange?: string;
}

export default function PivotTableDialog({
  isOpen,
  onClose,
  sheetId,
  sourceRange = "",
}: PivotTableDialogProps) {
  const [pivotName, setPivotName] = useState("Pivot Table 1");
  const [range, setRange] = useState(sourceRange);
  const [availableFields, setAvailableFields] = useState<string[]>([]);
  const [rowFields, setRowFields] = useState<string[]>([]);
  const [columnFields, setColumnFields] = useState<string[]>([]);
  const [valueFields, setValueFields] = useState<Array<{ field: string; aggregation: string }>>([]);
  const [filterFields, setFilterFields] = useState<string[]>([]);

  useEffect(() => {
    if (isOpen && range) {
      // Parse the range and extract column headers
      // For now, we'll use dummy data
      setAvailableFields(["Product", "Region", "Sales", "Quantity", "Date"]);
    }
  }, [isOpen, range]);

  const handleCreate = async () => {
    try {
      const pivotId = `pivot_${Date.now()}`;
      
      await invoke("create_pivot_table", {
        sheetId,
        pivotTableId: pivotId,
        name: pivotName,
        sourceRange: range,
        rowFields,
        columnFields,
        valueFields: valueFields.map(vf => [vf.field, vf.aggregation]),
        filterFields,
      });

      // Refresh the pivot table to calculate data
      await invoke("refresh_pivot_table", {
        sheetId,
        pivotTableId: pivotId,
      });

      onClose();
    } catch (error) {
      console.error("Failed to create pivot table:", error);
      alert(`Error: ${error}`);
    }
  };

  const addToRowFields = (field: string) => {
    if (!rowFields.includes(field)) {
      setRowFields([...rowFields, field]);
    }
  };

  const addToColumnFields = (field: string) => {
    if (!columnFields.includes(field)) {
      setColumnFields([...columnFields, field]);
    }
  };

  const addToValueFields = (field: string) => {
    if (!valueFields.find(vf => vf.field === field)) {
      setValueFields([...valueFields, { field, aggregation: "sum" }]);
    }
  };

  const addToFilterFields = (field: string) => {
    if (!filterFields.includes(field)) {
      setFilterFields([...filterFields, field]);
    }
  };

  if (!isOpen) return null;

  return (
    <div
      style={{
        position: "fixed",
        top: 0,
        left: 0,
        right: 0,
        bottom: 0,
        backgroundColor: "rgba(0, 0, 0, 0.7)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        zIndex: 1000,
      }}
      onClick={onClose}
    >
      <div
        style={{
          backgroundColor: "#2a2a2a",
          borderRadius: "8px",
          padding: "24px",
          width: "800px",
          maxHeight: "80vh",
          overflow: "auto",
          color: "#ccc",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <h2 style={{ marginTop: 0, color: "#fff" }}>Create Pivot Table</h2>

        <div style={{ marginBottom: "16px" }}>
          <label style={{ display: "block", marginBottom: "8px" }}>
            Pivot Table Name:
          </label>
          <input
            type="text"
            value={pivotName}
            onChange={(e) => setPivotName(e.target.value)}
            style={{
              width: "100%",
              padding: "8px",
              backgroundColor: "#1e1e1e",
              border: "1px solid #444",
              borderRadius: "4px",
              color: "#ccc",
            }}
          />
        </div>

        <div style={{ marginBottom: "16px" }}>
          <label style={{ display: "block", marginBottom: "8px" }}>
            Source Range:
          </label>
          <input
            type="text"
            value={range}
            onChange={(e) => setRange(e.target.value)}
            placeholder="e.g., A1:E100"
            style={{
              width: "100%",
              padding: "8px",
              backgroundColor: "#1e1e1e",
              border: "1px solid #444",
              borderRadius: "4px",
              color: "#ccc",
            }}
          />
        </div>

        <div style={{ display: "grid", gridTemplateColumns: "1fr 2fr", gap: "16px" }}>
          {/* Available Fields */}
          <div>
            <h3 style={{ fontSize: "14px", marginBottom: "8px" }}>Available Fields</h3>
            <div
              style={{
                border: "1px solid #444",
                borderRadius: "4px",
                padding: "8px",
                minHeight: "200px",
                backgroundColor: "#1e1e1e",
              }}
            >
              {availableFields.map((field) => (
                <div
                  key={field}
                  draggable
                  style={{
                    padding: "6px 8px",
                    marginBottom: "4px",
                    backgroundColor: "#2a2a2a",
                    borderRadius: "4px",
                    cursor: "move",
                    fontSize: "13px",
                  }}
                  onDragStart={(e) => e.dataTransfer.setData("text/plain", field)}
                >
                  {field}
                </div>
              ))}
            </div>
          </div>

          {/* Drop Zones */}
          <div style={{ display: "flex", flexDirection: "column", gap: "12px" }}>
            {/* Filter Fields */}
            <div>
              <h4 style={{ fontSize: "13px", marginBottom: "4px" }}>Filter Fields</h4>
              <div
                style={{
                  border: "2px dashed #444",
                  borderRadius: "4px",
                  padding: "8px",
                  minHeight: "60px",
                  backgroundColor: "#1a1a1a",
                }}
                onDragOver={(e) => e.preventDefault()}
                onDrop={(e) => {
                  e.preventDefault();
                  const field = e.dataTransfer.getData("text/plain");
                  addToFilterFields(field);
                }}
              >
                {filterFields.map((field, idx) => (
                  <span
                    key={idx}
                    style={{
                      display: "inline-block",
                      padding: "4px 8px",
                      marginRight: "4px",
                      marginBottom: "4px",
                      backgroundColor: "#3a3a3a",
                      borderRadius: "4px",
                      fontSize: "12px",
                    }}
                  >
                    {field}
                    <button
                      onClick={() => setFilterFields(filterFields.filter((_, i) => i !== idx))}
                      style={{
                        marginLeft: "6px",
                        background: "none",
                        border: "none",
                        color: "#f48771",
                        cursor: "pointer",
                      }}
                    >
                      ×
                    </button>
                  </span>
                ))}
              </div>
            </div>

            {/* Row Fields */}
            <div>
              <h4 style={{ fontSize: "13px", marginBottom: "4px" }}>Row Fields</h4>
              <div
                style={{
                  border: "2px dashed #444",
                  borderRadius: "4px",
                  padding: "8px",
                  minHeight: "60px",
                  backgroundColor: "#1a1a1a",
                }}
                onDragOver={(e) => e.preventDefault()}
                onDrop={(e) => {
                  e.preventDefault();
                  const field = e.dataTransfer.getData("text/plain");
                  addToRowFields(field);
                }}
              >
                {rowFields.map((field, idx) => (
                  <span
                    key={idx}
                    style={{
                      display: "inline-block",
                      padding: "4px 8px",
                      marginRight: "4px",
                      marginBottom: "4px",
                      backgroundColor: "#3a3a3a",
                      borderRadius: "4px",
                      fontSize: "12px",
                    }}
                  >
                    {field}
                    <button
                      onClick={() => setRowFields(rowFields.filter((_, i) => i !== idx))}
                      style={{
                        marginLeft: "6px",
                        background: "none",
                        border: "none",
                        color: "#f48771",
                        cursor: "pointer",
                      }}
                    >
                      ×
                    </button>
                  </span>
                ))}
              </div>
            </div>

            {/* Column Fields */}
            <div>
              <h4 style={{ fontSize: "13px", marginBottom: "4px" }}>Column Fields</h4>
              <div
                style={{
                  border: "2px dashed #444",
                  borderRadius: "4px",
                  padding: "8px",
                  minHeight: "60px",
                  backgroundColor: "#1a1a1a",
                }}
                onDragOver={(e) => e.preventDefault()}
                onDrop={(e) => {
                  e.preventDefault();
                  const field = e.dataTransfer.getData("text/plain");
                  addToColumnFields(field);
                }}
              >
                {columnFields.map((field, idx) => (
                  <span
                    key={idx}
                    style={{
                      display: "inline-block",
                      padding: "4px 8px",
                      marginRight: "4px",
                      marginBottom: "4px",
                      backgroundColor: "#3a3a3a",
                      borderRadius: "4px",
                      fontSize: "12px",
                    }}
                  >
                    {field}
                    <button
                      onClick={() => setColumnFields(columnFields.filter((_, i) => i !== idx))}
                      style={{
                        marginLeft: "6px",
                        background: "none",
                        border: "none",
                        color: "#f48771",
                        cursor: "pointer",
                      }}
                    >
                      ×
                    </button>
                  </span>
                ))}
              </div>
            </div>

            {/* Value Fields */}
            <div>
              <h4 style={{ fontSize: "13px", marginBottom: "4px" }}>Value Fields</h4>
              <div
                style={{
                  border: "2px dashed #444",
                  borderRadius: "4px",
                  padding: "8px",
                  minHeight: "60px",
                  backgroundColor: "#1a1a1a",
                }}
                onDragOver={(e) => e.preventDefault()}
                onDrop={(e) => {
                  e.preventDefault();
                  const field = e.dataTransfer.getData("text/plain");
                  addToValueFields(field);
                }}
              >
                {valueFields.map((vf, idx) => (
                  <div
                    key={idx}
                    style={{
                      display: "flex",
                      alignItems: "center",
                      marginBottom: "4px",
                      padding: "4px 8px",
                      backgroundColor: "#3a3a3a",
                      borderRadius: "4px",
                      fontSize: "12px",
                    }}
                  >
                    <span style={{ flex: 1 }}>{vf.field}</span>
                    <select
                      value={vf.aggregation}
                      onChange={(e) => {
                        const newValueFields = [...valueFields];
                        newValueFields[idx].aggregation = e.target.value;
                        setValueFields(newValueFields);
                      }}
                      style={{
                        marginLeft: "8px",
                        padding: "2px 4px",
                        backgroundColor: "#2a2a2a",
                        border: "1px solid #444",
                        borderRadius: "4px",
                        color: "#ccc",
                        fontSize: "11px",
                      }}
                    >
                      <option value="sum">Sum</option>
                      <option value="count">Count</option>
                      <option value="average">Average</option>
                      <option value="min">Min</option>
                      <option value="max">Max</option>
                      <option value="stddev">StdDev</option>
                      <option value="var">Variance</option>
                    </select>
                    <button
                      onClick={() => setValueFields(valueFields.filter((_, i) => i !== idx))}
                      style={{
                        marginLeft: "6px",
                        background: "none",
                        border: "none",
                        color: "#f48771",
                        cursor: "pointer",
                      }}
                    >
                      ×
                    </button>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </div>

        <div style={{ marginTop: "24px", display: "flex", justifyContent: "flex-end", gap: "12px" }}>
          <button
            onClick={onClose}
            style={{
              padding: "8px 16px",
              backgroundColor: "#3a3a3a",
              border: "1px solid #444",
              borderRadius: "4px",
              color: "#ccc",
              cursor: "pointer",
            }}
          >
            Cancel
          </button>
          <button
            onClick={handleCreate}
            disabled={!range || valueFields.length === 0}
            style={{
              padding: "8px 16px",
              backgroundColor: valueFields.length > 0 ? "#0078d4" : "#444",
              border: "none",
              borderRadius: "4px",
              color: "#fff",
              cursor: valueFields.length > 0 ? "pointer" : "not-allowed",
            }}
          >
            Create Pivot Table
          </button>
        </div>
      </div>
    </div>
  );
}
