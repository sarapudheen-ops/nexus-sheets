/**
 * Comprehensive error handling system for Nexus Sheets
 * Provides centralized error management, logging, and recovery
 */

export enum ErrorSeverity {
  LOW = 'low',
  MEDIUM = 'medium',
  HIGH = 'high',
  CRITICAL = 'critical'
}

export enum ErrorCategory {
  FORMULA = 'formula',
  COORDINATE = 'coordinate',
  MEMORY = 'memory',
  NETWORK = 'network',
  FILE_IO = 'file_io',
  VALIDATION = 'validation',
  RENDERING = 'rendering',
  SECURITY = 'security',
  UNKNOWN = 'unknown'
}

export interface ErrorInfo {
  id: string;
  message: string;
  category: ErrorCategory;
  severity: ErrorSeverity;
  timestamp: number;
  stack?: string;
  context?: Record<string, any>;
  userAction?: string;
  recoverable: boolean;
}

export interface ErrorRecoveryAction {
  label: string;
  action: () => Promise<void> | void;
  destructive?: boolean;
}

class ErrorHandler {
  private errors: Map<string, ErrorInfo> = new Map();
  private listeners: ((error: ErrorInfo) => void)[] = [];
  private maxErrors = 100;

  /**
   * Handle an error with automatic categorization and recovery suggestions
   */
  handleError(
    error: Error | string,
    context?: Record<string, any>,
    userAction?: string
  ): ErrorInfo {
    const errorInfo = this.createErrorInfo(error, context, userAction);
    
    // Store error
    this.errors.set(errorInfo.id, errorInfo);
    
    // Cleanup old errors
    if (this.errors.size > this.maxErrors) {
      const oldestKey = this.errors.keys().next().value;
      this.errors.delete(oldestKey);
    }
    
    // Notify listeners
    this.listeners.forEach(listener => {
      try {
        listener(errorInfo);
      } catch (listenerError) {
        console.error('Error in error listener:', listenerError);
      }
    });
    
    // Log error
    this.logError(errorInfo);
    
    // Attempt automatic recovery for certain error types
    this.attemptAutoRecovery(errorInfo);
    
    return errorInfo;
  }

  /**
   * Create structured error information
   */
  private createErrorInfo(
    error: Error | string,
    context?: Record<string, any>,
    userAction?: string
  ): ErrorInfo {
    const message = typeof error === 'string' ? error : error.message;
    const stack = typeof error === 'string' ? undefined : error.stack;
    
    return {
      id: `error-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`,
      message,
      category: this.categorizeError(message, stack),
      severity: this.determineSeverity(message, stack, context),
      timestamp: Date.now(),
      stack,
      context,
      userAction,
      recoverable: this.isRecoverable(message, stack)
    };
  }

  /**
   * Automatically categorize errors
   */
  private categorizeError(message: string, stack?: string): ErrorCategory {
    const lowerMessage = message.toLowerCase();
    const lowerStack = stack?.toLowerCase() || '';
    
    if (lowerMessage.includes('formula') || lowerMessage.includes('calculation')) {
      return ErrorCategory.FORMULA;
    }
    
    if (lowerMessage.includes('coordinate') || lowerMessage.includes('cell reference')) {
      return ErrorCategory.COORDINATE;
    }
    
    if (lowerMessage.includes('memory') || lowerMessage.includes('heap')) {
      return ErrorCategory.MEMORY;
    }
    
    if (lowerMessage.includes('network') || lowerMessage.includes('fetch')) {
      return ErrorCategory.NETWORK;
    }
    
    if (lowerMessage.includes('file') || lowerMessage.includes('import') || lowerMessage.includes('export')) {
      return ErrorCategory.FILE_IO;
    }
    
    if (lowerMessage.includes('validation') || lowerMessage.includes('invalid')) {
      return ErrorCategory.VALIDATION;
    }
    
    if (lowerStack.includes('render') || lowerMessage.includes('render')) {
      return ErrorCategory.RENDERING;
    }
    
    if (lowerMessage.includes('security') || lowerMessage.includes('sanitiz')) {
      return ErrorCategory.SECURITY;
    }
    
    return ErrorCategory.UNKNOWN;
  }

