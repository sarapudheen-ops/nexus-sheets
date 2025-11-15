import { useState, useEffect, useMemo, useCallback, useRef } from 'react';
import { CellInfo, PerformanceMetrics } from '../types';
import { GRID_CONSTANTS, PERFORMANCE_THRESHOLDS } from '../constants';

/**
 * Performance monitoring and optimization hook for the Grid component
 */
export function useGridPerformance(
  cells: Map<string, CellInfo>,
  selectedCell: { row: number; col: number } | null,
  selectedRange: { startRow: number; startCol: number; endRow: number; endCol: number } | null
) {
  const [isScrolling, setIsScrolling] = useState(false);
  const [renderMetrics, setRenderMetrics] = useState<PerformanceMetrics>({
    fps: 60,
    renderTime: 0,
    cellsRendered: 0,
    memoryUsage: 0
  });

  const frameCountRef = useRef(0);
  const lastFrameTimeRef = useRef(performance.now());
  const renderStartTimeRef = useRef(0);
  const scrollTimeoutRef = useRef<number>();

  // Optimized cell cache with LRU eviction
  const optimizedCells = useMemo(() => {
    const cache = new Map<string, CellInfo>();
    const maxSize = GRID_CONSTANTS.MAX_CELLS_IN_MEMORY;
    
    // Add cells to cache with size limit
    for (const [key, value] of cells.entries()) {
      if (cache.size >= maxSize) {
        // Remove oldest entries (simple LRU)
        const firstKey = cache.keys().next().value;
        if (firstKey) cache.delete(firstKey);
      }
      cache.set(key, value);
    }
    
    return cache;
  }, [cells]);

  // FPS monitoring
  useEffect(() => {
    let animationId: number;
    
    const measureFPS = () => {
      const now = performance.now();
      const deltaTime = now - lastFrameTimeRef.current;
      
      if (deltaTime >= 1000) { // Update every second
        const fps = Math.round((frameCountRef.current * 1000) / deltaTime);
        
        setRenderMetrics(prev => ({
          ...prev,
          fps: Math.min(fps, 60),
          renderTime: performance.now() - renderStartTimeRef.current
        }));
        
        frameCountRef.current = 0;
        lastFrameTimeRef.current = now;
        
        // Performance warnings
        if (fps < PERFORMANCE_THRESHOLDS.FPS_WARNING) {
          console.warn(`Low FPS detected: ${fps}fps`);
        }
      }
      
      frameCountRef.current++;
      animationId = requestAnimationFrame(measureFPS);
    };
    
    animationId = requestAnimationFrame(measureFPS);
    
    return () => {
      if (animationId) {
        cancelAnimationFrame(animationId);
      }
    };
  }, []);

  // Memory usage monitoring
  useEffect(() => {
    const updateMemoryUsage = () => {
      if ('memory' in performance) {
        const memory = (performance as any).memory;
        const usage = memory.usedJSHeapSize / memory.jsHeapSizeLimit;
        
        setRenderMetrics(prev => ({
          ...prev,
          memoryUsage: usage,
          cellsRendered: optimizedCells.size
        }));
        
        // Memory warnings
        if (usage > PERFORMANCE_THRESHOLDS.MEMORY_WARNING) {
          console.warn(`High memory usage: ${(usage * 100).toFixed(1)}%`);
        }
      }
    };
    
    const interval = setInterval(updateMemoryUsage, 2000);
    return () => clearInterval(interval);
  }, [optimizedCells.size]);

  // Scroll state management
  const handleScrollStart = useCallback(() => {
    renderStartTimeRef.current = performance.now();
    setIsScrolling(true);
    
    if (scrollTimeoutRef.current) {
      clearTimeout(scrollTimeoutRef.current);
    }
  }, []);

  const handleScrollEnd = useCallback(() => {
    scrollTimeoutRef.current = setTimeout(() => {
      setIsScrolling(false);
    }, GRID_CONSTANTS.SCROLL_DEBOUNCE_MS);
  }, []);

  // Performance optimization suggestions
  const getOptimizationSuggestions = useCallback(() => {
    const suggestions: string[] = [];
    
    if (renderMetrics.fps < PERFORMANCE_THRESHOLDS.FPS_CRITICAL) {
      suggestions.push('Consider reducing virtual overscan or enabling deferred rendering');
    }
    
    if (renderMetrics.memoryUsage > PERFORMANCE_THRESHOLDS.MEMORY_CRITICAL) {
      suggestions.push('Memory usage is high - consider reducing cache size or implementing garbage collection');
    }
    
    if (optimizedCells.size > GRID_CONSTANTS.LARGE_DATASET_THRESHOLD) {
      suggestions.push('Large dataset detected - enable async rendering for better performance');
    }
    
    return suggestions;
  }, [renderMetrics, optimizedCells.size]);

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (scrollTimeoutRef.current) {
        clearTimeout(scrollTimeoutRef.current);
      }
    };
  }, []);

  return {
    isScrolling,
    renderMetrics,
    optimizedCells,
    onScrollStart: handleScrollStart,
    onScrollEnd: handleScrollEnd,
    optimizationSuggestions: getOptimizationSuggestions()
  };
}
