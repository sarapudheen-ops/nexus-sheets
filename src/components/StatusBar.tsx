import { useState } from "react";

interface StatusBarProps {
  calculationStatus: "ready" | "calculating" | "error";
  selectedCellCount: number;
  selectedCellsSum?: number;
  selectedCellsAverage?: number;
  selectedCellsCount?: number;
  currentCellPosition?: { row: number; col: number };
  saveStatus: "saved" | "unsaved" | "saving";
  zoomLevel: number;
  onZoomChange: (zoom: number) => void;
}

export default function StatusBar({
  calculationStatus,
  selectedCellCount,
  selectedCellsSum,
  selectedCellsAverage,
  selectedCellsCount,
  currentCellPosition,
  saveStatus,
  zoomLevel,
  onZoomChange,
}: StatusBarProps) {
  const [showZoomMenu, setShowZoomMenu] = useState(false);

  const zoomLevels = [50, 75, 100, 125, 150, 200];

  const getCalculationStatusText = () => {
    switch (calculationStatus) {
      case "calculating":
        return "Calculating...";
      case "error":
        return "Error";
      case "ready":
      default:
        return "Ready";
    }
  };

  const getSaveStatusText = () => {
    switch (saveStatus) {
      case "saving":
        return "Saving...";
      case "unsaved":
        return "Unsaved changes";
      case "saved":
      default:
        return "Saved";
    }
  };

  const formatCellPosition = () => {
    if (!currentCellPosition) return "";
    const col = String.fromCharCode(65 + currentCellPosition.col);
    return `${col}${currentCellPosition.row + 1}`;
  };

  return (
    <div
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        padding: "4px 12px",
        backgroundColor: "#1e1e1e",
        borderTop: "1px solid #333",
        fontSize: "12px",
        color: "#ccc",
        height: "24px",
      }}
    >
      {/* Left section - Calculation status */}
      <div style={{ display: "flex", gap: "16px", alignItems: "center" }}>
        <span
          style={{
            color:
              calculationStatus === "error"
                ? "#f48771"
                : calculationStatus === "calculating"
                ? "#4ec9b0"
                : "#ccc",
          }}
        >
          {getCalculationStatusText()}
        </span>

        {/* Cell position */}
        {currentCellPosition && (
          <span style={{ color: "#888" }}>
            Cell: {formatCellPosition()}
          </span>
        )}

        {/* Selected cell count */}
        {selectedCellCount > 1 && (
          <span style={{ color: "#888" }}>
            {selectedCellCount} cells selected
          </span>
        )}
      </div>

      {/* Center section - Aggregate functions */}
      <div style={{ display: "flex", gap: "16px", alignItems: "center" }}>
        {selectedCellsSum !== undefined && (
          <span>
            Sum: <strong>{selectedCellsSum.toFixed(2)}</strong>
          </span>
        )}
        {selectedCellsAverage !== undefined && (
          <span>
            Average: <strong>{selectedCellsAverage.toFixed(2)}</strong>
          </span>
        )}
        {selectedCellsCount !== undefined && (
          <span>
            Count: <strong>{selectedCellsCount}</strong>
          </span>
        )}
      </div>

      {/* Right section - Save status and zoom */}
      <div style={{ display: "flex", gap: "16px", alignItems: "center" }}>
        <span
          style={{
            color: saveStatus === "unsaved" ? "#f48771" : "#888",
          }}
        >
          {getSaveStatusText()}
        </span>

        {/* Zoom control */}
        <div style={{ position: "relative" }}>
          <button
            onClick={() => setShowZoomMenu(!showZoomMenu)}
            style={{
              background: "transparent",
              border: "1px solid #444",
              borderRadius: "4px",
              color: "#ccc",
              padding: "2px 8px",
              cursor: "pointer",
              fontSize: "12px",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = "#2a2a2a";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
            }}
          >
            {zoomLevel}%
          </button>

          {showZoomMenu && (
            <div
              style={{
                position: "absolute",
                bottom: "100%",
                right: 0,
                backgroundColor: "#2a2a2a",
                border: "1px solid #444",
                borderRadius: "4px",
                marginBottom: "4px",
                boxShadow: "0 2px 8px rgba(0,0,0,0.3)",
              }}
            >
              {zoomLevels.map((zoom) => (
                <div
                  key={zoom}
                  onClick={() => {
                    onZoomChange(zoom);
                    setShowZoomMenu(false);
                  }}
                  style={{
                    padding: "6px 16px",
                    cursor: "pointer",
                    backgroundColor:
                      zoom === zoomLevel ? "#3a3a3a" : "transparent",
                    borderBottom:
                      zoom !== zoomLevels[zoomLevels.length - 1]
                        ? "1px solid #333"
                        : "none",
                  }}
                  onMouseEnter={(e) => {
                    e.currentTarget.style.backgroundColor = "#3a3a3a";
                  }}
                  onMouseLeave={(e) => {
                    if (zoom !== zoomLevel) {
                      e.currentTarget.style.backgroundColor = "transparent";
                    }
                  }}
                >
                  {zoom}%
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
