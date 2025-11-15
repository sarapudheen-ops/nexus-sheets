import { useState } from "react";
import { theme } from '../theme';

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
        padding: `${theme.spacing[1]} ${theme.spacing[3]}`,
        backgroundColor: theme.colors.neutral[800],
        borderTop: `1px solid ${theme.colors.neutral[700]}`,
        fontSize: theme.typography.fontSize.xs,
        color: theme.colors.neutral[300],
        minHeight: "1.5rem",
        fontFamily: theme.typography.fontFamily.sans.join(', ')
      }}
    >
      {/* Left section - Calculation status */}
      <div style={{ display: "flex", gap: "16px", alignItems: "center" }}>
        <span
          style={{
            color:
              calculationStatus === "error"
                ? theme.colors.error.main
                : calculationStatus === "calculating"
                ? theme.colors.info.main
                : theme.colors.neutral[300],
            display: 'flex',
            alignItems: 'center',
            gap: theme.spacing[1]
          }}
        >
          {calculationStatus === 'calculating' && (
            <div
              style={{
                width: '0.75rem',
                height: '0.75rem',
                border: '1px solid transparent',
                borderTop: `1px solid ${theme.colors.info.main}`,
                borderRadius: '50%',
                animation: 'spin 1s linear infinite'
              }}
              aria-hidden="true"
            />
          )}
          {getCalculationStatusText()}
        </span>

        {/* Cell position */}
        {currentCellPosition && (
          <span style={{ color: theme.colors.neutral[400] }}>
            Cell: {formatCellPosition()}
          </span>
        )}

        {/* Selected cell count */}
        {selectedCellCount > 1 && (
          <span style={{ color: theme.colors.neutral[400] }}>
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
            color: saveStatus === "unsaved" ? theme.colors.warning.main : theme.colors.neutral[400],
            display: 'flex',
            alignItems: 'center',
            gap: theme.spacing[1]
          }}
        >
          {saveStatus === 'saving' && (
            <div
              style={{
                width: '0.75rem',
                height: '0.75rem',
                border: '1px solid transparent',
                borderTop: `1px solid ${theme.colors.primary[500]}`,
                borderRadius: '50%',
                animation: 'spin 1s linear infinite'
              }}
              aria-hidden="true"
            />
          )}
          {getSaveStatusText()}
        </span>

        {/* Zoom control */}
        <div style={{ position: "relative" }}>
          <button
            onClick={() => setShowZoomMenu(!showZoomMenu)}
            style={{
              background: "transparent",
              border: `1px solid ${theme.colors.neutral[600]}`,
              borderRadius: theme.borderRadius.base,
              color: theme.colors.neutral[300],
              padding: `${theme.spacing[1]} ${theme.spacing[2]}`,
              cursor: "pointer",
              fontSize: theme.typography.fontSize.xs,
              transition: 'all 0.2s ease-in-out',
              minWidth: '3rem',
              textAlign: 'center' as const
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.backgroundColor = theme.colors.neutral[700];
              e.currentTarget.style.borderColor = theme.colors.neutral[500];
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.backgroundColor = "transparent";
              e.currentTarget.style.borderColor = theme.colors.neutral[600];
            }}
            aria-label={`Zoom level ${zoomLevel}%`}
            aria-expanded={showZoomMenu}
            aria-haspopup="menu"
          >
            {zoomLevel}%
          </button>

          {showZoomMenu && (
            <div
              style={{
                position: "absolute",
                bottom: "100%",
                right: 0,
                backgroundColor: theme.colors.neutral[800],
                border: `1px solid ${theme.colors.neutral[600]}`,
                borderRadius: theme.borderRadius.md,
                marginBottom: theme.spacing[1],
                boxShadow: theme.shadows.lg,
                zIndex: theme.zIndex.dropdown,
                minWidth: '5rem'
              }}
              role="menu"
              aria-label="Zoom options"
            >
              {zoomLevels.map((zoom) => (
                <div
                  key={zoom}
                  onClick={() => {
                    onZoomChange(zoom);
                    setShowZoomMenu(false);
                  }}
                  style={{
                    padding: `${theme.spacing[2]} ${theme.spacing[4]}`,
                    cursor: "pointer",
                    backgroundColor:
                      zoom === zoomLevel ? theme.colors.neutral[700] : "transparent",
                    borderBottom:
                      zoom !== zoomLevels[zoomLevels.length - 1]
                        ? `1px solid ${theme.colors.neutral[700]}`
                        : "none",
                    color: theme.colors.neutral[200],
                    fontSize: theme.typography.fontSize.xs,
                    transition: 'background-color 0.15s ease-in-out'
                  }}
                  onMouseEnter={(e) => {
                    e.currentTarget.style.backgroundColor = theme.colors.neutral[700];
                  }}
                  onMouseLeave={(e) => {
                    if (zoom !== zoomLevel) {
                      e.currentTarget.style.backgroundColor = "transparent";
                    }
                  }}
                  role="menuitem"
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') {
                      e.preventDefault();
                      onZoomChange(zoom);
                      setShowZoomMenu(false);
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
