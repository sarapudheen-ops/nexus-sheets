import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import {
  Chart as ChartType,
  ChartType as ChartTypeEnum,
  ChartOptions,
  LegendPosition,
} from '../types';

interface ChartDialogProps {
  isOpen: boolean;
  onClose: () => void;
  sheetId: string;
  existingChart?: ChartType | null;
  onChartCreated?: () => void;
}

const ChartDialog: React.FC<ChartDialogProps> = ({
  isOpen,
  onClose,
  sheetId,
  existingChart,
  onChartCreated,
}) => {
  const [chartType, setChartType] = useState<ChartTypeEnum>('Column');
  const [dataRange, setDataRange] = useState('');
  const [title, setTitle] = useState('');
  const [xAxisLabel, setXAxisLabel] = useState('');
  const [yAxisLabel, setYAxisLabel] = useState('');
  const [showLegend, setShowLegend] = useState(true);
  const [legendPosition, setLegendPosition] = useState<LegendPosition>('Right');
  const [stacked, setStacked] = useState(false);
  const [colors, setColors] = useState<string[]>([]);
  const [colorInput, setColorInput] = useState('#4a9eff');
  const [isSubmitting, setIsSubmitting] = useState(false);

  // Load existing chart data if editing
  useEffect(() => {
    if (existingChart) {
      setChartType(existingChart.chart_type);
      setDataRange(existingChart.data_range);
      setTitle(existingChart.options.title || '');
      setXAxisLabel(existingChart.options.x_axis_label || '');
      setYAxisLabel(existingChart.options.y_axis_label || '');
      setShowLegend(existingChart.options.legend?.show ?? true);
      setLegendPosition(existingChart.options.legend?.position || 'Right');
      setStacked(existingChart.options.stacked);
      setColors(existingChart.options.colors || []);
    } else {
      // Reset to defaults for new chart
      setChartType('Column');
      setDataRange('');
      setTitle('');
      setXAxisLabel('');
      setYAxisLabel('');
      setShowLegend(true);
      setLegendPosition('Right');
      setStacked(false);
      setColors([]);
    }
  }, [existingChart, isOpen]);

  const handleAddColor = () => {
    if (colorInput && !colors.includes(colorInput)) {
      setColors([...colors, colorInput]);
    }
  };

  const handleRemoveColor = (index: number) => {
    setColors(colors.filter((_, i) => i !== index));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setIsSubmitting(true);

    try {
      const options: ChartOptions = {
        title: title || undefined,
        x_axis_label: xAxisLabel || undefined,
        y_axis_label: yAxisLabel || undefined,
        legend: {
          show: showLegend,
          position: legendPosition,
        },
        colors: colors.length > 0 ? colors : undefined,
        stacked,
      };

      if (existingChart) {
        // Update existing chart
        const updatedChart: ChartType = {
          ...existingChart,
          chart_type: chartType,
          data_range: dataRange,
          options,
        };

        await invoke('update_chart', {
          sheetId,
          chartId: existingChart.id,
          chart: updatedChart,
        });
      } else {
        // Create new chart
        const newChart: ChartType = {
          id: `chart_${Date.now()}`,
          chart_type: chartType,
          data_range: dataRange,
          options,
          position: { x: 100, y: 100 },
          size: { width: 500, height: 350 },
        };

        await invoke('create_chart', {
          sheetId,
          chart: newChart,
        });
      }

      if (onChartCreated) {
        onChartCreated();
      }
      onClose();
    } catch (error) {
      console.error('Failed to save chart:', error);
      alert(`Error: ${error}`);
    } finally {
      setIsSubmitting(false);
    }
  };

  if (!isOpen) return null;

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h2>{existingChart ? 'Edit Chart' : 'Create Chart'}</h2>
          <button className="close-button" onClick={onClose}>
            ×
          </button>
        </div>

        <form onSubmit={handleSubmit} className="chart-dialog-form">
          <div className="form-section">
            <h3>Chart Type</h3>
            <div className="chart-type-grid">
              {(['Column', 'Bar', 'Line', 'Pie', 'Scatter', 'Area', 'Donut'] as ChartTypeEnum[]).map(
                (type) => (
                  <button
                    key={type}
                    type="button"
                    className={`chart-type-button ${chartType === type ? 'active' : ''}`}
                    onClick={() => setChartType(type)}
                  >
                    {type}
                  </button>
                )
              )}
            </div>
          </div>

          <div className="form-section">
            <h3>Data Range</h3>
            <input
              type="text"
              value={dataRange}
              onChange={(e) => setDataRange(e.target.value)}
              placeholder="e.g., A1:B10"
              required
              className="form-input"
            />
            <p className="form-hint">
              Specify the cell range containing your data (e.g., A1:B10)
            </p>
          </div>

          <div className="form-section">
            <h3>Chart Titles and Labels</h3>
            <div className="form-group">
              <label>Chart Title</label>
              <input
                type="text"
                value={title}
                onChange={(e) => setTitle(e.target.value)}
                placeholder="Enter chart title"
                className="form-input"
              />
            </div>

            {chartType !== 'Pie' && chartType !== 'Donut' && (
              <>
                <div className="form-group">
                  <label>X-Axis Label</label>
                  <input
                    type="text"
                    value={xAxisLabel}
                    onChange={(e) => setXAxisLabel(e.target.value)}
                    placeholder="Enter X-axis label"
                    className="form-input"
                  />
                </div>

                <div className="form-group">
                  <label>Y-Axis Label</label>
                  <input
                    type="text"
                    value={yAxisLabel}
                    onChange={(e) => setYAxisLabel(e.target.value)}
                    placeholder="Enter Y-axis label"
                    className="form-input"
                  />
                </div>
              </>
            )}
          </div>

          <div className="form-section">
            <h3>Legend</h3>
            <div className="form-group">
              <label className="checkbox-label">
                <input
                  type="checkbox"
                  checked={showLegend}
                  onChange={(e) => setShowLegend(e.target.checked)}
                />
                Show Legend
              </label>
            </div>

            {showLegend && (
              <div className="form-group">
                <label>Legend Position</label>
                <select
                  value={legendPosition}
                  onChange={(e) => setLegendPosition(e.target.value as LegendPosition)}
                  className="form-select"
                >
                  <option value="Top">Top</option>
                  <option value="Bottom">Bottom</option>
                  <option value="Left">Left</option>
                  <option value="Right">Right</option>
                </select>
              </div>
            )}
          </div>

          {(chartType === 'Column' || chartType === 'Bar' || chartType === 'Area') && (
            <div className="form-section">
              <h3>Chart Options</h3>
              <div className="form-group">
                <label className="checkbox-label">
                  <input
                    type="checkbox"
                    checked={stacked}
                    onChange={(e) => setStacked(e.target.checked)}
                  />
                  Stacked Chart
                </label>
              </div>
            </div>
          )}

          <div className="form-section">
            <h3>Colors</h3>
            <div className="color-picker-group">
              <input
                type="color"
                value={colorInput}
                onChange={(e) => setColorInput(e.target.value)}
                className="color-input"
              />
              <button
                type="button"
                onClick={handleAddColor}
                className="btn-secondary"
              >
                Add Color
              </button>
            </div>

            {colors.length > 0 && (
              <div className="color-list">
                {colors.map((color, index) => (
                  <div key={index} className="color-item">
                    <div
                      className="color-swatch"
                      style={{ backgroundColor: color }}
                    />
                    <span>{color}</span>
                    <button
                      type="button"
                      onClick={() => handleRemoveColor(index)}
                      className="remove-color-button"
                    >
                      ×
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>

          <div className="modal-footer">
            <button
              type="button"
              onClick={onClose}
              className="btn-secondary"
              disabled={isSubmitting}
            >
              Cancel
            </button>
            <button
              type="submit"
              className="btn-primary"
              disabled={isSubmitting || !dataRange}
            >
              {isSubmitting ? 'Saving...' : existingChart ? 'Update Chart' : 'Create Chart'}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
};

export default ChartDialog;
