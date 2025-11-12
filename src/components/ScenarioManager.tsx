import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import { Scenario, ScenarioCell, ScenarioResult, ScenarioSummary } from "../types";

interface ScenarioManagerProps {
  sheetId: string;
  isOpen: boolean;
  onClose: () => void;
}

const ScenarioManager = ({ sheetId, isOpen, onClose }: ScenarioManagerProps) => {
  const [scenarios, setScenarios] = useState<Scenario[]>([]);
  const [currentScenario, setCurrentScenario] = useState<Scenario | null>(null);
  const [name, setName] = useState("");
  const [comment, setComment] = useState("");
  const [changingCells, setChangingCells] = useState<ScenarioCell[]>([{ row: 0, col: 0, value: "" }]);
  const [scenarioSummaries, setScenarioSummaries] = useState<ScenarioSummary[]>([]);
  const [mode, setMode] = useState<"view" | "add" | "edit">("view");
  const [isLoading, setIsLoading] = useState(false);

  // Load scenarios when dialog opens
  useEffect(() => {
    if (isOpen) {
      loadScenarios();
    }
  }, [isOpen, sheetId]);

  const loadScenarios = async () => {
    // In a real implementation, we'd have a command to list all scenarios
    // For demo purposes, we'll create a few sample scenarios
    const sampleScenarios: Scenario[] = [
      {
        name: "Best Case",
        changing_cells: [
          { row: 1, col: 1, value: "1000" },
          { row: 2, col: 1, value: "0.15" }
        ],
        comment: "Optimistic projections",
        hidden: false
      },
      {
        name: "Worst Case",
        changing_cells: [
          { row: 1, col: 1, value: "200" },
          { row: 2, col: 1, value: "0.02" }
        ],
        comment: "Conservative estimates",
        hidden: false
      },
      {
        name: "Most Likely",
        changing_cells: [
          { row: 1, col: 1, value: "600" },
          { row: 2, col: 1, value: "0.08" }
        ],
        comment: "Realistic projections",
        hidden: false
      }
    ];
    setScenarios(sampleScenarios);
  };

  const handleAddScenario = async () => {
    if (!name.trim()) {
      alert("Please enter a scenario name");
      return;
    }

    try {
      setIsLoading(true);

      const result = await invoke<ScenarioResult>("add_scenario", {
        sheetId,
        name,
        changingCells,
        comment: comment || undefined
      });

      if (result.success) {
        alert(result.message || "Scenario added successfully");
        resetForm();
        setMode("view");
        await loadScenarios(); // Refresh the list
      } else {
        alert(`Error: ${result.error}`);
      }
    } catch (error) {
      console.error("Failed to add scenario:", error);
      alert(`Error adding scenario: ${error}`);
    } finally {
      setIsLoading(false);
    }
  };

  const handleEditScenario = async () => {
    if (!currentScenario || !currentScenario.name) {
      alert("No scenario selected for editing");
      return;
    }

    try {
      setIsLoading(true);

      const result = await invoke<ScenarioResult>("edit_scenario", {
        sheetId,
        name: currentScenario.name,
        changingCells: changingCells,
        comment: comment || undefined
      });

      if (result.success) {
        alert(result.message || "Scenario updated successfully");
        resetForm();
        setMode("view");
        await loadScenarios(); // Refresh the list
      } else {
        alert(`Error: ${result.error}`);
      }
    } catch (error) {
      console.error("Failed to edit scenario:", error);
      alert(`Error editing scenario: ${error}`);
    } finally {
      setIsLoading(false);
    }
  };

  const handleDeleteScenario = async (name: string) => {
    if (!confirm(`Are you sure you want to delete the scenario "${name}"?`)) {
      return;
    }

    try {
      setIsLoading(true);

      const result = await invoke<ScenarioResult>("delete_scenario", {
        sheetId,
        name
      });

      if (result.success) {
        alert(result.message || "Scenario deleted successfully");
        await loadScenarios(); // Refresh the list
      } else {
        alert(`Error: ${result.error}`);
      }
    } catch (error) {
      console.error("Failed to delete scenario:", error);
      alert(`Error deleting scenario: ${error}`);
    } finally {
      setIsLoading(false);
    }
  };

  const handleShowScenario = async (name: string) => {
    try {
      setIsLoading(true);

      const result = await invoke<ScenarioResult>("show_scenario", {
        sheetId,
        name
      });

      if (result.success) {
        alert(result.message || `Scenario "${name}" applied successfully`);
      } else {
        alert(`Error: ${result.error}`);
      }
    } catch (error) {
      console.error("Failed to show scenario:", error);
      alert(`Error applying scenario: ${error}`);
    } finally {
      setIsLoading(false);
    }
  };

  const handleGenerateSummary = async () => {
    try {
      setIsLoading(true);

      // Get names of all scenarios
      const scenarioNames = scenarios.map(scenario => scenario.name);
      
      const summaries = await invoke<ScenarioSummary[]>("scenario_summary", {
        sheetId,
        scenarioNames
      });

      setScenarioSummaries(summaries);
    } catch (error) {
      console.error("Failed to generate scenario summary:", error);
      alert(`Error generating summary: ${error}`);
    } finally {
      setIsLoading(false);
    }
  };

  const resetForm = () => {
    setName("");
    setComment("");
    setChangingCells([{ row: 0, col: 0, value: "" }]);
    setCurrentScenario(null);
  };

  const addChangingCell = () => {
    setChangingCells([...changingCells, { row: 0, col: 0, value: "" }]);
  };

  const updateChangingCell = (index: number, field: keyof ScenarioCell, value: any) => {
    const updated = [...changingCells];
    updated[index] = { ...updated[index], [field]: value };
    setChangingCells(updated);
  };

  const removeChangingCell = (index: number) => {
    if (changingCells.length > 1) {
      setChangingCells(changingCells.filter((_, i) => i !== index));
    }
  };

  const startAddScenario = () => {
    resetForm();
    setMode("add");
  };

  const startEditScenario = (scenario: Scenario) => {
    setCurrentScenario(scenario);
    setName(scenario.name);
    setComment(scenario.comment || "");
    setChangingCells([...scenario.changing_cells]);
    setMode("edit");
  };

  if (!isOpen) {
    return null;
  }

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()} style={{ width: '80%', maxWidth: '800px', height: '80%' }}>
        <div className="modal-header">
          <h2>Scenario Manager</h2>
          <button className="close-button" onClick={() => { onClose(); resetForm(); }}>×</button>
        </div>
        <div className="modal-body" style={{ display: 'flex', flexDirection: 'column', overflow: 'hidden' }}>
          {mode !== "view" ? (
            // Form View
            <div style={{ display: 'flex', flexDirection: 'column', gap: '15px', overflow: 'auto' }}>
              <div style={{ display: 'flex', gap: '15px' }}>
                <div style={{ flex: 1 }}>
                  <label>Scenario Name:</label>
                  <input
                    type="text"
                    value={name}
                    onChange={(e) => setName(e.target.value)}
                    placeholder="Enter scenario name"
                    style={{ width: '100%', padding: '5px' }}
                    disabled={isLoading}
                  />
                </div>
                <div style={{ flex: 1 }}>
                  <label>Comment:</label>
                  <input
                    type="text"
                    value={comment}
                    onChange={(e) => setComment(e.target.value)}
                    placeholder="Enter comment (optional)"
                    style={{ width: '100%', padding: '5px' }}
                  />
                </div>
              </div>

              <div>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '10px' }}>
                  <h3>Changing Cells:</h3>
                  <button onClick={addChangingCell} style={{ padding: '3px 8px' }}>+ Add Cell</button>
                </div>
                
                <div style={{ maxHeight: '200px', overflow: 'auto' }}>
                  {changingCells.map((cell, index) => (
                    <div key={index} style={{ display: 'flex', gap: '5px', marginBottom: '5px', alignItems: 'center' }}>
                      <span style={{ width: '20px' }}>{index + 1}.</span>
                      
                      <div style={{ display: 'flex', gap: '5px', alignItems: 'center', flex: 1 }}>
                        <input
                          type="text"
                          value={String.fromCharCode(65 + cell.col) + (cell.row + 1)}
                          onChange={(e) => {
                            // Parse cell reference (e.g., A1) and update row/col
                            const match = e.target.value.match(/^([A-Z]+)(\d+)$/i);
                            if (match) {
                              const col = match[1].toUpperCase().split('').reduce((acc, char) => acc * 26 + (char.charCodeAt(0) - 'A'.charCodeAt(0) + 1), 0) - 1;
                              const row = parseInt(match[2], 10) - 1;
                              if (!isNaN(row) && col >= 0) {
                                updateChangingCell(index, 'row', row);
                                updateChangingCell(index, 'col', col);
                              }
                            }
                          }}
                          placeholder="A1"
                          style={{ width: '60px', padding: '3px' }}
                          title="Enter cell reference (e.g., A1)"
                        />
                        
                        <span>=</span>
                        
                        <input
                          type="text"
                          value={cell.value}
                          onChange={(e) => updateChangingCell(index, 'value', e.target.value)}
                          placeholder="Value"
                          style={{ flex: 1, padding: '3px' }}
                        />
                      </div>
                      
                      {changingCells.length > 1 && (
                        <button 
                          onClick={() => removeChangingCell(index)} 
                          style={{ padding: '3px 8px', background: '#f44336', color: 'white' }}
                        >
                          ×
                        </button>
                      )}
                    </div>
                  ))}
                </div>
              </div>

              <div style={{ display: 'flex', gap: '10px', justifyContent: 'flex-end', marginTop: '15px' }}>
                <button 
                  onClick={() => { setMode("view"); resetForm(); }} 
                  disabled={isLoading}
                >
                  Cancel
                </button>
                <button 
                  onClick={mode === "add" ? handleAddScenario : handleEditScenario} 
                  disabled={isLoading}
                >
                  {isLoading ? (mode === "add" ? 'Adding...' : 'Updating...') : (mode === "add" ? 'Add Scenario' : 'Update Scenario')}
                </button>
              </div>
            </div>
          ) : (
            // List View
            <div style={{ display: 'flex', flexDirection: 'column', overflow: 'hidden' }}>
              <div style={{ display: 'flex', gap: '10px', marginBottom: '15px' }}>
                <button onClick={startAddScenario} disabled={isLoading}>
                  + Add New Scenario
                </button>
                <button onClick={handleGenerateSummary} disabled={isLoading}>
                  Generate Summary
                </button>
              </div>

              {scenarioSummaries.length > 0 && (
                <div style={{ marginBottom: '15px', padding: '10px', backgroundColor: '#f0f0f0', borderRadius: '4px', maxHeight: '150px', overflow: 'auto' }}>
                  <h3>Scenario Summary:</h3>
                  <table style={{ borderCollapse: 'collapse', width: '100%' }}>
                    <thead>
                      <tr>
                        <th style={{ border: '1px solid #ccc', padding: '5px' }}>Name</th>
                        <th style={{ border: '1px solid #ccc', padding: '5px' }}>Changing Cells</th>
                      </tr>
                    </thead>
                    <tbody>
                      {scenarioSummaries.map((summary, idx) => (
                        <tr key={idx}>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{summary.name}</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>
                            {summary.changing_cells.length} cells
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}

              <div style={{ flex: 1, overflow: 'auto' }}>
                <h3>Saved Scenarios:</h3>
                {scenarios.length === 0 ? (
                  <p>No scenarios saved yet.</p>
                ) : (
                  <table style={{ borderCollapse: 'collapse', width: '100%' }}>
                    <thead>
                      <tr>
                        <th style={{ border: '1px solid #ccc', padding: '5px' }}>Name</th>
                        <th style={{ border: '1px solid #ccc', padding: '5px' }}>Comment</th>
                        <th style={{ border: '1px solid #ccc', padding: '5px' }}>Changing Cells</th>
                        <th style={{ border: '1px solid #ccc', padding: '5px', width: '150px' }}>Actions</th>
                      </tr>
                    </thead>
                    <tbody>
                      {scenarios.map((scenario, index) => (
                        <tr key={index}>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{scenario.name}</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>
                            {scenario.comment || '-'}
                          </td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>
                            {scenario.changing_cells.map((cell, cellIdx) => (
                              <div key={cellIdx}>
                                {String.fromCharCode(65 + cell.col) + (cell.row + 1)} = {cell.value}
                              </div>
                            ))}
                          </td>
                          <td style={{ border: '1px solid #ccc', padding: '5px', textAlign: 'center' }}>
                            <button 
                              onClick={() => handleShowScenario(scenario.name)} 
                              style={{ marginRight: '5px' }}
                              title="Apply this scenario"
                            >
                              Apply
                            </button>
                            <button 
                              onClick={() => startEditScenario(scenario)} 
                              style={{ marginRight: '5px' }}
                              title="Edit this scenario"
                            >
                              Edit
                            </button>
                            <button 
                              onClick={() => handleDeleteScenario(scenario.name)} 
                              title="Delete this scenario"
                              style={{ backgroundColor: '#f44336', color: 'white' }}
                            >
                              Del
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export default ScenarioManager;