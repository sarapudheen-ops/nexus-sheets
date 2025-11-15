import { enhancedFormulaEngine, FormulaResult, FormulaContext } from './EnhancedFormulaEngine';
import { AsyncUtils } from './AsyncOperationManager';
import { errorHandler } from './ErrorHandler';

/**
 * Advanced formula engine for complex scenarios
 * Handles array formulas, dynamic arrays, external data, and volatile functions
 */

export interface ArrayFormulaResult {
  values: any[][];
  dimensions: { rows: number; cols: number };
  spilled: boolean;
  spillRange?: { startRow: number; startCol: number; endRow: number; endCol: number };
}

export interface VolatileFunction {
  name: string;
  lastCalculated: number;
  recalcInterval: number; // milliseconds
  dependencies: string[];
}

export interface ExternalDataSource {
  id: string;
  type: 'api' | 'database' | 'file';
  url?: string;
  connectionString?: string;
  filePath?: string;
  lastUpdated: number;
  updateInterval: number;
  cached: boolean;
  data?: any;
}

class AdvancedFormulaEngine {
  private volatileFunctions = new Map<string, VolatileFunction>();
  private externalDataSources = new Map<string, ExternalDataSource>();
  private arrayFormulas = new Map<string, ArrayFormulaResult>();
  private dynamicArrays = new Map<string, ArrayFormulaResult>();
  private recalcQueue: string[] = [];
  private isRecalculating = false;

  constructor() {
    this.setupVolatileFunctions();
    this.startRecalculationTimer();
  }

  /**
   * Setup built-in volatile functions
   */
  private setupVolatileFunctions(): void {
    // NOW() function - recalculates every minute
    this.volatileFunctions.set('NOW', {
      name: 'NOW',
      lastCalculated: 0,
      recalcInterval: 60000, // 1 minute
      dependencies: []
    });

    // TODAY() function - recalculates every hour
    this.volatileFunctions.set('TODAY', {
      name: 'TODAY',
      lastCalculated: 0,
      recalcInterval: 3600000, // 1 hour
      dependencies: []
    });

    // RAND() function - recalculates on every calculation
    this.volatileFunctions.set('RAND', {
      name: 'RAND',
      lastCalculated: 0,
      recalcInterval: 0, // Always recalculate
      dependencies: []
    });

    // RANDBETWEEN() function - recalculates on every calculation
    this.volatileFunctions.set('RANDBETWEEN', {
      name: 'RANDBETWEEN',
      lastCalculated: 0,
      recalcInterval: 0, // Always recalculate
      dependencies: []
    });
  }

  /**
   * Start automatic recalculation timer for volatile functions
   */
  private startRecalculationTimer(): void {
    setInterval(() => {
      this.checkVolatileFunctions();
    }, 10000); // Check every 10 seconds
  }

  /**
   * Check if volatile functions need recalculation
   */
  private checkVolatileFunctions(): void {
    const now = Date.now();
    
    for (const [cellRef, volatileFunc] of this.volatileFunctions.entries()) {
      if (volatileFunc.recalcInterval === 0 || 
          (now - volatileFunc.lastCalculated) >= volatileFunc.recalcInterval) {
        this.queueRecalculation(cellRef);
      }
    }
  }

  /**
   * Queue cell for recalculation
   */
  private queueRecalculation(cellRef: string): void {
    if (!this.recalcQueue.includes(cellRef)) {
      this.recalcQueue.push(cellRef);
    }
    
    if (!this.isRecalculating) {
      this.processRecalcQueue();
    }
  }

