import { AsyncOperation } from '../components/grid/types';

/**
 * Manages async operations to prevent UI blocking
 * Handles formula calculations, imports, exports, etc.
 */
export class AsyncOperationManager {
  private operations = new Map<string, AsyncOperation>();
  private maxConcurrent = 3;
  private runningCount = 0;
  private queue: (() => Promise<void>)[] = [];

  constructor(maxConcurrent = 3) {
    this.maxConcurrent = maxConcurrent;
  }

  /**
   * Add an async operation to the queue
   */
  async addOperation<T>(
    id: string,
    type: AsyncOperation['type'],
    operation: () => Promise<T>,
    onProgress?: (progress: number) => void
  ): Promise<T> {
    return new Promise((resolve, reject) => {
      const asyncOp: AsyncOperation = {
        id,
        type,
        status: 'pending',
        progress: 0
      };

      this.operations.set(id, asyncOp);

      const executeOperation = async () => {
        try {
          this.runningCount++;
          asyncOp.status = 'running';
          this.operations.set(id, { ...asyncOp });

          // Execute with progress tracking
          const result = await this.executeWithProgress(operation, (progress) => {
            asyncOp.progress = progress;
            this.operations.set(id, { ...asyncOp });
            onProgress?.(progress);
          });

          asyncOp.status = 'completed';
          asyncOp.result = result;
          asyncOp.progress = 100;
          this.operations.set(id, { ...asyncOp });

          resolve(result);
        } catch (error) {
          asyncOp.status = 'error';
          asyncOp.error = error instanceof Error ? error.message : String(error);
          this.operations.set(id, { ...asyncOp });
          reject(error);
        } finally {
          this.runningCount--;
          this.processQueue();
        }
      };

      if (this.runningCount < this.maxConcurrent) {
        executeOperation();
      } else {
        this.queue.push(executeOperation);
      }
    });
  }

  /**
   * Cancel an operation
   */
  cancelOperation(id: string): boolean {
    const operation = this.operations.get(id);
    if (!operation || operation.status === 'completed') {
      return false;
    }

    this.operations.delete(id);
    return true;
  }

  /**
   * Get operation status
   */
  getOperation(id: string): AsyncOperation | undefined {
    return this.operations.get(id);
  }

  /**
   * Get all operations
   */
  getAllOperations(): AsyncOperation[] {
    return Array.from(this.operations.values());
  }

  /**
   * Clear completed operations
   */
  clearCompleted(): void {
    for (const [id, operation] of this.operations.entries()) {
      if (operation.status === 'completed' || operation.status === 'error') {
        this.operations.delete(id);
      }
    }
  }

  /**
   * Process the operation queue
   */
  private processQueue(): void {
    while (this.queue.length > 0 && this.runningCount < this.maxConcurrent) {
      const nextOperation = this.queue.shift();
      if (nextOperation) {
        nextOperation();
      }
    }
  }

  /**
   * Execute operation with progress tracking
   */
  private async executeWithProgress<T>(
    operation: () => Promise<T>,
    onProgress: (progress: number) => void
  ): Promise<T> {
    // Start progress tracking
    onProgress(0);

    // For operations that don't naturally provide progress,
    // we can simulate it or use time-based estimation
    const startTime = Date.now();
    const estimatedDuration = 5000; // 5 seconds estimate

    const progressInterval = setInterval(() => {
      const elapsed = Date.now() - startTime;
      const progress = Math.min((elapsed / estimatedDuration) * 90, 90); // Cap at 90%
      onProgress(progress);
    }, 100);

    try {
      const result = await operation();
      onProgress(100);
      return result;
    } finally {
      clearInterval(progressInterval);
    }
  }
}

// Global instance
export const asyncOperationManager = new AsyncOperationManager(3);

/**
 * Utility functions for common async operations
 */
export const AsyncUtils = {
  /**
   * Execute formula calculation asynchronously
   */
  async calculateFormula(
    formula: string,
    cellValues: Map<string, any>,
    onProgress?: (progress: number) => void
  ): Promise<any> {
    const operationId = `formula-${Date.now()}`;
    
    return asyncOperationManager.addOperation(
      operationId,
      'calculation',
      async () => {
        // Simulate heavy calculation
        await new Promise(resolve => setTimeout(resolve, 100));
        
        // In real implementation, this would call the Rust backend
        // return await invoke('evaluate_formula', { formula, cellValues });
        
        // For now, return a placeholder
        return { value: 42, error: null };
      },
      onProgress
    );
  },

  /**
   * Execute batch operations with chunking
   */
  async executeBatch<T, R>(
    items: T[],
    operation: (item: T) => Promise<R>,
    chunkSize = 50,
    onProgress?: (progress: number) => void
  ): Promise<R[]> {
    const results: R[] = [];
    const chunks = this.chunkArray(items, chunkSize);
    
    for (let i = 0; i < chunks.length; i++) {
      const chunk = chunks[i];
      const chunkResults = await Promise.all(chunk.map(operation));
      results.push(...chunkResults);
      
      const progress = ((i + 1) / chunks.length) * 100;
      onProgress?.(progress);
      
      // Yield control to prevent UI blocking
      await new Promise(resolve => setTimeout(resolve, 0));
    }
    
    return results;
  },

  /**
   * Debounced operation execution
   */
  debounce<T extends (...args: any[]) => any>(
    func: T,
    delay: number
  ): (...args: Parameters<T>) => Promise<ReturnType<T>> {
    let timeoutId: number;
    
    return (...args: Parameters<T>): Promise<ReturnType<T>> => {
      return new Promise((resolve) => {
        clearTimeout(timeoutId);
        timeoutId = window.setTimeout(() => {
          resolve(func(...args));
        }, delay);
      });
    };
  },

  /**
   * Chunk array into smaller pieces
   */
  chunkArray<T>(array: T[], chunkSize: number): T[][] {
    const chunks: T[][] = [];
    for (let i = 0; i < array.length; i += chunkSize) {
      chunks.push(array.slice(i, i + chunkSize));
    }
    return chunks;
  },

  /**
   * Memory-efficient data processing
   */
  async processLargeDataset<T, R>(
    data: T[],
    processor: (item: T, index: number) => R | Promise<R>,
    options: {
      batchSize?: number;
      maxMemory?: number; // MB
      onProgress?: (progress: number) => void;
    } = {}
  ): Promise<R[]> {
    const { batchSize = 1000, maxMemory = 100, onProgress } = options;
    const results: R[] = [];
    
    for (let i = 0; i < data.length; i += batchSize) {
      const batch = data.slice(i, i + batchSize);
      const batchResults = await Promise.all(
        batch.map((item, index) => processor(item, i + index))
      );
      
      results.push(...batchResults);
      
      // Check memory usage and trigger GC if needed
      if ('memory' in performance) {
        const memory = (performance as any).memory;
        const usedMB = memory.usedJSHeapSize / 1024 / 1024;
        
        if (usedMB > maxMemory) {
          // Force garbage collection if available
          if ('gc' in window) {
            (window as any).gc();
          }
          
          // Yield control to allow GC
          await new Promise(resolve => setTimeout(resolve, 10));
        }
      }
      
      const progress = ((i + batch.length) / data.length) * 100;
      onProgress?.(progress);
      
      // Yield control to prevent UI blocking
      await new Promise(resolve => setTimeout(resolve, 0));
    }
    
    return results;
  }
};
