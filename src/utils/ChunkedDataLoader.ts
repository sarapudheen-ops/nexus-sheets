import { invoke } from '@tauri-apps/api/core';
import { CellData } from '../types';
import { memoryManager } from './MemoryManager';
import { errorHandler } from './ErrorHandler';

/**
 * Chunked data loader for massive spreadsheet files
 * Implements lazy loading and progressive rendering
 */

export interface ChunkInfo {
  startRow: number;
  endRow: number;
  startCol: number;
  endCol: number;
  loaded: boolean;
  loading: boolean;
  lastAccessed: number;
  size: number;
}

export interface LoadingProgress {
  totalChunks: number;
  loadedChunks: number;
  currentChunk: number;
  percentage: number;
  estimatedTimeRemaining: number;
}

export class ChunkedDataLoader {
  private chunks = new Map<string, ChunkInfo>();
  private loadingQueue: string[] = [];
  private isProcessingQueue = false;
  private chunkSize = 1000; // rows per chunk
  private maxConcurrentLoads = 3;
  private currentLoads = 0;
  private progressCallback?: (progress: LoadingProgress) => void;

  constructor(chunkSize = 1000) {
    this.chunkSize = chunkSize;
  }

  /**
   * Set progress callback for loading updates
   */
  setProgressCallback(callback: (progress: LoadingProgress) => void): void {
    this.progressCallback = callback;
  }

  /**
   * Get chunk key for coordinates
   */
  private getChunkKey(row: number, col: number): string {
    const chunkRow = Math.floor(row / this.chunkSize);
    const chunkCol = Math.floor(col / 100); // 100 columns per chunk
    return `${chunkRow}-${chunkCol}`;
  }

  /**
   * Get chunk info for coordinates
   */
  private getChunkInfo(row: number, col: number): ChunkInfo {
    const chunkKey = this.getChunkKey(row, col);
    
    if (!this.chunks.has(chunkKey)) {
      const chunkRow = Math.floor(row / this.chunkSize);
      const chunkCol = Math.floor(col / 100);
      
      const chunkInfo: ChunkInfo = {
        startRow: chunkRow * this.chunkSize,
        endRow: (chunkRow + 1) * this.chunkSize - 1,
        startCol: chunkCol * 100,
        endCol: (chunkCol + 1) * 100 - 1,
        loaded: false,
        loading: false,
        lastAccessed: Date.now(),
        size: 0
      };
      
      this.chunks.set(chunkKey, chunkInfo);
    }
    
    return this.chunks.get(chunkKey)!;
  }