  /**
   * Process recalculation queue
   */
  private async processRecalcQueue(): Promise<void> {
    if (this.isRecalculating || this.recalcQueue.length === 0) {
      return;
    }

    this.isRecalculating = true;

    try {
      while (this.recalcQueue.length > 0) {
        const cellRef = this.recalcQueue.shift()!;
        await this.recalculateCell(cellRef);
      }
    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'processRecalcQueue'
      });
    } finally {
      this.isRecalculating = false;
    }
  }

  /**
   * Recalculate a specific cell
   */
  private async recalculateCell(cellRef: string): Promise<void> {
    try {
      // Get cell formula and context
      // This would need to be integrated with the main data store
      const formula = ''; // Get from data store
      const context: FormulaContext = {
        cellValues: new Map(),
        namedRanges: new Map(),
        currentCell: cellRef,
        calculationDepth: 0,
        maxDepth: 100
      };

      // Evaluate formula
      const result = await enhancedFormulaEngine.evaluateFormula(formula, context);
      
      // Update volatile function timestamp
      const volatileFunc = this.volatileFunctions.get(cellRef);
      if (volatileFunc) {
        volatileFunc.lastCalculated = Date.now();
      }

      // Notify dependent cells
      this.notifyDependentCells(cellRef);

    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'recalculateCell',
        cellRef
      });
    }
  }

  /**
   * Notify dependent cells of changes
   */
  private notifyDependentCells(cellRef: string): void {
    // Get dependency graph from enhanced formula engine
    const dependencyGraph = enhancedFormulaEngine.getDependencyGraph();
    
    for (const [dependent, dependencies] of dependencyGraph.entries()) {
      if (dependencies.has(cellRef)) {
        this.queueRecalculation(dependent);
      }
    }
  }

  /**
   * Evaluate array formula
   */
  async evaluateArrayFormula(
    formula: string,
    range: { startRow: number; startCol: number; endRow: number; endCol: number },
    context: FormulaContext
  ): Promise<ArrayFormulaResult> {
    try {
      // Parse array formula
      const arrayFormula = this.parseArrayFormula(formula);
      
      // Calculate dimensions
      const rows = range.endRow - range.startRow + 1;
      const cols = range.endCol - range.startCol + 1;
      
      // Evaluate formula for each cell in the array
      const values: any[][] = [];
      
      for (let row = 0; row < rows; row++) {
        values[row] = [];
        for (let col = 0; col < cols; col++) {
          const cellContext = {
            ...context,
            currentCell: `${range.startRow + row}-${range.startCol + col}`
          };
          
          const result = await enhancedFormulaEngine.evaluateFormula(
            arrayFormula,
            cellContext
          );
          
          values[row][col] = result.value;
        }
      }
      
      const arrayResult: ArrayFormulaResult = {
        values,
        dimensions: { rows, cols },
        spilled: false
      };
      
      // Cache result
      const rangeKey = `${range.startRow}:${range.startCol}:${range.endRow}:${range.endCol}`;
      this.arrayFormulas.set(rangeKey, arrayResult);
      
      return arrayResult;

    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'evaluateArrayFormula',
        formula,
        range
      });
      
      return {
        values: [['#ERROR!']],
        dimensions: { rows: 1, cols: 1 },
        spilled: false
      };
    }
  }

  /**
   * Parse array formula syntax
   */
  private parseArrayFormula(formula: string): string {
    // Remove array formula braces if present
    if (formula.startsWith('{') && formula.endsWith('}')) {
      return formula.slice(1, -1);
    }
    return formula;
  }

  /**
   * Evaluate dynamic array formula (spills automatically)
   */
  async evaluateDynamicArray(
    formula: string,
    startCell: { row: number; col: number },
    context: FormulaContext
  ): Promise<ArrayFormulaResult> {
    try {
      // Evaluate the formula to determine output size
      const result = await this.evaluateDynamicArraySize(formula, context);
      
      if (!result.isArray) {
        // Single value result
        return {
          values: [[result.value]],
          dimensions: { rows: 1, cols: 1 },
          spilled: false
        };
      }
      
      // Calculate spill range
      const spillRange = {
        startRow: startCell.row,
        startCol: startCell.col,
        endRow: startCell.row + result.dimensions.rows - 1,
        endCol: startCell.col + result.dimensions.cols - 1
      };
      
      // Check for spill conflicts
      const hasConflict = await this.checkSpillConflict(spillRange, context);
      
      if (hasConflict) {
        return {
          values: [['#SPILL!']],
          dimensions: { rows: 1, cols: 1 },
          spilled: false
        };
      }
      
      // Evaluate array values
      const values = await this.calculateDynamicArrayValues(formula, result.dimensions, context);
      
      const arrayResult: ArrayFormulaResult = {
        values,
        dimensions: result.dimensions,
        spilled: true,
        spillRange
      };
      
      // Cache result
      const cellKey = `${startCell.row}-${startCell.col}`;
      this.dynamicArrays.set(cellKey, arrayResult);
      
      return arrayResult;

    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'evaluateDynamicArray',
        formula,
        startCell
      });
      
      return {
        values: [['#ERROR!']],
        dimensions: { rows: 1, cols: 1 },
        spilled: false
      };
    }
  }

  /**
   * Evaluate dynamic array size
   */
  private async evaluateDynamicArraySize(
    formula: string,
    context: FormulaContext
  ): Promise<{ isArray: boolean; dimensions: { rows: number; cols: number }; value?: any }> {
    // This is a simplified implementation
    // In reality, you'd need to partially evaluate the formula to determine output size
    
    if (formula.includes('FILTER(') || formula.includes('SORT(') || formula.includes('UNIQUE(')) {
      // These functions can return variable-sized arrays
      return {
        isArray: true,
        dimensions: { rows: 10, cols: 1 } // Placeholder - would need actual calculation
      };
    }
    
    // Single value
    const result = await enhancedFormulaEngine.evaluateFormula(formula, context);
    return {
      isArray: false,
      dimensions: { rows: 1, cols: 1 },
      value: result.value
    };
  }

  /**
   * Check for spill conflicts
   */
  private async checkSpillConflict(
    spillRange: { startRow: number; startCol: number; endRow: number; endCol: number },
    context: FormulaContext
  ): Promise<boolean> {
    // Check if any cells in the spill range contain data
    for (let row = spillRange.startRow; row <= spillRange.endRow; row++) {
      for (let col = spillRange.startCol; col <= spillRange.endCol; col++) {
        // Skip the formula cell itself
        if (row === spillRange.startRow && col === spillRange.startCol) {
          continue;
        }
        
        const cellKey = `${row}-${col}`;
        const cellValue = context.cellValues.get(cellKey);
        
        if (cellValue !== undefined && cellValue !== '') {
          return true; // Conflict found
        }
      }
    }
    
    return false; // No conflict
  }

  /**
   * Calculate dynamic array values
   */
  private async calculateDynamicArrayValues(
    formula: string,
    dimensions: { rows: number; cols: number },
    context: FormulaContext
  ): Promise<any[][]> {
    const values: any[][] = [];
    
    // This is a simplified implementation
    // In reality, you'd need to evaluate the formula and extract array results
    
    for (let row = 0; row < dimensions.rows; row++) {
      values[row] = [];
      for (let col = 0; col < dimensions.cols; col++) {
        // Placeholder calculation
        values[row][col] = `Result ${row},${col}`;
      }
    }
    
    return values;
  }

  /**
   * Register external data source
   */
  registerExternalDataSource(source: ExternalDataSource): void {
    this.externalDataSources.set(source.id, source);
    
    // Start automatic updates if interval is set
    if (source.updateInterval > 0) {
      setInterval(() => {
        this.updateExternalDataSource(source.id);
      }, source.updateInterval);
    }
  }

  /**
   * Update external data source
   */
  private async updateExternalDataSource(sourceId: string): Promise<void> {
    const source = this.externalDataSources.get(sourceId);
    if (!source) return;

    try {
      let newData: any;
      
      switch (source.type) {
        case 'api':
          newData = await this.fetchApiData(source.url!);
          break;
        case 'database':
          newData = await this.fetchDatabaseData(source.connectionString!);
          break;
        case 'file':
          newData = await this.fetchFileData(source.filePath!);
          break;
      }
      
      // Update source data
      source.data = newData;
      source.lastUpdated = Date.now();
      
      // Notify dependent formulas
      this.notifyExternalDataChange(sourceId);

    } catch (error) {
      errorHandler.handleError(error as Error, {
        operation: 'updateExternalDataSource',
        sourceId
      });
    }
  }

  /**
   * Fetch API data
   */
  private async fetchApiData(url: string): Promise<any> {
    const response = await fetch(url);
    if (!response.ok) {
      throw new Error(`API request failed: ${response.statusText}`);
    }
    return response.json();
  }

  /**
   * Fetch database data (placeholder)
   */
  private async fetchDatabaseData(connectionString: string): Promise<any> {
    // This would require a database driver
    throw new Error('Database connections not implemented');
  }

  /**
   * Fetch file data (placeholder)
   */
  private async fetchFileData(filePath: string): Promise<any> {
    // This would require file system access
    throw new Error('File data sources not implemented');
  }

  /**
   * Notify formulas that depend on external data
   */
  private notifyExternalDataChange(sourceId: string): void {
    // Find all formulas that reference this data source
    // This would need integration with the main formula tracking system
    console.log(`External data source ${sourceId} updated`);
  }

  /**
   * Get array formula result
   */
  getArrayFormula(rangeKey: string): ArrayFormulaResult | undefined {
    return this.arrayFormulas.get(rangeKey);
  }

  /**
   * Get dynamic array result
   */
  getDynamicArray(cellKey: string): ArrayFormulaResult | undefined {
    return this.dynamicArrays.get(cellKey);
  }

  /**
   * Clear all caches
   */
  clearCaches(): void {
    this.arrayFormulas.clear();
    this.dynamicArrays.clear();
    this.recalcQueue.length = 0;
  }

  /**
   * Get engine statistics
   */
  getStats(): {
    volatileFunctions: number;
    externalDataSources: number;
    arrayFormulas: number;
    dynamicArrays: number;
    recalcQueueSize: number;
  } {
    return {
      volatileFunctions: this.volatileFunctions.size,
      externalDataSources: this.externalDataSources.size,
      arrayFormulas: this.arrayFormulas.size,
      dynamicArrays: this.dynamicArrays.size,
      recalcQueueSize: this.recalcQueue.length
    };
  }
}

// Global advanced formula engine instance
export const advancedFormulaEngine = new AdvancedFormulaEngine();