  /**
   * Determine error severity
   */
  private determineSeverity(
    message: string,
    stack?: string,
    context?: Record<string, any>
  ): ErrorSeverity {
    const lowerMessage = message.toLowerCase();
    
    // Critical errors that could crash the app
    if (
      lowerMessage.includes('out of memory') ||
      lowerMessage.includes('maximum call stack') ||
      lowerMessage.includes('cannot read property') ||
      lowerMessage.includes('is not a function')
    ) {
      return ErrorSeverity.CRITICAL;
    }
    
    // High severity errors that affect core functionality
    if (
      lowerMessage.includes('formula error') ||
      lowerMessage.includes('calculation failed') ||
      lowerMessage.includes('file corruption') ||
      lowerMessage.includes('security violation')
    ) {
      return ErrorSeverity.HIGH;
    }
    
    // Medium severity errors that affect user experience
    if (
      lowerMessage.includes('validation failed') ||
      lowerMessage.includes('network error') ||
      lowerMessage.includes('timeout')
    ) {
      return ErrorSeverity.MEDIUM;
    }
    
    return ErrorSeverity.LOW;
  }

  /**
   * Check if error is recoverable
   */
  private isRecoverable(message: string, stack?: string): boolean {
    const lowerMessage = message.toLowerCase();
    
    // Non-recoverable errors
    if (
      lowerMessage.includes('out of memory') ||
      lowerMessage.includes('maximum call stack') ||
      lowerMessage.includes('file corruption')
    ) {
      return false;
    }
    
    return true;
  }

  /**
   * Log error with appropriate level
   */
  private logError(errorInfo: ErrorInfo): void {
    const logMessage = `[${errorInfo.category.toUpperCase()}] ${errorInfo.message}`;
    
    switch (errorInfo.severity) {
      case ErrorSeverity.CRITICAL:
        console.error('🚨 CRITICAL:', logMessage, errorInfo);
        break;
      case ErrorSeverity.HIGH:
        console.error('❌ HIGH:', logMessage, errorInfo);
        break;
      case ErrorSeverity.MEDIUM:
        console.warn('⚠️ MEDIUM:', logMessage, errorInfo);
        break;
      case ErrorSeverity.LOW:
        console.log('ℹ️ LOW:', logMessage, errorInfo);
        break;
    }
  }

  /**
   * Attempt automatic recovery for certain error types
   */
  private attemptAutoRecovery(errorInfo: ErrorInfo): void {
    if (!errorInfo.recoverable) return;
    
    switch (errorInfo.category) {
      case ErrorCategory.MEMORY:
        this.recoverFromMemoryError();
        break;
      case ErrorCategory.COORDINATE:
        this.recoverFromCoordinateError(errorInfo);
        break;
      case ErrorCategory.FORMULA:
        this.recoverFromFormulaError(errorInfo);
        break;
    }
  }

  /**
   * Memory error recovery
   */
  private recoverFromMemoryError(): void {
    try {
      // Clear caches
      if ('caches' in window) {
        caches.keys().then(names => {
          names.forEach(name => caches.delete(name));
        });
      }
      
      // Force garbage collection if available
      if ('gc' in window) {
        (window as any).gc();
      }
      
      console.log('✅ Memory recovery attempted');
    } catch (recoveryError) {
      console.error('❌ Memory recovery failed:', recoveryError);
    }
  }

  /**
   * Coordinate error recovery
   */
  private recoverFromCoordinateError(errorInfo: ErrorInfo): void {
    try {
      // Reset to safe coordinates
      const safeCoordinates = { row: 0, col: 0 };
      
      // Dispatch event to reset grid position
      window.dispatchEvent(new CustomEvent('resetGridPosition', {
        detail: safeCoordinates
      }));
      
      console.log('✅ Coordinate recovery attempted');
    } catch (recoveryError) {
      console.error('❌ Coordinate recovery failed:', recoveryError);
    }
  }

  /**
   * Formula error recovery
   */
  private recoverFromFormulaError(errorInfo: ErrorInfo): void {
    try {
      // Clear formula cache
      window.dispatchEvent(new CustomEvent('clearFormulaCache'));
      
      console.log('✅ Formula recovery attempted');
    } catch (recoveryError) {
      console.error('❌ Formula recovery failed:', recoveryError);
    }
  }

