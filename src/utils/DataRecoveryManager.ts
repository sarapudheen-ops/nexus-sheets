import { invoke } from '@tauri-apps/api/core';
import { errorHandler } from './ErrorHandler';
import { memoryManager } from './MemoryManager';

/**
 * Robust data recovery and persistence system
 * Handles autosave, crash recovery, version control, and data integrity
 */

export interface RecoverySnapshot {
  id: string;
  timestamp: number;
  sheetId: string;
  data: any;
  checksum: string;
  version: number;
  compressed: boolean;
  size: number;
}

export interface RecoveryConfig {
  autosaveInterval: number;    // milliseconds
  maxSnapshots: number;        // maximum snapshots to keep
  compressionEnabled: boolean;
  checksumValidation: boolean;
  incrementalBackup: boolean;
}

export interface DataIntegrityCheck {
  isValid: boolean;
  errors: string[];
  warnings: string[];
  corruptedCells: Array<{ row: number; col: number; reason: string }>;
  recoverable: boolean;
}

class DataRecoveryManager {
  private config: RecoveryConfig = {
    autosaveInterval: 30000,     // 30 seconds
    maxSnapshots: 50,
    compressionEnabled: true,
    checksumValidation: true,
    incrementalBackup: true
  };

  private snapshots = new Map<string, RecoverySnapshot[]>();
  private autosaveTimers = new Map<string, number>();
  private lastSaveData = new Map<string, string>();
  private isRecovering = false;

  constructor(config?: Partial<RecoveryConfig>) {
    if (config) {
      this.config = { ...this.config, ...config };
    }
    
    this.setupCrashDetection();
    this.setupPeriodicCleanup();
  }

  /**
   * Setup crash detection
   */
  private setupCrashDetection(): void {
    // Set flag indicating app is running
    localStorage.setItem('nexus_sheets_running', 'true');
    
    // Clear flag on normal shutdown
    window.addEventListener('beforeunload', () => {
      localStorage.removeItem('nexus_sheets_running');
    });
    
    // Check for crash on startup
    window.addEventListener('load', () => {
      this.checkForCrash();
    });
  }

  /**
   * Check if app crashed previously
   */
  private async checkForCrash(): Promise<void> {
    const wasRunning = localStorage.getItem('nexus_sheets_running');
    
    if (wasRunning === 'true') {
      console.warn('Potential crash detected - starting recovery process');
      await this.performCrashRecovery();
    }
    
    // Clear the flag
    localStorage.removeItem('nexus_sheets_running');
  }

