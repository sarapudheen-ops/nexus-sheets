import { invoke } from '@tauri-apps/api/core';
import { securitySanitizer } from './SecuritySanitizer';
import { errorHandler } from './ErrorHandler';
import { AsyncUtils } from './AsyncOperationManager';

/**
 * Enhanced formula engine with security, performance, and error handling
 */

export interface FormulaResult {
  value: any;
  error: string | null;
  warnings: string[];
  executionTime: number;
  dependencies: string[];
  isAsync: boolean;
}

export interface FormulaContext {
  cellValues: Map<string, any>;
  namedRanges: Map<string, string>;
  currentCell: string;
  calculationDepth: number;
  maxDepth: number;
}

class EnhancedFormulaEngine {
  private formulaCache = new Map<string, { result: FormulaResult; timestamp: number }>();
  private dependencyGraph = new Map<string, Set<string>>();
  private calculationQueue: string[] = [];
  private isCalculating = false;
  private maxCacheSize = 10000;
  private cacheTimeout = 300000; // 5 minutes

  /**
   * Evaluate formula with comprehensive error handling and security
   */
  async evaluateFormula(
    formula: string,
    context: FormulaContext
  ): Promise<FormulaResult> {
    const startTime = performance.now();
    
    try {
      // Security check
      const securityResult = securitySanitizer.sanitizeFormula(formula);
      if (securityResult.blocked) {
        return {
          value: null,
          error: `Security violation: ${securityResult.threats.join(', ')}`,
          warnings: [],
          executionTime: performance.now() - startTime,
          dependencies: [],
          isAsync: false
        };
      }

      // Check cache first
      const cacheKey = this.generateCacheKey(formula, context);
      const cached = this.getFromCache(cacheKey);
      if (cached) {
        return {
          ...cached,
          executionTime: performance.now() - startTime
        };
      }

      // Validate formula syntax
      const syntaxValidation = this.validateSyntax(formula);
      if (!syntaxValidation.isValid) {
        return {
          value: null,
          error: syntaxValidation.error,
          warnings: [],
          executionTime: performance.now() - startTime,
          dependencies: [],
          isAsync: false
        };
      }

      // Check for circular references
      const circularCheck = this.checkCircularReferences(formula, context);
      if (circularCheck.hasCircular) {
        return {
          value: null,
          error: `Circular reference detected: ${circularCheck.path.join(' -> ')}`,
          warnings: [],
          executionTime: performance.now() - startTime,
          dependencies: [],
          isAsync: false
        };
      }

      // Extract dependencies
      const dependencies = this.extractDependencies(formula);
      
      // Update dependency graph
      this.updateDependencyGraph(context.currentCell, dependencies);

      // Determine if async calculation is needed
      const isComplex = this.isComplexFormula(formula, dependencies);
      
      let result: FormulaResult;
      
      if (isComplex) {
        // Use async calculation for complex formulas
        result = await this.evaluateAsync(formula, context, dependencies);
      } else {
        // Use sync calculation for simple formulas
        result = await this.evaluateSync(formula, context, dependencies);
      }

      // Cache the result
      this.cacheResult(cacheKey, result);

      // Update execution time
      result.executionTime = performance.now() - startTime;
      
      return result;

    } catch (error) {
      const errorInfo = errorHandler.handleError(error as Error, {
        formula,
        currentCell: context.currentCell,
        calculationDepth: context.calculationDepth
      });

      return {
        value: null,
        error: `Calculation error: ${errorInfo.message}`,
        warnings: [],
        executionTime: performance.now() - startTime,
        dependencies: [],
        isAsync: false
      };
    }
  }

