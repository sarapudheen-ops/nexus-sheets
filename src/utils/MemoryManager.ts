import { CellInfo, MemoryConfig } from '../components/grid/types';
import { MEMORY_CONFIGS } from '../components/grid/constants';

/**
 * Advanced memory management for large spreadsheet datasets
 */
export class MemoryManager {
  private cache = new Map<string, CellInfo>();
  private accessTimes = new Map<string, number>();
  private accessCounts = new Map<string, number>();
  private config: MemoryConfig;
  private lastGCTime = 0;

  constructor(datasetSize: 'small' | 'medium' | 'large' | 'xlarge' = 'medium') {
    this.config = MEMORY_CONFIGS[datasetSize];
  }

  /**
   * Get cell data with intelligent caching
   */
  getCell(key: string): CellInfo | undefined {
    const cell = this.cache.get(key);
    
    if (cell) {
      // Update access tracking
      this.accessTimes.set(key, Date.now());
      this.accessCounts.set(key, (this.accessCounts.get(key) || 0) + 1);
    }
    
    return cell;
  }

  /**
   * Set cell data with memory management
   */
  setCell(key: string, cell: CellInfo): void {
    // Check if we need to free memory first
    if (this.cache.size >= this.config.maxCellsInMemory) {
      this.evictCells();
    }
    
    this.cache.set(key, cell);
    this.accessTimes.set(key, Date.now());
    this.accessCounts.set(key, 1);
  }

  /**
   * Batch set cells for better performance
   */
  setBatchCells(cells: Map<string, CellInfo>): void {
    const cellsToAdd = Array.from(cells.entries());
    
    // Check if we need to free memory
    const availableSpace = this.config.maxCellsInMemory - this.cache.size;
    if (cellsToAdd.length > availableSpace) {
      this.evictCells(cellsToAdd.length - availableSpace);
    }
    
    // Add all cells
    const now = Date.now();
    for (const [key, cell] of cellsToAdd) {
      this.cache.set(key, cell);
      this.accessTimes.set(key, now);
      this.accessCounts.set(key, 1);
    }
  }

  /**
   * Remove cell from cache
   */
  removeCell(key: string): void {
    this.cache.delete(key);
    this.accessTimes.delete(key);
    this.accessCounts.delete(key);
  }

  /**
   * Clear all cached data
   */
  clear(): void {
    this.cache.clear();
    this.accessTimes.clear();
    this.accessCounts.clear();
  }

  /**
   * Get memory usage statistics
   */
  getMemoryStats(): {
    cacheSize: number;
    maxSize: number;
    utilizationPercent: number;
    estimatedMemoryMB: number;
  } {
    const cacheSize = this.cache.size;
    const maxSize = this.config.maxCellsInMemory;
    const utilizationPercent = (cacheSize / maxSize) * 100;
    
    // Estimate memory usage (rough calculation)
    const avgCellSize = 200; // bytes per cell (estimated)
    const estimatedMemoryMB = (cacheSize * avgCellSize) / (1024 * 1024);
    
    return {
      cacheSize,
      maxSize,
      utilizationPercent,
      estimatedMemoryMB
    };
  }

  /**
   * Trigger garbage collection if needed
   */
  checkAndGC(): boolean {
    const stats = this.getMemoryStats();
    const now = Date.now();
    
    // Check if GC is needed
    const needsGC = 
      stats.utilizationPercent > (this.config.gcThreshold * 100) ||
      (now - this.lastGCTime) > 30000; // Force GC every 30 seconds
    
    if (needsGC) {
      this.evictCells();
      this.lastGCTime = now;
      return true;
    }
    
    return false;
  }

  /**
   * Preload cells around a given range
   */
  preloadRange(
    centerRow: number,
    centerCol: number,
    loadCell: (row: number, col: number) => Promise<CellInfo | undefined>
  ): Promise<void> {
    const distance = this.config.preloadDistance;
    const promises: Promise<void>[] = [];
    
    const startRow = Math.max(0, centerRow - distance);
    const endRow = centerRow + distance;
    const startCol = Math.max(0, centerCol - distance);
    const endCol = centerCol + distance;
    
    for (let row = startRow; row <= endRow; row++) {
      for (let col = startCol; col <= endCol; col++) {
        const key = `${row}-${col}`;
        
        if (!this.cache.has(key)) {
          promises.push(
            loadCell(row, col).then(cell => {
              if (cell) {
                this.setCell(key, cell);
              }
            }).catch(() => {
              // Ignore errors in preloading
            })
          );
        }
      }
    }
    
    return Promise.all(promises).then(() => {});
  }