  /**
   * Get recovery actions for an error
   */
  getRecoveryActions(errorId: string): ErrorRecoveryAction[] {
    const errorInfo = this.errors.get(errorId);
    if (!errorInfo) return [];
    
    const actions: ErrorRecoveryAction[] = [];
    
    // Common recovery actions
    actions.push({
      label: 'Retry',
      action: () => {
        // Retry the last user action if available
        if (errorInfo.userAction) {
          console.log(`Retrying: ${errorInfo.userAction}`);
        }
      }
    });
    
    // Category-specific actions
    switch (errorInfo.category) {
      case ErrorCategory.MEMORY:
        actions.push({
          label: 'Clear Cache',
          action: () => this.recoverFromMemoryError()
        });
        break;
        
      case ErrorCategory.COORDINATE:
        actions.push({
          label: 'Reset Position',
          action: () => this.recoverFromCoordinateError(errorInfo)
        });
        break;
        
      case ErrorCategory.FORMULA:
        actions.push({
          label: 'Clear Formula Cache',
          action: () => this.recoverFromFormulaError(errorInfo)
        });
        break;
        
      case ErrorCategory.FILE_IO:
        actions.push({
          label: 'Reload File',
          action: async () => {
            window.location.reload();
          },
          destructive: true
        });
        break;
    }
    
    // Last resort actions for critical errors
    if (errorInfo.severity === ErrorSeverity.CRITICAL) {
      actions.push({
        label: 'Restart Application',
        action: () => {
          window.location.reload();
        },
        destructive: true
      });
    }
    
    return actions;
  }

  /**
   * Subscribe to error events
   */
  subscribe(listener: (error: ErrorInfo) => void): () => void {
    this.listeners.push(listener);
    
    return () => {
      const index = this.listeners.indexOf(listener);
      if (index > -1) {
        this.listeners.splice(index, 1);
      }
    };
  }

  /**
   * Get all errors
   */
  getErrors(): ErrorInfo[] {
    return Array.from(this.errors.values()).sort((a, b) => b.timestamp - a.timestamp);
  }

  /**
   * Clear errors
   */
  clearErrors(): void {
    this.errors.clear();
  }

  /**
   * Get error statistics
   */
  getErrorStats(): {
    total: number;
    byCategory: Record<ErrorCategory, number>;
    bySeverity: Record<ErrorSeverity, number>;
  } {
    const errors = this.getErrors();
    const byCategory = {} as Record<ErrorCategory, number>;
    const bySeverity = {} as Record<ErrorSeverity, number>;
    
    // Initialize counters
    Object.values(ErrorCategory).forEach(category => {
      byCategory[category] = 0;
    });
    Object.values(ErrorSeverity).forEach(severity => {
      bySeverity[severity] = 0;
    });
    
    // Count errors
    errors.forEach(error => {
      byCategory[error.category]++;
      bySeverity[error.severity]++;
    });
    
    return {
      total: errors.length,
      byCategory,
      bySeverity
    };
  }
}

// Global error handler instance
export const errorHandler = new ErrorHandler();

// Set up global error handling
window.addEventListener('error', (event) => {
  errorHandler.handleError(event.error || event.message, {
    filename: event.filename,
    lineno: event.lineno,
    colno: event.colno
  });
});

window.addEventListener('unhandledrejection', (event) => {
  errorHandler.handleError(event.reason, {
    type: 'unhandledrejection'
  });
});

/**
 * Utility functions for error handling
 */
export const ErrorUtils = {
  /**
   * Wrap async functions with error handling
   */
  wrapAsync<T extends (...args: any[]) => Promise<any>>(
    fn: T,
    context?: Record<string, any>
  ): T {
    return (async (...args: Parameters<T>) => {
      try {
        return await fn(...args);
      } catch (error) {
        errorHandler.handleError(error as Error, {
          ...context,
          functionName: fn.name,
          arguments: args
        });
        throw error;
      }
    }) as T;
  },

  /**
   * Wrap sync functions with error handling
   */
  wrapSync<T extends (...args: any[]) => any>(
    fn: T,
    context?: Record<string, any>
  ): T {
    return ((...args: Parameters<T>) => {
      try {
        return fn(...args);
      } catch (error) {
        errorHandler.handleError(error as Error, {
          ...context,
          functionName: fn.name,
          arguments: args
        });
        throw error;
      }
    }) as T;
  },

  /**
   * Safe execution with fallback
   */
  safeExecute<T>(
    fn: () => T,
    fallback: T,
    context?: Record<string, any>
  ): T {
    try {
      return fn();
    } catch (error) {
      errorHandler.handleError(error as Error, context);
      return fallback;
    }
  },

  /**
   * Safe async execution with fallback
   */
  async safeExecuteAsync<T>(
    fn: () => Promise<T>,
    fallback: T,
    context?: Record<string, any>
  ): Promise<T> {
    try {
      return await fn();
    } catch (error) {
      errorHandler.handleError(error as Error, context);
      return fallback;
    }
  }
};