  /**
   * Perform crash recovery
   */
  private async performCrashRecovery(): Promise<void> {
    if (this.isRecovering) return;
    
    this.isRecovering = true;
    
    try {
      // Get list of sheets that were open
      const openSheets = this.getOpenSheets();
      
      for (const sheetId of openSheets) {
        await this.recoverSheet(sheetId);
      }
      
      // Notify user of recovery
      this.notifyRecoveryComplete(openSheets.length);
      
    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'crashRecovery'
      });
    } finally {
      this.isRecovering = false;
    }
  }

  /**
   * Get list of sheets that were open during crash
   */
  private getOpenSheets(): string[] {
    const openSheetsData = localStorage.getItem('nexus_sheets_open');
    if (!openSheetsData) return [];
    
    try {
      return JSON.parse(openSheetsData);
    } catch {
      return [];
    }
  }

  /**
   * Recover a specific sheet
   */
  private async recoverSheet(sheetId: string): Promise<void> {
    try {
      const snapshots = this.snapshots.get(sheetId) || [];
      
      if (snapshots.length === 0) {
        console.warn(`No recovery snapshots found for sheet ${sheetId}`);
        return;
      }
      
      // Get the most recent valid snapshot
      const latestSnapshot = await this.getLatestValidSnapshot(snapshots);
      
      if (!latestSnapshot) {
        console.error(`No valid recovery snapshot found for sheet ${sheetId}`);
        return;
      }
      
      // Restore data from snapshot
      await this.restoreFromSnapshot(sheetId, latestSnapshot);
      
      console.log(`Successfully recovered sheet ${sheetId} from snapshot ${latestSnapshot.id}`);
      
    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'recoverSheet',
        sheetId
      });
    }
  }

  /**
   * Get the latest valid snapshot
   */
  private async getLatestValidSnapshot(snapshots: RecoverySnapshot[]): Promise<RecoverySnapshot | null> {
    // Sort by timestamp (newest first)
    const sortedSnapshots = snapshots.sort((a, b) => b.timestamp - a.timestamp);
    
    for (const snapshot of sortedSnapshots) {
      const isValid = await this.validateSnapshot(snapshot);
      if (isValid) {
        return snapshot;
      }
    }
    
    return null;
  }

  /**
   * Validate snapshot integrity
   */
  private async validateSnapshot(snapshot: RecoverySnapshot): Promise<boolean> {
    try {
      if (!this.config.checksumValidation) {
        return true; // Skip validation if disabled
      }
      
      // Calculate checksum of current data
      const dataString = JSON.stringify(snapshot.data);
      const calculatedChecksum = await this.calculateChecksum(dataString);
      
      return calculatedChecksum === snapshot.checksum;
      
    } catch (error) {
      console.error('Snapshot validation failed:', error);
      return false;
    }
  }

  /**
   * Calculate checksum for data integrity
   */
  private async calculateChecksum(data: string): Promise<string> {
    const encoder = new TextEncoder();
    const dataBuffer = encoder.encode(data);
    const hashBuffer = await crypto.subtle.digest('SHA-256', dataBuffer);
    const hashArray = Array.from(new Uint8Array(hashBuffer));
    return hashArray.map(b => b.toString(16).padStart(2, '0')).join('');
  }

  /**
   * Restore data from snapshot
   */
  private async restoreFromSnapshot(sheetId: string, snapshot: RecoverySnapshot): Promise<void> {
    try {
      let data = snapshot.data;
      
      // Decompress if necessary
      if (snapshot.compressed) {
        data = await this.decompressData(data);
      }
      
      // Restore to backend
      await invoke('restore_sheet_data', {
        sheetId,
        data,
        version: snapshot.version
      });
      
      // Update memory cache
      memoryManager.clear(); // Clear old data
      
      console.log(`Restored sheet ${sheetId} from snapshot ${snapshot.id}`);
      
    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'restoreFromSnapshot',
        sheetId,
        snapshotId: snapshot.id
      });
    }
  }

  /**
   * Start autosave for a sheet
   */
  startAutosave(sheetId: string): void {
    // Clear existing timer
    this.stopAutosave(sheetId);
    
    // Start new timer
    const timerId = window.setInterval(() => {
      this.performAutosave(sheetId);
    }, this.config.autosaveInterval);
    
    this.autosaveTimers.set(sheetId, timerId);
    
    // Track open sheets
    this.updateOpenSheets(sheetId, true);
    
    console.log(`Autosave started for sheet ${sheetId} (interval: ${this.config.autosaveInterval}ms)`);
  }

  /**
   * Stop autosave for a sheet
   */
  stopAutosave(sheetId: string): void {
    const timerId = this.autosaveTimers.get(sheetId);
    if (timerId) {
      clearInterval(timerId);
      this.autosaveTimers.delete(sheetId);
    }
    
    // Update open sheets
    this.updateOpenSheets(sheetId, false);
  }

  /**
   * Update list of open sheets
   */
  private updateOpenSheets(sheetId: string, isOpen: boolean): void {
    const openSheets = this.getOpenSheets();
    
    if (isOpen) {
      if (!openSheets.includes(sheetId)) {
        openSheets.push(sheetId);
      }
    } else {
      const index = openSheets.indexOf(sheetId);
      if (index > -1) {
        openSheets.splice(index, 1);
      }
    }
    
    localStorage.setItem('nexus_sheets_open', JSON.stringify(openSheets));
  }

  /**
   * Perform autosave
   */
  private async performAutosave(sheetId: string): Promise<void> {
    try {
      // Get current sheet data
      const currentData = await invoke('get_sheet_data_full', { sheetId });
      const dataString = JSON.stringify(currentData);
      
      // Check if data has changed
      const lastData = this.lastSaveData.get(sheetId);
      if (this.config.incrementalBackup && lastData === dataString) {
        return; // No changes, skip save
      }
      
      // Create snapshot
      const snapshot = await this.createSnapshot(sheetId, currentData);
      
      // Save snapshot
      await this.saveSnapshot(sheetId, snapshot);
      
      // Update last save data
      this.lastSaveData.set(sheetId, dataString);
      
      console.log(`Autosave completed for sheet ${sheetId}`);
      
    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'performAutosave',
        sheetId
      });
    }
  }

  /**
   * Create recovery snapshot
   */
  private async createSnapshot(sheetId: string, data: any): Promise<RecoverySnapshot> {
    const dataString = JSON.stringify(data);
    let finalData = data;
    let compressed = false;
    
    // Compress if enabled and data is large
    if (this.config.compressionEnabled && dataString.length > 10000) {
      finalData = await this.compressData(data);
      compressed = true;
    }
    
    // Calculate checksum
    const checksum = this.config.checksumValidation 
      ? await this.calculateChecksum(dataString)
      : '';
    
    // Get version number
    const existingSnapshots = this.snapshots.get(sheetId) || [];
    const version = existingSnapshots.length > 0 
      ? Math.max(...existingSnapshots.map(s => s.version)) + 1 
      : 1;
    
    return {
      id: `${sheetId}-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`,
      timestamp: Date.now(),
      sheetId,
      data: finalData,
      checksum,
      version,
      compressed,
      size: dataString.length
    };
  }

  /**
   * Save snapshot to storage
   */
  private async saveSnapshot(sheetId: string, snapshot: RecoverySnapshot): Promise<void> {
    try {
      // Get existing snapshots
      let snapshots = this.snapshots.get(sheetId) || [];
      
      // Add new snapshot
      snapshots.push(snapshot);
      
      // Sort by timestamp
      snapshots.sort((a, b) => b.timestamp - a.timestamp);
      
      // Limit number of snapshots
      if (snapshots.length > this.config.maxSnapshots) {
        snapshots = snapshots.slice(0, this.config.maxSnapshots);
      }
      
      // Update in-memory storage
      this.snapshots.set(sheetId, snapshots);
      
      // Save to persistent storage
      await this.persistSnapshots(sheetId, snapshots);
      
    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'saveSnapshot',
        sheetId,
        snapshotId: snapshot.id
      });
    }
  }

  /**
   * Persist snapshots to disk
   */
  private async persistSnapshots(sheetId: string, snapshots: RecoverySnapshot[]): Promise<void> {
    try {
      await invoke('save_recovery_snapshots', {
        sheetId,
        snapshots
      });
    } catch (error) {
      // Fallback to localStorage if backend fails
      localStorage.setItem(`recovery_${sheetId}`, JSON.stringify(snapshots));
    }
  }

  /**
   * Load snapshots from storage
   */
  async loadSnapshots(sheetId: string): Promise<void> {
    try {
      // Try to load from backend first
      const snapshots = await invoke<RecoverySnapshot[]>('load_recovery_snapshots', { sheetId });
      this.snapshots.set(sheetId, snapshots);
    } catch {
      // Fallback to localStorage
      const stored = localStorage.getItem(`recovery_${sheetId}`);
      if (stored) {
        try {
          const snapshots = JSON.parse(stored);
          this.snapshots.set(sheetId, snapshots);
        } catch (error) {
          console.error('Failed to parse stored snapshots:', error);
        }
      }
    }
  }

  /**
   * Compress data
   */
  private async compressData(data: any): Promise<string> {
    // Simple compression using JSON + gzip simulation
    const jsonString = JSON.stringify(data);
    
    // In a real implementation, you'd use actual compression
    // For now, we'll just return the JSON string
    return jsonString;
  }

  /**
   * Decompress data
   */
  private async decompressData(compressedData: string): Promise<any> {
    // Simple decompression
    return JSON.parse(compressedData);
  }

  /**
   * Perform data integrity check
   */
  async checkDataIntegrity(sheetId: string): Promise<DataIntegrityCheck> {
    try {
      const data = await invoke('get_sheet_data_full', { sheetId });
      const errors: string[] = [];
      const warnings: string[] = [];
      const corruptedCells: Array<{ row: number; col: number; reason: string }> = [];
      
      // Check for invalid cell references
      for (const cell of data.cells || []) {
        if (cell.row < 0 || cell.col < 0) {
          corruptedCells.push({
            row: cell.row,
            col: cell.col,
            reason: 'Invalid coordinates'
          });
        }
        
        if (cell.formula && !this.isValidFormula(cell.formula)) {
          corruptedCells.push({
            row: cell.row,
            col: cell.col,
            reason: 'Invalid formula syntax'
          });
        }
      }
      
      // Check for circular references
      const circularRefs = await this.detectCircularReferences(data);
      if (circularRefs.length > 0) {
        warnings.push(`Circular references detected: ${circularRefs.join(', ')}`);
      }
      
      // Check data consistency
      if (!data.metadata || !data.metadata.version) {
        warnings.push('Missing metadata version');
      }
      
      const isValid = errors.length === 0 && corruptedCells.length === 0;
      const recoverable = corruptedCells.length < (data.cells?.length || 0) * 0.1; // Less than 10% corrupted
      
      return {
        isValid,
        errors,
        warnings,
        corruptedCells,
        recoverable
      };
      
    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'checkDataIntegrity',
        sheetId
      });
      
      return {
        isValid: false,
        errors: ['Failed to check data integrity'],
        warnings: [],
        corruptedCells: [],
        recoverable: false
      };
    }
  }

  /**
   * Validate formula syntax
   */
  private isValidFormula(formula: string): boolean {
    // Basic formula validation
    if (!formula.startsWith('=')) return false;
    
    // Check balanced parentheses
    let parenCount = 0;
    for (const char of formula) {
      if (char === '(') parenCount++;
      if (char === ')') parenCount--;
      if (parenCount < 0) return false;
    }
    
    return parenCount === 0;
  }

  /**
   * Detect circular references
   */
  private async detectCircularReferences(data: any): Promise<string[]> {
    // Simplified circular reference detection
    const circularRefs: string[] = [];
    
    // This would need a more sophisticated implementation
    // For now, return empty array
    
    return circularRefs;
  }

  /**
   * Setup periodic cleanup
   */
  private setupPeriodicCleanup(): void {
    // Clean up old snapshots every hour
    setInterval(() => {
      this.cleanupOldSnapshots();
    }, 3600000); // 1 hour
  }

  /**
   * Clean up old snapshots
   */
  private cleanupOldSnapshots(): void {
    const maxAge = 7 * 24 * 60 * 60 * 1000; // 7 days
    const now = Date.now();
    
    for (const [sheetId, snapshots] of this.snapshots.entries()) {
      const filteredSnapshots = snapshots.filter(
        snapshot => (now - snapshot.timestamp) < maxAge
      );
      
      if (filteredSnapshots.length !== snapshots.length) {
        this.snapshots.set(sheetId, filteredSnapshots);
        this.persistSnapshots(sheetId, filteredSnapshots);
        
        console.log(`Cleaned up ${snapshots.length - filteredSnapshots.length} old snapshots for sheet ${sheetId}`);
      }
    }
  }

  /**
   * Notify user of recovery completion
   */
  private notifyRecoveryComplete(sheetsRecovered: number): void {
    if (sheetsRecovered > 0) {
      console.log(`Data recovery completed: ${sheetsRecovered} sheet(s) recovered`);
      
      // Show user notification
      if ('Notification' in window) {
        new Notification('Nexus Sheets - Data Recovery', {
          body: `Successfully recovered ${sheetsRecovered} sheet(s) from previous session`,
          icon: '/icon.png'
        });
      }
    }
  }

  /**
   * Manual backup
   */
  async createManualBackup(sheetId: string, description?: string): Promise<string> {
    try {
      const data = await invoke('get_sheet_data_full', { sheetId });
      const snapshot = await this.createSnapshot(sheetId, data);
      
      // Add description if provided
      if (description) {
        (snapshot as any).description = description;
        (snapshot as any).manual = true;
      }
      
      await this.saveSnapshot(sheetId, snapshot);
      
      return snapshot.id;
      
    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'createManualBackup',
        sheetId
      });
      throw error;
    }
  }

  /**
   * Get recovery statistics
   */
  getStats(): {
    totalSnapshots: number;
    totalSheets: number;
    totalSize: number;
    oldestSnapshot: number;
    newestSnapshot: number;
  } {
    let totalSnapshots = 0;
    let totalSize = 0;
    let oldestSnapshot = Date.now();
    let newestSnapshot = 0;
    
    for (const snapshots of this.snapshots.values()) {
      totalSnapshots += snapshots.length;
      
      for (const snapshot of snapshots) {
        totalSize += snapshot.size;
        oldestSnapshot = Math.min(oldestSnapshot, snapshot.timestamp);
        newestSnapshot = Math.max(newestSnapshot, snapshot.timestamp);
      }
    }
    
    return {
      totalSnapshots,
      totalSheets: this.snapshots.size,
      totalSize,
      oldestSnapshot,
      newestSnapshot
    };
  }
}

// Global data recovery manager instance
export const dataRecoveryManager = new DataRecoveryManager();
