import { useState } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import { DescriptiveStatistics, CorrelationResult, RegressionResult } from "../types";

interface StatisticalAnalysisDialogProps {
  sheetId: string;
  isOpen: boolean;
  onClose: () => void;
}

const StatisticalAnalysisDialog = ({ sheetId, isOpen, onClose }: StatisticalAnalysisDialogProps) => {
  const [analysisType, setAnalysisType] = useState<"descriptive" | "correlation" | "regression">("descriptive");
  const [range, setRange] = useState<string>("A1:B10");
  const [xRange, setXRange] = useState<string>("A1:A10");
  const [yRange, setYRange] = useState<string>("B1:B10");
  const [results, setResults] = useState<any>(null);
  const [isLoading, setIsLoading] = useState(false);

  if (!isOpen) {
    return null;
  }

  const handleRunAnalysis = async () => {
    try {
      setIsLoading(true);
      setResults(null);

      switch (analysisType) {
        case "descriptive":
          {
            const stats = await invoke<DescriptiveStatistics>("descriptive_statistics", {
              sheetId,
              range,
            });
            setResults(stats);
          }
          break;
        case "correlation":
          {
            const result = await invoke<CorrelationResult>("correlation_analysis", {
              sheetId,
              range,
            });
            setResults(result);
          }
          break;
        case "regression":
          {
            const result = await invoke<RegressionResult>("regression_analysis", {
              sheetId,
              xRange,
              yRange,
            });
            setResults(result);
          }
          break;
        default:
          alert("Invalid analysis type selected");
          return;
      }
    } catch (error) {
      console.error("Statistical analysis failed:", error);
      alert(`Statistical analysis failed: ${error}`);
    } finally {
      setIsLoading(false);
    }
  };

  const resetForm = () => {
    setRange("A1:B10");
    setXRange("A1:A10");
    setYRange("B1:B10");
    setResults(null);
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()} style={{ width: '70%', maxWidth: '800px' }}>
        <div className="modal-header">
          <h2>Statistical Analysis</h2>
          <button className="close-button" onClick={() => { onClose(); resetForm(); }}>×</button>
        </div>
        <div className="modal-body" style={{ overflow: 'auto' }}>
          <div style={{ marginBottom: '15px' }}>
            <label style={{ display: 'block', marginBottom: '5px' }}>
              Analysis Type:
            </label>
            <select
              value={analysisType}
              onChange={(e) => setAnalysisType(e.target.value as any)}
              style={{ padding: '5px', width: '200px' }}
              disabled={isLoading}
            >
              <option value="descriptive">Descriptive Statistics</option>
              <option value="correlation">Correlation Analysis</option>
              <option value="regression">Regression Analysis</option>
            </select>
          </div>

          {analysisType === "descriptive" || analysisType === "correlation" ? (
            <div style={{ marginBottom: '15px' }}>
              <label style={{ display: 'block', marginBottom: '5px' }}>
                Data Range (e.g., A1:B10):
              </label>
              <input
                type="text"
                value={range}
                onChange={(e) => setRange(e.target.value.toUpperCase())}
                placeholder="A1:B10"
                style={{ width: '200px', padding: '5px' }}
                disabled={isLoading}
              />
            </div>
          ) : null}

          {analysisType === "regression" ? (
            <>
              <div style={{ marginBottom: '15px' }}>
                <label style={{ display: 'block', marginBottom: '5px' }}>
                  X Variable Range (Independent):
                </label>
                <input
                  type="text"
                  value={xRange}
                  onChange={(e) => setXRange(e.target.value.toUpperCase())}
                  placeholder="A1:A10"
                  style={{ width: '200px', padding: '5px' }}
                  disabled={isLoading}
                />
              </div>
              <div style={{ marginBottom: '15px' }}>
                <label style={{ display: 'block', marginBottom: '5px' }}>
                  Y Variable Range (Dependent):
                </label>
                <input
                  type="text"
                  value={yRange}
                  onChange={(e) => setYRange(e.target.value.toUpperCase())}
                  placeholder="B1:B10"
                  style={{ width: '200px', padding: '5px' }}
                  disabled={isLoading}
                />
              </div>
            </>
          ) : null}

          {results && (
            <div style={{ marginTop: '15px', padding: '10px', backgroundColor: '#f0f0f0', borderRadius: '4px' }}>
              <h3>Results:</h3>
              
              {analysisType === "descriptive" && (
                <div>
                  {results.success !== undefined && results.success === false ? (
                    <p style={{ color: 'red' }}>Error: {results.error}</p>
                  ) : (
                    <table style={{ borderCollapse: 'collapse', width: '100%' }}>
                      <tbody>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Count</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.count}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Sum</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.sum?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Mean</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.mean?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Median</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.median?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Mode</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.mode?.toFixed(4) || 'N/A'}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Min</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.min?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Max</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.max?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Range</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.range?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Variance</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.variance?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Std Dev</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.std_dev?.toFixed(4)}</td>
                        </tr>
                      </tbody>
                    </table>
                  )}
                </div>
              )}

              {analysisType === "correlation" && (
                <div>
                  {results.success !== undefined && results.success === false ? (
                    <p style={{ color: 'red' }}>Error: {results.error}</p>
                  ) : (
                    <div>
                      <p>Correlation Matrix:</p>
                      <table style={{ borderCollapse: 'collapse', width: '100%' }}>
                        <tbody>
                          {results.correlation_matrix?.map((row: number[], rowIndex: number) => (
                            <tr key={rowIndex}>
                              {row.map((value: number, colIndex: number) => (
                                <td 
                                  key={colIndex} 
                                  style={{ 
                                    border: '1px solid #ccc', 
                                    padding: '4px', 
                                    textAlign: 'center',
                                    backgroundColor: rowIndex === colIndex ? '#e0e0e0' : '#fff'
                                  }}
                                >
                                  {value?.toFixed(4)}
                                </td>
                              ))}
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  )}
                </div>
              )}

              {analysisType === "regression" && (
                <div>
                  {results.success !== undefined && results.success === false ? (
                    <p style={{ color: 'red' }}>Error: {results.error}</p>
                  ) : (
                    <table style={{ borderCollapse: 'collapse', width: '100%' }}>
                      <tbody>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Slope</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.slope?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Intercept</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.intercept?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>R-squared</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.r_squared?.toFixed(4)}</td>
                        </tr>
                        <tr>
                          <td style={{ border: '1px solid #ccc', padding: '5px', fontWeight: 'bold' }}>Standard Error</td>
                          <td style={{ border: '1px solid #ccc', padding: '5px' }}>{results.standard_error?.toFixed(4)}</td>
                        </tr>
                      </tbody>
                    </table>
                  )}
                </div>
              )}
            </div>
          )}
        </div>
        <div className="modal-footer" style={{ display: 'flex', gap: '10px', justifyContent: 'flex-end' }}>
          <button onClick={() => { onClose(); resetForm(); }} disabled={isLoading}>
            Close
          </button>
          <button onClick={handleRunAnalysis} disabled={isLoading}>
            {isLoading ? 'Running...' : 'Run Analysis'}
          </button>
        </div>
      </div>
    </div>
  );
};

export default StatisticalAnalysisDialog;