  /**
   * Load data for a specific range with chunking
   */
  async loadRange(
    sheetId: string,
    startRow: number,
    endRow: number,
    startCol: number = 0,
    endCol: number = 100
  ): Promise<CellData[]> {
    try {
      const chunks = this.getRequiredChunks(startRow, endRow, startCol, endCol);
      const loadPromises: Promise<void>[] = [];

      // Queue chunks for loading
      for (const chunkKey of chunks) {
        const chunkInfo = this.chunks.get(chunkKey)!;
        
        if (!chunkInfo.loaded && !chunkInfo.loading) {
          loadPromises.push(this.loadChunk(sheetId, chunkKey));
        }
      }

      // Wait for all chunks to load
      await Promise.all(loadPromises);

      // Collect data from loaded chunks
      const result: CellData[] = [];
      
      for (const chunkKey of chunks) {
        const chunkData = memoryManager.getCell(`chunk:${chunkKey}`);
        if (chunkData) {
          const cells = chunkData as CellData[];
          for (const cell of cells) {
            if (cell.row >= startRow && cell.row <= endRow &&
                cell.col >= startCol && cell.col <= endCol) {
              result.push(cell);
            }
          }
        }
      }

      return result;

    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'loadRange',
        sheetId,
        startRow,
        endRow,
        startCol,
        endCol
      });
      return [];
    }
  }

  /**
   * Get required chunks for a range
   */
  private getRequiredChunks(
    startRow: number,
    endRow: number,
    startCol: number,
    endCol: number
  ): string[] {
    const chunks: string[] = [];
    
    const startChunkRow = Math.floor(startRow / this.chunkSize);
    const endChunkRow = Math.floor(endRow / this.chunkSize);
    const startChunkCol = Math.floor(startCol / 100);
    const endChunkCol = Math.floor(endCol / 100);
    
    for (let chunkRow = startChunkRow; chunkRow <= endChunkRow; chunkRow++) {
      for (let chunkCol = startChunkCol; chunkCol <= endChunkCol; chunkCol++) {
        chunks.push(`${chunkRow}-${chunkCol}`);
      }
    }
    
    return chunks;
  }

  /**
   * Load a specific chunk
   */
  private async loadChunk(sheetId: string, chunkKey: string): Promise<void> {
    const chunkInfo = this.chunks.get(chunkKey);
    if (!chunkInfo || chunkInfo.loaded || chunkInfo.loading) {
      return;
    }

    chunkInfo.loading = true;
    this.currentLoads++;

    try {
      // Update progress
      this.updateProgress();

      // Load chunk data from backend
      const data = await invoke<CellData[]>('get_chunk_data', {
        sheetId,
        startRow: chunkInfo.startRow,
        endRow: chunkInfo.endRow,
        startCol: chunkInfo.startCol,
        endCol: chunkInfo.endCol
      });

      // Store in memory manager
      memoryManager.setCell(`chunk:${chunkKey}`, data as any);
      
      chunkInfo.loaded = true;
      chunkInfo.size = data.length;
      chunkInfo.lastAccessed = Date.now();

      console.log(`Loaded chunk ${chunkKey}: ${data.length} cells`);

    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'loadChunk',
        chunkKey,
        sheetId
      });
    } finally {
      chunkInfo.loading = false;
      this.currentLoads--;
      this.updateProgress();
    }
  }

  /**
   * Preload chunks around a specific area
   */
  async preloadArea(
    sheetId: string,
    centerRow: number,
    centerCol: number,
    radius: number = 2
  ): Promise<void> {
    const preloadPromises: Promise<void>[] = [];
    
    const startRow = Math.max(0, centerRow - radius * this.chunkSize);
    const endRow = centerRow + radius * this.chunkSize;
    const startCol = Math.max(0, centerCol - radius * 100);
    const endCol = centerCol + radius * 100;
    
    const chunks = this.getRequiredChunks(startRow, endRow, startCol, endCol);
    
    for (const chunkKey of chunks) {
      const chunkInfo = this.chunks.get(chunkKey);
      if (chunkInfo && !chunkInfo.loaded && !chunkInfo.loading) {
        preloadPromises.push(this.loadChunk(sheetId, chunkKey));
      }
    }
    
    // Load chunks with concurrency limit
    await this.processWithConcurrencyLimit(preloadPromises);
  }

  /**
   * Process promises with concurrency limit
   */
  private async processWithConcurrencyLimit(promises: Promise<void>[]): Promise<void> {
    const executing: Promise<void>[] = [];
    
    for (const promise of promises) {
      const wrapped = promise.then(() => {
        executing.splice(executing.indexOf(wrapped), 1);
      });
      
      executing.push(wrapped);
      
      if (executing.length >= this.maxConcurrentLoads) {
        await Promise.race(executing);
      }
    }
    
    await Promise.all(executing);
  }

  /**
   * Update loading progress
   */
  private updateProgress(): void {
    if (!this.progressCallback) return;

    const totalChunks = this.chunks.size;
    const loadedChunks = Array.from(this.chunks.values())
      .filter(chunk => chunk.loaded).length;
    const currentChunk = Array.from(this.chunks.values())
      .filter(chunk => chunk.loading).length;
    
    const percentage = totalChunks > 0 ? (loadedChunks / totalChunks) * 100 : 0;
    
    // Estimate time remaining based on loading speed
    const estimatedTimeRemaining = this.estimateTimeRemaining(
      loadedChunks,
      totalChunks - loadedChunks
    );

    this.progressCallback({
      totalChunks,
      loadedChunks,
      currentChunk,
      percentage,
      estimatedTimeRemaining
    });
  }

  /**
   * Estimate time remaining for loading
   */
  private estimateTimeRemaining(loaded: number, remaining: number): number {
    if (loaded === 0 || remaining === 0) return 0;
    
    // Simple estimation based on average loading time
    const avgTimePerChunk = 100; // ms (rough estimate)
    return (remaining * avgTimePerChunk) / this.maxConcurrentLoads;
  }

  /**
   * Clean up old chunks to free memory
   */
  cleanupOldChunks(): void {
    const now = Date.now();
    const maxAge = 5 * 60 * 1000; // 5 minutes
    
    const chunksToRemove: string[] = [];
    
    for (const [chunkKey, chunkInfo] of this.chunks.entries()) {
      if (chunkInfo.loaded && (now - chunkInfo.lastAccessed) > maxAge) {
        chunksToRemove.push(chunkKey);
      }
    }
    
    for (const chunkKey of chunksToRemove) {
      memoryManager.removeCell(`chunk:${chunkKey}`);
      this.chunks.delete(chunkKey);
    }
    
    if (chunksToRemove.length > 0) {
      console.log(`Cleaned up ${chunksToRemove.length} old chunks`);
    }
  }

  /**
   * Get loading statistics
   */
  getStats(): {
    totalChunks: number;
    loadedChunks: number;
    loadingChunks: number;
    memoryUsage: number;
  } {
    const chunks = Array.from(this.chunks.values());
    
    return {
      totalChunks: chunks.length,
      loadedChunks: chunks.filter(c => c.loaded).length,
      loadingChunks: chunks.filter(c => c.loading).length,
      memoryUsage: chunks.reduce((sum, c) => sum + c.size, 0)
    };
  }

  /**
   * Load large file progressively
   */
  async loadLargeFile(
    sheetId: string,
    totalRows: number,
    totalCols: number,
    onProgress?: (progress: LoadingProgress) => void
  ): Promise<void> {
    if (onProgress) {
      this.setProgressCallback(onProgress);
    }

    try {
      // Calculate total chunks needed
      const rowChunks = Math.ceil(totalRows / this.chunkSize);
      const colChunks = Math.ceil(totalCols / 100);
      const totalChunks = rowChunks * colChunks;

      console.log(`Loading large file: ${totalChunks} chunks (${totalRows} rows, ${totalCols} cols)`);

      // Load chunks in batches to avoid overwhelming the system
      const batchSize = 10;
      const loadPromises: Promise<void>[] = [];

      for (let rowChunk = 0; rowChunk < rowChunks; rowChunk++) {
        for (let colChunk = 0; colChunk < colChunks; colChunk++) {
          const chunkKey = `${rowChunk}-${colChunk}`;
          
          // Initialize chunk info
          this.chunks.set(chunkKey, {
            startRow: rowChunk * this.chunkSize,
            endRow: Math.min((rowChunk + 1) * this.chunkSize - 1, totalRows - 1),
            startCol: colChunk * 100,
            endCol: Math.min((colChunk + 1) * 100 - 1, totalCols - 1),
            loaded: false,
            loading: false,
            lastAccessed: Date.now(),
            size: 0
          });

          loadPromises.push(this.loadChunk(sheetId, chunkKey));

          // Process in batches
          if (loadPromises.length >= batchSize) {
            await this.processWithConcurrencyLimit(loadPromises.splice(0, batchSize));
          }
        }
      }

      // Process remaining chunks
      if (loadPromises.length > 0) {
        await this.processWithConcurrencyLimit(loadPromises);
      }

      console.log('Large file loading completed');

    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'loadLargeFile',
        sheetId,
        totalRows,
        totalCols
      });
    }
  }
}

// Global chunked data loader instance
export const chunkedDataLoader = new ChunkedDataLoader(1000);
