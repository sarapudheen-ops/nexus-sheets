import React, { useEffect, useState } from 'react';
import {
  Chart as ChartJS,
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  BarElement,
  ArcElement,
  Title,
  Tooltip,
  Legend,
  ChartOptions as ChartJSOptions,
} from 'chart.js';
import { Line, Bar, Pie, Doughnut, Scatter } from 'react-chartjs-2';
import { invoke } from '@tauri-apps/api/tauri';
import { Chart as ChartType, ChartData as ChartDataType } from '../types';

// Register Chart.js components
ChartJS.register(
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  BarElement,
  ArcElement,
  Title,
  Tooltip,
  Legend
);

interface ChartProps {
  chart: ChartType;
  sheetId: string;
  onUpdate?: (chart: ChartType) => void;
  onDelete?: (chartId: string) => void;
  onEdit?: (chart: ChartType) => void;
}

const Chart: React.FC<ChartProps> = ({ chart, sheetId, onUpdate, onDelete, onEdit }) => {
  const [chartData, setChartData] = useState<ChartDataType | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [dragOffset, setDragOffset] = useState({ x: 0, y: 0 });

  useEffect(() => {
    loadChartData();
  }, [chart.data_range, sheetId]);

  // Auto-update chart when data changes
  useEffect(() => {
    const interval = setInterval(() => {
      loadChartData();
    }, 2000); // Refresh every 2 seconds

    return () => clearInterval(interval);
  }, [chart.data_range, sheetId]);

  const loadChartData = async () => {
    try {
      const data = await invoke<ChartDataType>('get_chart_data', {
        sheetId,
        range: chart.data_range,
      });
      setChartData(data);
    } catch (error) {
      console.error('Failed to load chart data:', error);
    }
  };

  const handleMouseDown = (e: React.MouseEvent) => {
    if (e.target === e.currentTarget || (e.target as HTMLElement).classList.contains('chart-header')) {
      setIsDragging(true);
      setDragOffset({
        x: e.clientX - chart.position.x,
        y: e.clientY - chart.position.y,
      });
    }
  };

  const handleMouseMove = (e: MouseEvent) => {
    if (isDragging && onUpdate) {
      const newChart = {
        ...chart,
        position: {
          x: e.clientX - dragOffset.x,
          y: e.clientY - dragOffset.y,
        },
      };
      onUpdate(newChart);
    }
  };

  const handleMouseUp = () => {
    setIsDragging(false);
  };

  useEffect(() => {
    if (isDragging) {
      window.addEventListener('mousemove', handleMouseMove);
      window.addEventListener('mouseup', handleMouseUp);
      return () => {
        window.removeEventListener('mousemove', handleMouseMove);
        window.removeEventListener('mouseup', handleMouseUp);
      };
    }
  }, [isDragging, dragOffset]);

  if (!chartData) {
    return (
      <div
        style={{
          position: 'absolute',
          left: chart.position.x,
          top: chart.position.y,
          width: chart.size.width,
          height: chart.size.height,
          background: '#1e1e1e',
          border: '1px solid #444',
          borderRadius: '4px',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          color: '#888',
        }}
      >
        Loading chart...
      </div>
    );
  }

  // Prepare data for Chart.js
  const data = {
    labels: chartData.labels,
    datasets: chartData.datasets.map((dataset, index) => ({
      label: dataset.label,
      data: dataset.data,
      backgroundColor: chart.options.colors?.[index] || `hsl(${index * 60}, 70%, 50%)`,
      borderColor: chart.options.colors?.[index] || `hsl(${index * 60}, 70%, 60%)`,
      borderWidth: 2,
    })),
  };

  // Chart.js options
  const options: ChartJSOptions<any> = {
    responsive: true,
    maintainAspectRatio: false,
    plugins: {
      legend: {
        display: chart.options.legend?.show ?? true,
        position: chart.options.legend?.position.toLowerCase() as any || 'right',
        labels: {
          color: '#e0e0e0',
        },
      },
      title: {
        display: !!chart.options.title,
        text: chart.options.title || '',
        color: '#e0e0e0',
      },
    },
    scales:
      chart.chart_type !== 'Pie' && chart.chart_type !== 'Donut'
        ? {
            x: {
              title: {
                display: !!chart.options.x_axis_label,
                text: chart.options.x_axis_label || '',
                color: '#e0e0e0',
              },
              ticks: {
                color: '#e0e0e0',
              },
              grid: {
                color: '#333',
              },
            },
            y: {
              title: {
                display: !!chart.options.y_axis_label,
                text: chart.options.y_axis_label || '',
                color: '#e0e0e0',
              },
              ticks: {
                color: '#e0e0e0',
              },
              grid: {
                color: '#333',
              },
              stacked: chart.options.stacked,
            },
          }
        : undefined,
  };

  // Render appropriate chart type
  const renderChart = () => {
    switch (chart.chart_type) {
      case 'Line':
        return <Line data={data} options={options} />;
      case 'Bar':
      case 'Column':
        return <Bar data={data} options={options} />;
      case 'Pie':
        return <Pie data={data} options={options} />;
      case 'Donut':
        return <Doughnut data={data} options={options} />;
      case 'Scatter':
        return <Scatter data={data} options={options} />;
      case 'Area':
        // Area chart is a line chart with fill
        const areaData = {
          ...data,
          datasets: data.datasets.map((ds) => ({ ...ds, fill: true })),
        };
        return <Line data={areaData} options={options} />;
      default:
        return <div>Unsupported chart type</div>;
    }
  };

  return (
    <div
      style={{
        position: 'absolute',
        left: chart.position.x,
        top: chart.position.y,
        width: chart.size.width,
        height: chart.size.height,
        background: '#1e1e1e',
        border: isDragging ? '2px solid #4a9eff' : '1px solid #444',
        borderRadius: '4px',
        padding: '8px',
        cursor: isDragging ? 'grabbing' : 'grab',
        boxShadow: '0 2px 8px rgba(0, 0, 0, 0.3)',
        zIndex: isDragging ? 1000 : 100,
      }}
      onMouseDown={handleMouseDown}
    >
      <div
        className="chart-header"
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          alignItems: 'center',
          marginBottom: '8px',
          padding: '4px',
          cursor: 'grab',
        }}
      >
        <span style={{ color: '#e0e0e0', fontSize: '12px', fontWeight: 'bold' }}>
          {chart.options.title || 'Chart'}
        </span>
        <div style={{ display: 'flex', gap: '4px' }}>
          {onEdit && (
            <button
              onClick={(e) => {
                e.stopPropagation();
                onEdit(chart);
              }}
              style={{
                background: 'transparent',
                border: 'none',
                color: '#4a9eff',
                cursor: 'pointer',
                fontSize: '14px',
                padding: '0 4px',
              }}
              title="Edit chart"
            >
              ✎
            </button>
          )}
          {onDelete && (
            <button
              onClick={(e) => {
                e.stopPropagation();
                onDelete(chart.id);
              }}
              style={{
                background: 'transparent',
                border: 'none',
                color: '#ff4444',
                cursor: 'pointer',
                fontSize: '16px',
                padding: '0 4px',
              }}
              title="Delete chart"
            >
              ×
            </button>
          )}
        </div>
      </div>
      <div style={{ height: 'calc(100% - 32px)' }}>{renderChart()}</div>
    </div>
  );
};

export default Chart;