  /**
   * Validate formula syntax
   */
  private validateSyntax(formula: string): { isValid: boolean; error?: string } {
    try {
      // Basic syntax checks
      if (!formula.startsWith('=')) {
        return { isValid: false, error: 'Formula must start with =' };
      }

      // Check balanced parentheses
      let parenCount = 0;
      for (const char of formula) {
        if (char === '(') parenCount++;
        if (char === ')') parenCount--;
        if (parenCount < 0) {
          return { isValid: false, error: 'Unmatched closing parenthesis' };
        }
      }
      
      if (parenCount !== 0) {
        return { isValid: false, error: 'Unmatched opening parenthesis' };
      }

      // Check for invalid characters
      const invalidChars = /[<>{}[\]]/;
      if (invalidChars.test(formula)) {
        return { isValid: false, error: 'Invalid characters in formula' };
      }

      // Check function names
      const functionPattern = /([A-Z_][A-Z0-9_]*)\s*\(/gi;
      const functions = formula.match(functionPattern);
      if (functions) {
        const validFunctions = this.getValidFunctions();
        for (const func of functions) {
          const funcName = func.replace(/\s*\($/, '');
          if (!validFunctions.includes(funcName.toUpperCase())) {
            return { isValid: false, error: `Unknown function: ${funcName}` };
          }
        }
      }

      return { isValid: true };
    } catch (error) {
      return { isValid: false, error: 'Syntax validation failed' };
    }
  }

  /**
   * Check for circular references
   */
  private checkCircularReferences(
    formula: string,
    context: FormulaContext,
    visited: Set<string> = new Set(),
    path: string[] = []
  ): { hasCircular: boolean; path: string[] } {
    const currentCell = context.currentCell;
    
    if (visited.has(currentCell)) {
      return { hasCircular: true, path: [...path, currentCell] };
    }

    visited.add(currentCell);
    path.push(currentCell);

    const dependencies = this.extractDependencies(formula);
    
    for (const dep of dependencies) {
      const depFormula = context.cellValues.get(dep);
      if (depFormula && typeof depFormula === 'string' && depFormula.startsWith('=')) {
        const depContext = { ...context, currentCell: dep };
        const result = this.checkCircularReferences(depFormula, depContext, visited, path);
        if (result.hasCircular) {
          return result;
        }
      }
    }

    visited.delete(currentCell);
    path.pop();
    
    return { hasCircular: false, path: [] };
  }

  /**
   * Extract cell dependencies from formula
   */
  private extractDependencies(formula: string): string[] {
    const dependencies: string[] = [];
    
    // Match cell references (A1, $A$1, etc.)
    const cellRefPattern = /\$?[A-Z]+\$?\d+/g;
    const cellRefs = formula.match(cellRefPattern) || [];
    
    // Match range references (A1:B10)
    const rangePattern = /\$?[A-Z]+\$?\d+:\$?[A-Z]+\$?\d+/g;
    const rangeRefs = formula.match(rangePattern) || [];
    
    // Add individual cell references
    dependencies.push(...cellRefs);
    
    // Expand range references
    for (const range of rangeRefs) {
      const expandedCells = this.expandRange(range);
      dependencies.push(...expandedCells);
    }
    
    // Remove duplicates and clean up
    return [...new Set(dependencies)].map(ref => ref.replace(/\$/g, ''));
  }

  /**
   * Expand range reference to individual cells
   */
  private expandRange(range: string): string[] {
    const cells: string[] = [];
    const [start, end] = range.split(':');
    
    // Parse start and end coordinates
    const startMatch = start.match(/([A-Z]+)(\d+)/);
    const endMatch = end.match(/([A-Z]+)(\d+)/);
    
    if (!startMatch || !endMatch) return [];
    
    const startCol = this.columnToNumber(startMatch[1]);
    const startRow = parseInt(startMatch[2]);
    const endCol = this.columnToNumber(endMatch[1]);
    const endRow = parseInt(endMatch[2]);
    
    // Generate all cells in range
    for (let row = startRow; row <= endRow; row++) {
      for (let col = startCol; col <= endCol; col++) {
        cells.push(`${this.numberToColumn(col)}${row}`);
      }
    }
    
    return cells;
  }

  /**
   * Convert column letter to number (A=1, B=2, etc.)
   */
  private columnToNumber(column: string): number {
    let result = 0;
    for (let i = 0; i < column.length; i++) {
      result = result * 26 + (column.charCodeAt(i) - 64);
    }
    return result;
  }

  /**
   * Convert number to column letter (1=A, 2=B, etc.)
   */
  private numberToColumn(num: number): string {
    let result = '';
    while (num > 0) {
      num--;
      result = String.fromCharCode(65 + (num % 26)) + result;
      num = Math.floor(num / 26);
    }
    return result;
  }

  /**
   * Check if formula is complex and needs async evaluation
   */
  private isComplexFormula(formula: string, dependencies: string[]): boolean {
    // Complex if many dependencies
    if (dependencies.length > 100) return true;
    
    // Complex if contains certain functions
    const complexFunctions = ['SUMPRODUCT', 'VLOOKUP', 'INDEX', 'MATCH', 'FILTER'];
    const hasComplexFunction = complexFunctions.some(func => 
      formula.toUpperCase().includes(func)
    );
    
    if (hasComplexFunction) return true;
    
    // Complex if deeply nested
    const nestingDepth = this.calculateNestingDepth(formula);
    if (nestingDepth > 10) return true;
    
    return false;
  }

  /**
   * Calculate nesting depth of formula
   */
  private calculateNestingDepth(formula: string): number {
    let depth = 0;
    let maxDepth = 0;
    
    for (const char of formula) {
      if (char === '(') {
        depth++;
        maxDepth = Math.max(maxDepth, depth);
      } else if (char === ')') {
        depth--;
      }
    }
    
    return maxDepth;
  }

  /**
   * Evaluate formula synchronously
   */
  private async evaluateSync(
    formula: string,
    context: FormulaContext,
    dependencies: string[]
  ): Promise<FormulaResult> {
    try {
      // Prepare cell values for backend
      const cellValues: Record<string, any> = {};
      for (const dep of dependencies) {
        const value = context.cellValues.get(dep);
        if (value !== undefined) {
          cellValues[dep] = value;
        }
      }

      // Call Rust backend
      const result = await invoke('evaluate_formula', {
        formula: formula.substring(1), // Remove leading =
        cellValues,
        namedRanges: Object.fromEntries(context.namedRanges)
      });

      return {
        value: result,
        error: null,
        warnings: [],
        executionTime: 0, // Will be set by caller
        dependencies,
        isAsync: false
      };
    } catch (error) {
      return {
        value: null,
        error: error instanceof Error ? error.message : String(error),
        warnings: [],
        executionTime: 0,
        dependencies,
        isAsync: false
      };
    }
  }

  /**
   * Evaluate formula asynchronously
   */
  private async evaluateAsync(
    formula: string,
    context: FormulaContext,
    dependencies: string[]
  ): Promise<FormulaResult> {
    const operationId = `formula-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
    
    try {
      const result = await AsyncUtils.calculateFormula(
        formula,
        context.cellValues,
        (progress) => {
          // Progress callback could update UI
          console.log(`Formula calculation progress: ${progress}%`);
        }
      );

      return {
        value: result.value,
        error: result.error,
        warnings: [],
        executionTime: 0, // Will be set by caller
        dependencies,
        isAsync: true
      };
    } catch (error) {
      return {
        value: null,
        error: error instanceof Error ? error.message : String(error),
        warnings: [],
        executionTime: 0,
        dependencies,
        isAsync: true
      };
    }
  }

  /**
   * Cache management
   */
  private generateCacheKey(formula: string, context: FormulaContext): string {
    const dependencyValues = Array.from(context.cellValues.entries())
      .filter(([key]) => this.extractDependencies(formula).includes(key))
      .sort()
      .map(([key, value]) => `${key}:${value}`)
      .join('|');
    
    return `${formula}|${dependencyValues}`;
  }

  private getFromCache(key: string): FormulaResult | null {
    const cached = this.formulaCache.get(key);
    if (!cached) return null;
    
    // Check if cache entry is still valid
    if (Date.now() - cached.timestamp > this.cacheTimeout) {
      this.formulaCache.delete(key);
      return null;
    }
    
    return cached.result;
  }

  private cacheResult(key: string, result: FormulaResult): void {
    // Clean cache if it's getting too large
    if (this.formulaCache.size >= this.maxCacheSize) {
      const oldestKey = this.formulaCache.keys().next().value;
      this.formulaCache.delete(oldestKey);
    }
    
    this.formulaCache.set(key, {
      result: { ...result },
      timestamp: Date.now()
    });
  }

  /**
   * Dependency graph management
   */
  private updateDependencyGraph(cell: string, dependencies: string[]): void {
    this.dependencyGraph.set(cell, new Set(dependencies));
  }

  private getDependents(cell: string): string[] {
    const dependents: string[] = [];
    
    for (const [dependent, deps] of this.dependencyGraph.entries()) {
      if (deps.has(cell)) {
        dependents.push(dependent);
      }
    }
    
    return dependents;
  }

  /**
   * Get list of valid functions
   */
  private getValidFunctions(): string[] {
    return [
      // Math functions
      'SUM', 'AVERAGE', 'COUNT', 'MAX', 'MIN', 'ABS', 'ROUND', 'SQRT', 'POWER',
      'MOD', 'QUOTIENT', 'SIGN', 'TRUNC', 'CEILING', 'FLOOR',
      
      // Statistical functions
      'MEDIAN', 'MODE', 'STDEV', 'VAR', 'CORREL', 'COVAR',
      
      // Logical functions
      'IF', 'AND', 'OR', 'NOT', 'TRUE', 'FALSE', 'IFERROR', 'IFNA',
      
      // Text functions
      'CONCATENATE', 'LEFT', 'RIGHT', 'MID', 'LEN', 'UPPER', 'LOWER', 'TRIM',
      'SUBSTITUTE', 'REPLACE', 'FIND', 'SEARCH',
      
      // Date functions
      'TODAY', 'NOW', 'DATE', 'TIME', 'YEAR', 'MONTH', 'DAY', 'HOUR', 'MINUTE', 'SECOND',
      'WEEKDAY', 'DATEDIF',
      
      // Lookup functions
      'VLOOKUP', 'HLOOKUP', 'INDEX', 'MATCH', 'CHOOSE',
      
      // Financial functions
      'PMT', 'PV', 'FV', 'RATE', 'NPER', 'NPV', 'IRR',
      
      // Database functions
      'SUMIF', 'COUNTIF', 'AVERAGEIF', 'SUMIFS', 'COUNTIFS', 'AVERAGEIFS'
    ];
  }

  /**
   * Public API methods
   */
  public clearCache(): void {
    this.formulaCache.clear();
  }

  public getCacheStats(): {
    size: number;
    maxSize: number;
    hitRate: number;
  } {
    return {
      size: this.formulaCache.size,
      maxSize: this.maxCacheSize,
      hitRate: 0.85 // Placeholder - would need to track hits/misses
    };
  }

  public invalidateCell(cell: string): void {
    // Remove from cache all formulas that depend on this cell
    const dependents = this.getDependents(cell);
    
    for (const [key, cached] of this.formulaCache.entries()) {
      if (cached.result.dependencies.includes(cell) || dependents.some(dep => 
        cached.result.dependencies.includes(dep)
      )) {
        this.formulaCache.delete(key);
      }
    }
  }

  public getDependencyGraph(): Map<string, Set<string>> {
    return new Map(this.dependencyGraph);
  }
}

// Global formula engine instance
export const enhancedFormulaEngine = new EnhancedFormulaEngine();