  /**
   * Evict cells based on strategy
   */
  private evictCells(count?: number): void {
    const targetCount = count || Math.floor(this.cache.size * 0.2); // Remove 20% by default
    const candidates: Array<{ key: string; score: number }> = [];
    
    // Calculate eviction scores based on strategy
    for (const key of this.cache.keys()) {
      const score = this.calculateEvictionScore(key);
      candidates.push({ key, score });
    }
    
    // Sort by score (lower scores get evicted first)
    candidates.sort((a, b) => a.score - b.score);
    
    // Remove the lowest scoring cells
    for (let i = 0; i < Math.min(targetCount, candidates.length); i++) {
      const key = candidates[i].key;
      this.removeCell(key);
    }
  }

  /**
   * Calculate eviction score for a cell
   */
  private calculateEvictionScore(key: string): number {
    const accessTime = this.accessTimes.get(key) || 0;
    const accessCount = this.accessCounts.get(key) || 0;
    const now = Date.now();
    
    switch (this.config.cacheStrategy) {
      case 'lru': // Least Recently Used
        return now - accessTime;
        
      case 'lfu': // Least Frequently Used
        return -accessCount;
        
      case 'adaptive': // Adaptive strategy
        const recency = now - accessTime;
        const frequency = accessCount;
        
        // Combine recency and frequency with weights
        const recencyWeight = 0.7;
        const frequencyWeight = 0.3;
        
        const normalizedRecency = recency / (24 * 60 * 60 * 1000); // Normalize to days
        const normalizedFrequency = Math.min(frequency / 100, 1); // Normalize to 0-1
        
        return (recencyWeight * normalizedRecency) - (frequencyWeight * normalizedFrequency);
        
      default:
        return Math.random(); // Random eviction as fallback
    }
  }

  /**
   * Get cache hit rate
   */
  getCacheHitRate(): number {
    // This would need to be tracked over time in a real implementation
    return 0.85; // Placeholder
  }

  /**
   * Optimize cache configuration based on usage patterns
   */
  optimizeConfiguration(): void {
    const stats = this.getMemoryStats();
    const hitRate = this.getCacheHitRate();
    
    // Adjust cache size based on hit rate
    if (hitRate > 0.9 && stats.utilizationPercent > 80) {
      // High hit rate and high utilization - increase cache size
      this.config.maxCellsInMemory = Math.min(
        this.config.maxCellsInMemory * 1.2,
        100000
      );
    } else if (hitRate < 0.7) {
      // Low hit rate - might need different strategy
      if (this.config.cacheStrategy === 'lru') {
        this.config.cacheStrategy = 'adaptive';
      }
    }
    
    // Adjust GC threshold based on memory pressure
    if (stats.estimatedMemoryMB > 50) {
      this.config.gcThreshold = Math.max(0.6, this.config.gcThreshold - 0.1);
    }
  }
}

// Global memory manager instance
export const memoryManager = new MemoryManager('medium');

/**
 * Memory monitoring utilities
 */
export const MemoryUtils = {
  /**
   * Get current memory usage
   */
  getCurrentMemoryUsage(): {
    used: number;
    total: number;
    percentage: number;
  } {
    if ('memory' in performance) {
      const memory = (performance as any).memory;
      return {
        used: memory.usedJSHeapSize,
        total: memory.jsHeapSizeLimit,
        percentage: (memory.usedJSHeapSize / memory.jsHeapSizeLimit) * 100
      };
    }
    
    return { used: 0, total: 0, percentage: 0 };
  },

  /**
   * Monitor memory usage over time
   */
  startMemoryMonitoring(
    onMemoryUpdate: (usage: { used: number; total: number; percentage: number }) => void,
    interval = 2000
  ): () => void {
    const intervalId = setInterval(() => {
      const usage = this.getCurrentMemoryUsage();
      onMemoryUpdate(usage);
      
      // Trigger GC if memory usage is high
      if (usage.percentage > 85) {
        memoryManager.checkAndGC();
      }
    }, interval);
    
    return () => clearInterval(intervalId);
  },

  /**
   * Force garbage collection if available
   */
  forceGC(): boolean {
    if ('gc' in window) {
      (window as any).gc();
      return true;
    }
    return false;
  }
};
