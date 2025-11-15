import React, { useState, useEffect, memo } from 'react';
import { PerformanceMetrics } from './grid/types';
import { MemoryUtils } from '../utils/MemoryManager';
import { asyncOperationManager } from '../utils/AsyncOperationManager';
import { errorHandler } from '../utils/ErrorHandler';

interface PerformanceMonitorProps {
  isVisible: boolean;
  onClose: () => void;
}

/**
 * Real-time performance monitoring dashboard
 * Shows FPS, memory usage, errors, and optimization suggestions
 */
export const PerformanceMonitor = memo<PerformanceMonitorProps>(({ isVisible, onClose }) => {
  const [metrics, setMetrics] = useState<PerformanceMetrics>({
    fps: 60,
    renderTime: 0,
    cellsRendered: 0,
    memoryUsage: 0
  });

  const [memoryStats, setMemoryStats] = useState({
    used: 0,
    total: 0,
    percentage: 0
  });

  const [operations, setOperations] = useState(asyncOperationManager.getAllOperations());
  const [errors, setErrors] = useState(errorHandler.getErrors().slice(0, 10));
  const [suggestions, setSuggestions] = useState<string[]>([]);

  useEffect(() => {
    if (!isVisible) return;

    const interval = setInterval(() => {
      // Update memory stats
      const memory = MemoryUtils.getCurrentMemoryUsage();
      setMemoryStats(memory);

      // Update operations
      setOperations(asyncOperationManager.getAllOperations());

      // Update errors
      setErrors(errorHandler.getErrors().slice(0, 10));

      // Generate performance suggestions
      generateSuggestions(memory);
    }, 1000);

    return () => clearInterval(interval);
  }, [isVisible]);

  const generateSuggestions = (memory: { percentage: number }) => {
    const newSuggestions: string[] = [];

    if (metrics.fps < 45) {
      newSuggestions.push('Low FPS detected - consider reducing virtual overscan');
    }

    if (memory.percentage > 80) {
      newSuggestions.push('High memory usage - enable garbage collection');
    }

    if (metrics.renderTime > 16) {
      newSuggestions.push('Slow rendering - enable deferred rendering for large datasets');
    }

    if (operations.filter(op => op.status === 'running').length > 3) {
      newSuggestions.push('Many concurrent operations - consider reducing batch size');
    }

    setSuggestions(newSuggestions);
  };

  const getStatusColor = (value: number, thresholds: { warning: number; critical: number }) => {
    if (value >= thresholds.critical) return '#ff4444';
    if (value >= thresholds.warning) return '#ffaa00';
    return '#44ff44';
  };

  if (!isVisible) return null;

  return (
    <div style={{
      position: 'fixed',
      top: 20,
      right: 20,
      width: 400,
      maxHeight: '80vh',
      backgroundColor: '#1a1a1a',
      border: '1px solid #333',
      borderRadius: 8,
      padding: 16,
      color: '#e0e0e0',
      fontSize: 12,
      fontFamily: 'monospace',
      zIndex: 10000,
      overflow: 'auto',
      boxShadow: '0 4px 20px rgba(0,0,0,0.5)'
    }}>
      {/* Header */}
      <div style={{
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
        marginBottom: 16,
        paddingBottom: 8,
        borderBottom: '1px solid #333'
      }}>
        <h3 style={{ margin: 0, color: '#fff' }}>Performance Monitor</h3>
        <button
          onClick={onClose}
          style={{
            background: 'none',
            border: 'none',
            color: '#ccc',
            cursor: 'pointer',
            fontSize: 16
          }}
        >
          ×
        </button>
      </div>

      {/* Performance Metrics */}
      <div style={{ marginBottom: 16 }}>
        <h4 style={{ margin: '0 0 8px 0', color: '#fff' }}>Performance</h4>
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
          <div>
            <div>FPS: <span style={{ color: getStatusColor(metrics.fps, { warning: 45, critical: 30 }) }}>
              {metrics.fps}
            </span></div>
            <div>Render Time: <span style={{ color: getStatusColor(metrics.renderTime, { warning: 16, critical: 33 }) }}>
              {metrics.renderTime.toFixed(1)}ms
            </span></div>
          </div>
          <div>
            <div>Cells Rendered: {metrics.cellsRendered}</div>
            <div>Memory Usage: <span style={{ color: getStatusColor(memoryStats.percentage, { warning: 70, critical: 85 }) }}>
              {memoryStats.percentage.toFixed(1)}%
            </span></div>
          </div>
        </div>
      </div>

      {/* Memory Details */}
      <div style={{ marginBottom: 16 }}>
        <h4 style={{ margin: '0 0 8px 0', color: '#fff' }}>Memory</h4>
        <div>
          <div>Used: {(memoryStats.used / 1024 / 1024).toFixed(1)} MB</div>
          <div>Total: {(memoryStats.total / 1024 / 1024).toFixed(1)} MB</div>
          <div style={{
            width: '100%',
            height: 8,
            backgroundColor: '#333',
            borderRadius: 4,
            overflow: 'hidden',
            marginTop: 4
          }}>
            <div style={{
              width: `${memoryStats.percentage}%`,
              height: '100%',
              backgroundColor: getStatusColor(memoryStats.percentage, { warning: 70, critical: 85 }),
              transition: 'width 0.3s ease'
            }} />
          </div>
        </div>
      </div>

      {/* Active Operations */}
      <div style={{ marginBottom: 16 }}>
        <h4 style={{ margin: '0 0 8px 0', color: '#fff' }}>
          Active Operations ({operations.filter(op => op.status === 'running').length})
        </h4>
        <div style={{ maxHeight: 100, overflow: 'auto' }}>
          {operations.filter(op => op.status === 'running').map(op => (
            <div key={op.id} style={{
              padding: '4px 0',
              borderBottom: '1px solid #2a2a2a'
            }}>
              <div>{op.type}: {op.progress}%</div>
              <div style={{
                width: '100%',
                height: 4,
                backgroundColor: '#333',
                borderRadius: 2,
                overflow: 'hidden',
                marginTop: 2
              }}>
                <div style={{
                  width: `${op.progress}%`,
                  height: '100%',
                  backgroundColor: '#0078d4',
                  transition: 'width 0.3s ease'
                }} />
              </div>
            </div>
          ))}
          {operations.filter(op => op.status === 'running').length === 0 && (
            <div style={{ color: '#888', fontStyle: 'italic' }}>No active operations</div>
          )}
        </div>
      </div>

      {/* Recent Errors */}
      <div style={{ marginBottom: 16 }}>
        <h4 style={{ margin: '0 0 8px 0', color: '#fff' }}>
          Recent Errors ({errors.length})
        </h4>
        <div style={{ maxHeight: 120, overflow: 'auto' }}>
          {errors.map(error => (
            <div key={error.id} style={{
              padding: '4px 0',
              borderBottom: '1px solid #2a2a2a',
              fontSize: 11
            }}>
              <div style={{
                color: error.severity === 'critical' ? '#ff4444' : 
                       error.severity === 'high' ? '#ffaa00' : '#888'
              }}>
                [{error.severity.toUpperCase()}] {error.category}
              </div>
              <div style={{ color: '#ccc' }}>{error.message}</div>
              <div style={{ color: '#666', fontSize: 10 }}>
                {new Date(error.timestamp).toLocaleTimeString()}
              </div>
            </div>
          ))}
          {errors.length === 0 && (
            <div style={{ color: '#888', fontStyle: 'italic' }}>No recent errors</div>
          )}
        </div>
      </div>

      {/* Performance Suggestions */}
      <div style={{ marginBottom: 16 }}>
        <h4 style={{ margin: '0 0 8px 0', color: '#fff' }}>
          Optimization Suggestions ({suggestions.length})
        </h4>
        <div style={{ maxHeight: 100, overflow: 'auto' }}>
          {suggestions.map((suggestion, index) => (
            <div key={index} style={{
              padding: '4px 0',
              borderBottom: '1px solid #2a2a2a',
              fontSize: 11,
              color: '#ffaa00'
            }}>
              • {suggestion}
            </div>
          ))}
          {suggestions.length === 0 && (
            <div style={{ color: '#44ff44', fontStyle: 'italic' }}>
              ✓ Performance is optimal
            </div>
          )}
        </div>
      </div>

      {/* Quick Actions */}
      <div>
        <h4 style={{ margin: '0 0 8px 0', color: '#fff' }}>Quick Actions</h4>
        <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          <button
            onClick={() => {
              if ('gc' in window) {
                (window as any).gc();
              }
            }}
            style={{
              padding: '4px 8px',
              backgroundColor: '#333',
              border: '1px solid #555',
              color: '#ccc',
              borderRadius: 4,
              cursor: 'pointer',
              fontSize: 10
            }}
          >
            Force GC
          </button>
          <button
            onClick={() => errorHandler.clearErrors()}
            style={{
              padding: '4px 8px',
              backgroundColor: '#333',
              border: '1px solid #555',
              color: '#ccc',
              borderRadius: 4,
              cursor: 'pointer',
              fontSize: 10
            }}
          >
            Clear Errors
          </button>
          <button
            onClick={() => asyncOperationManager.clearCompleted()}
            style={{
              padding: '4px 8px',
              backgroundColor: '#333',
              border: '1px solid #555',
              color: '#ccc',
              borderRadius: 4,
              cursor: 'pointer',
              fontSize: 10
            }}
          >
            Clear Completed
          </button>
        </div>
      </div>
    </div>
  );
});

PerformanceMonitor.displayName = 'PerformanceMonitor';
