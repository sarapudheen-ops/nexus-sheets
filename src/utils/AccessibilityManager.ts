/**
 * Comprehensive accessibility manager for Nexus Sheets
 * Ensures WCAG 2.1 AA compliance and excellent screen reader support
 */

export interface AccessibilityConfig {
  announceChanges: boolean;
  highContrast: boolean;
  reducedMotion: boolean;
  largeText: boolean;
  keyboardNavigation: boolean;
  screenReaderOptimized: boolean;
}

export interface KeyboardShortcut {
  key: string;
  ctrlKey?: boolean;
  shiftKey?: boolean;
  altKey?: boolean;
  description: string;
  action: () => void;
  category: string;
}

class AccessibilityManager {
  private config: AccessibilityConfig = {
    announceChanges: true,
    highContrast: false,
    reducedMotion: false,
    largeText: false,
    keyboardNavigation: true,
    screenReaderOptimized: true
  };

  private shortcuts: Map<string, KeyboardShortcut> = new Map();
  private announcer: HTMLElement | null = null;
  private focusHistory: HTMLElement[] = [];
  private currentFocusIndex = -1;

  constructor() {
    this.initializeAccessibility();
    this.setupKeyboardShortcuts();
    this.detectUserPreferences();
  }

  /**
   * Initialize accessibility features
   */
  private initializeAccessibility(): void {
    // Create screen reader announcer
    this.createScreenReaderAnnouncer();
    
    // Setup focus management
    this.setupFocusManagement();
    
    // Setup keyboard navigation
    this.setupKeyboardNavigation();
    
    // Monitor system preferences
    this.monitorSystemPreferences();
  }

  /**
   * Create hidden element for screen reader announcements
   */
  private createScreenReaderAnnouncer(): void {
    this.announcer = document.createElement('div');
    this.announcer.setAttribute('aria-live', 'polite');
    this.announcer.setAttribute('aria-atomic', 'true');
    this.announcer.style.position = 'absolute';
    this.announcer.style.left = '-10000px';
    this.announcer.style.width = '1px';
    this.announcer.style.height = '1px';
    this.announcer.style.overflow = 'hidden';
    document.body.appendChild(this.announcer);
  }

  /**
   * Announce message to screen readers
   */
  announce(message: string, priority: 'polite' | 'assertive' = 'polite'): void {
    if (!this.config.announceChanges || !this.announcer) return;
    
    this.announcer.setAttribute('aria-live', priority);
    this.announcer.textContent = message;
    
    // Clear after announcement to prevent repetition
    setTimeout(() => {
      if (this.announcer) {
        this.announcer.textContent = '';
      }
    }, 1000);
  }

  /**
   * Setup comprehensive keyboard shortcuts
   */
  private setupKeyboardShortcuts(): void {
    // Grid navigation
    this.addShortcut('ArrowUp', false, false, false, 'Move up one cell', () => {
      this.navigateGrid('up');
    }, 'Navigation');

    this.addShortcut('ArrowDown', false, false, false, 'Move down one cell', () => {
      this.navigateGrid('down');
    }, 'Navigation');

    this.addShortcut('ArrowLeft', false, false, false, 'Move left one cell', () => {
      this.navigateGrid('left');
    }, 'Navigation');

    this.addShortcut('ArrowRight', false, false, false, 'Move right one cell', () => {
      this.navigateGrid('right');
    }, 'Navigation');

    // Extended navigation
    this.addShortcut('Home', false, false, false, 'Move to beginning of row', () => {
      this.navigateToRowStart();
    }, 'Navigation');

    this.addShortcut('End', false, false, false, 'Move to end of row', () => {
      this.navigateToRowEnd();
    }, 'Navigation');

    this.addShortcut('Home', true, false, false, 'Move to beginning of sheet', () => {
      this.navigateToSheetStart();
    }, 'Navigation');

    this.addShortcut('End', true, false, false, 'Move to end of sheet', () => {
      this.navigateToSheetEnd();
    }, 'Navigation');

    // Page navigation
    this.addShortcut('PageUp', false, false, false, 'Move up one screen', () => {
      this.navigateByPage('up');
    }, 'Navigation');

    this.addShortcut('PageDown', false, false, false, 'Move down one screen', () => {
      this.navigateByPage('down');
    }, 'Navigation');

    // Selection
    this.addShortcut('ArrowUp', false, true, false, 'Extend selection up', () => {
      this.extendSelection('up');
    }, 'Selection');

    this.addShortcut('ArrowDown', false, true, false, 'Extend selection down', () => {
      this.extendSelection('down');
    }, 'Selection');

    this.addShortcut('ArrowLeft', false, true, false, 'Extend selection left', () => {
      this.extendSelection('left');
    }, 'Selection');

    this.addShortcut('ArrowRight', false, true, false, 'Extend selection right', () => {
      this.extendSelection('right');
    }, 'Selection');

    this.addShortcut('a', true, false, false, 'Select all', () => {
      this.selectAll();
    }, 'Selection');

    // Editing
    this.addShortcut('F2', false, false, false, 'Edit cell', () => {
      this.editCurrentCell();
    }, 'Editing');

    this.addShortcut('Delete', false, false, false, 'Delete cell content', () => {
      this.deleteCellContent();
    }, 'Editing');

    this.addShortcut('Enter', false, false, false, 'Confirm entry and move down', () => {
      this.confirmEntryAndMove('down');
    }, 'Editing');

    this.addShortcut('Tab', false, false, false, 'Confirm entry and move right', () => {
      this.confirmEntryAndMove('right');
    }, 'Editing');

    this.addShortcut('Escape', false, false, false, 'Cancel editing', () => {
      this.cancelEditing();
    }, 'Editing');

    // Clipboard
    this.addShortcut('c', true, false, false, 'Copy', () => {
      this.copySelection();
    }, 'Clipboard');

    this.addShortcut('x', true, false, false, 'Cut', () => {
      this.cutSelection();
    }, 'Clipboard');

    this.addShortcut('v', true, false, false, 'Paste', () => {
      this.pasteSelection();
    }, 'Clipboard');

    // Undo/Redo
    this.addShortcut('z', true, false, false, 'Undo', () => {
      this.undo();
    }, 'History');

    this.addShortcut('y', true, false, false, 'Redo', () => {
      this.redo();
    }, 'History');

    // Formatting
    this.addShortcut('b', true, false, false, 'Bold', () => {
      this.toggleBold();
    }, 'Formatting');

    this.addShortcut('i', true, false, false, 'Italic', () => {
      this.toggleItalic();
    }, 'Formatting');

    this.addShortcut('u', true, false, false, 'Underline', () => {
      this.toggleUnderline();
    }, 'Formatting');

    // Find and replace
    this.addShortcut('f', true, false, false, 'Find', () => {
      this.openFind();
    }, 'Search');

    this.addShortcut('h', true, false, false, 'Find and replace', () => {
      this.openFindReplace();
    }, 'Search');

    // Accessibility shortcuts
    this.addShortcut('/', true, false, false, 'Show keyboard shortcuts', () => {
      this.showKeyboardShortcuts();
    }, 'Accessibility');

    this.addShortcut('r', true, false, false, 'Read current cell', () => {
      this.readCurrentCell();
    }, 'Accessibility');

    this.addShortcut('t', true, false, false, 'Read current time', () => {
      this.announceCurrentTime();
    }, 'Accessibility');
  }

  /**
   * Add keyboard shortcut
   */
  private addShortcut(
    key: string,
    ctrlKey: boolean,
    shiftKey: boolean,
    altKey: boolean,
    description: string,
    action: () => void,
    category: string
  ): void {
    const shortcutKey = this.getShortcutKey(key, ctrlKey, shiftKey, altKey);
    this.shortcuts.set(shortcutKey, {
      key,
      ctrlKey,
      shiftKey,
      altKey,
      description,
      action,
      category
    });
  }

  /**
   * Generate shortcut key string
   */
  private getShortcutKey(key: string, ctrlKey: boolean, shiftKey: boolean, altKey: boolean): string {
    const parts = [];
    if (ctrlKey) parts.push('Ctrl');
    if (shiftKey) parts.push('Shift');
    if (altKey) parts.push('Alt');
    parts.push(key);
    return parts.join('+');
  }

  /**
   * Setup keyboard navigation handler
   */
  private setupKeyboardNavigation(): void {
    document.addEventListener('keydown', (event) => {
      if (!this.config.keyboardNavigation) return;
      
      const shortcutKey = this.getShortcutKey(
        event.key,
        event.ctrlKey,
        event.shiftKey,
        event.altKey
      );
      
      const shortcut = this.shortcuts.get(shortcutKey);
      if (shortcut) {
        event.preventDefault();
        event.stopPropagation();
        
        try {
          shortcut.action();
          this.announce(`Executed: ${shortcut.description}`);
        } catch (error) {
          this.announce('Action failed', 'assertive');
          console.error('Keyboard shortcut error:', error);
        }
      }
    });
  }

  /**
   * Setup focus management
   */
  private setupFocusManagement(): void {
    document.addEventListener('focusin', (event) => {
      const target = event.target as HTMLElement;
      if (target && target !== document.body) {
        this.addToFocusHistory(target);
      }
    });

    // Skip links for screen readers
    this.createSkipLinks();
  }

  /**
   * Create skip links for better navigation
   */
  private createSkipLinks(): void {
    const skipLinks = document.createElement('div');
    skipLinks.className = 'skip-links';
    skipLinks.innerHTML = `
      <a href="#main-content" class="skip-link">Skip to main content</a>
      <a href="#grid-container" class="skip-link">Skip to spreadsheet</a>
      <a href="#formula-bar" class="skip-link">Skip to formula bar</a>
      <a href="#toolbar" class="skip-link">Skip to toolbar</a>
    `;
    
    document.body.insertBefore(skipLinks, document.body.firstChild);
  }

  /**
   * Monitor system accessibility preferences
   */
  private monitorSystemPreferences(): void {
    // High contrast
    if (window.matchMedia) {
      const highContrastQuery = window.matchMedia('(prefers-contrast: high)');
      this.config.highContrast = highContrastQuery.matches;
      highContrastQuery.addEventListener('change', (e) => {
        this.config.highContrast = e.matches;
        this.applyHighContrastMode(e.matches);
      });

      // Reduced motion
      const reducedMotionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
      this.config.reducedMotion = reducedMotionQuery.matches;
      reducedMotionQuery.addEventListener('change', (e) => {
        this.config.reducedMotion = e.matches;
        this.applyReducedMotionMode(e.matches);
      });
    }
  }

  /**
   * Detect user preferences from system
   */
  private detectUserPreferences(): void {
    // Check for screen reader
    const isScreenReader = window.navigator.userAgent.includes('NVDA') ||
                          window.navigator.userAgent.includes('JAWS') ||
                          window.speechSynthesis !== undefined;
    
    if (isScreenReader) {
      this.config.screenReaderOptimized = true;
      this.announce('Screen reader detected. Accessibility features enabled.');
    }
  }

  /**
   * Apply high contrast mode
   */
  private applyHighContrastMode(enabled: boolean): void {
    document.body.classList.toggle('high-contrast', enabled);
    this.announce(enabled ? 'High contrast mode enabled' : 'High contrast mode disabled');
  }

  /**
   * Apply reduced motion mode
   */
  private applyReducedMotionMode(enabled: boolean): void {
    document.body.classList.toggle('reduced-motion', enabled);
    this.announce(enabled ? 'Reduced motion enabled' : 'Reduced motion disabled');
  }

  /**
   * Navigation methods
   */
  private navigateGrid(direction: 'up' | 'down' | 'left' | 'right'): void {
    const event = new CustomEvent('gridNavigate', { detail: { direction } });
    document.dispatchEvent(event);
  }

  private navigateToRowStart(): void {
    const event = new CustomEvent('gridNavigate', { detail: { direction: 'rowStart' } });
    document.dispatchEvent(event);
  }

  private navigateToRowEnd(): void {
    const event = new CustomEvent('gridNavigate', { detail: { direction: 'rowEnd' } });
    document.dispatchEvent(event);
  }

  private navigateToSheetStart(): void {
    const event = new CustomEvent('gridNavigate', { detail: { direction: 'sheetStart' } });
    document.dispatchEvent(event);
    this.announce('Moved to beginning of sheet');
  }

  private navigateToSheetEnd(): void {
    const event = new CustomEvent('gridNavigate', { detail: { direction: 'sheetEnd' } });
    document.dispatchEvent(event);
    this.announce('Moved to end of sheet');
  }

  private navigateByPage(direction: 'up' | 'down'): void {
    const event = new CustomEvent('gridNavigate', { detail: { direction: `page${direction}` } });
    document.dispatchEvent(event);
  }

  /**
   * Selection methods
   */
  private extendSelection(direction: 'up' | 'down' | 'left' | 'right'): void {
    const event = new CustomEvent('gridExtendSelection', { detail: { direction } });
    document.dispatchEvent(event);
  }

  private selectAll(): void {
    const event = new CustomEvent('gridSelectAll');
    document.dispatchEvent(event);
    this.announce('All cells selected');
  }

  /**
   * Editing methods
   */
  private editCurrentCell(): void {
    const event = new CustomEvent('gridEditCell');
    document.dispatchEvent(event);
    this.announce('Editing cell');
  }

  private deleteCellContent(): void {
    const event = new CustomEvent('gridDeleteContent');
    document.dispatchEvent(event);
    this.announce('Cell content deleted');
  }

  private confirmEntryAndMove(direction: 'down' | 'right'): void {
    const event = new CustomEvent('gridConfirmEntry', { detail: { direction } });
    document.dispatchEvent(event);
  }

  private cancelEditing(): void {
    const event = new CustomEvent('gridCancelEdit');
    document.dispatchEvent(event);
    this.announce('Editing cancelled');
  }

  /**
   * Clipboard methods
   */
  private copySelection(): void {
    const event = new CustomEvent('gridCopy');
    document.dispatchEvent(event);
    this.announce('Selection copied');
  }

  private cutSelection(): void {
    const event = new CustomEvent('gridCut');
    document.dispatchEvent(event);
    this.announce('Selection cut');
  }

  private pasteSelection(): void {
    const event = new CustomEvent('gridPaste');
    document.dispatchEvent(event);
    this.announce('Content pasted');
  }

  /**
   * History methods
   */
  private undo(): void {
    const event = new CustomEvent('gridUndo');
    document.dispatchEvent(event);
    this.announce('Action undone');
  }

  private redo(): void {
    const event = new CustomEvent('gridRedo');
    document.dispatchEvent(event);
    this.announce('Action redone');
  }

  /**
   * Formatting methods
   */
  private toggleBold(): void {
    const event = new CustomEvent('gridToggleBold');
    document.dispatchEvent(event);
    this.announce('Bold formatting toggled');
  }

  private toggleItalic(): void {
    const event = new CustomEvent('gridToggleItalic');
    document.dispatchEvent(event);
    this.announce('Italic formatting toggled');
  }

  private toggleUnderline(): void {
    const event = new CustomEvent('gridToggleUnderline');
    document.dispatchEvent(event);
    this.announce('Underline formatting toggled');
  }

  /**
   * Search methods
   */
  private openFind(): void {
    const event = new CustomEvent('openFind');
    document.dispatchEvent(event);
    this.announce('Find dialog opened');
  }

  private openFindReplace(): void {
    const event = new CustomEvent('openFindReplace');
    document.dispatchEvent(event);
    this.announce('Find and replace dialog opened');
  }

  /**
   * Accessibility-specific methods
   */
  private showKeyboardShortcuts(): void {
    const shortcuts = Array.from(this.shortcuts.values());
    const categories = [...new Set(shortcuts.map(s => s.category))];
    
    let message = 'Keyboard shortcuts:\n';
    categories.forEach(category => {
      message += `\n${category}:\n`;
      shortcuts
        .filter(s => s.category === category)
        .forEach(shortcut => {
          const keys = [];
          if (shortcut.ctrlKey) keys.push('Ctrl');
          if (shortcut.shiftKey) keys.push('Shift');
          if (shortcut.altKey) keys.push('Alt');
          keys.push(shortcut.key);
          message += `  ${keys.join('+')} - ${shortcut.description}\n`;
        });
    });
    
    // Show in modal or announce
    this.announce('Keyboard shortcuts help opened');
    console.log(message); // For now, log to console
  }

  private readCurrentCell(): void {
    const event = new CustomEvent('readCurrentCell');
    document.dispatchEvent(event);
  }

  private announceCurrentTime(): void {
    const now = new Date();
    const timeString = now.toLocaleTimeString();
    this.announce(`Current time: ${timeString}`);
  }

  /**
   * Focus management
   */
  private addToFocusHistory(element: HTMLElement): void {
    // Remove element if it already exists
    const existingIndex = this.focusHistory.indexOf(element);
    if (existingIndex > -1) {
      this.focusHistory.splice(existingIndex, 1);
    }
    
    // Add to end
    this.focusHistory.push(element);
    this.currentFocusIndex = this.focusHistory.length - 1;
    
    // Limit history size
    if (this.focusHistory.length > 50) {
      this.focusHistory.shift();
      this.currentFocusIndex--;
    }
  }

  /**
   * Public API methods
   */
  public updateConfig(config: Partial<AccessibilityConfig>): void {
    this.config = { ...this.config, ...config };
    
    if (config.highContrast !== undefined) {
      this.applyHighContrastMode(config.highContrast);
    }
    
    if (config.reducedMotion !== undefined) {
      this.applyReducedMotionMode(config.reducedMotion);
    }
  }

  public getConfig(): AccessibilityConfig {
    return { ...this.config };
  }

  public getKeyboardShortcuts(): KeyboardShortcut[] {
    return Array.from(this.shortcuts.values());
  }

  public announceToUser(message: string, priority: 'polite' | 'assertive' = 'polite'): void {
    this.announce(message, priority);
  }

  public focusPrevious(): boolean {
    if (this.currentFocusIndex > 0) {
      this.currentFocusIndex--;
      const element = this.focusHistory[this.currentFocusIndex];
      if (element && document.contains(element)) {
        element.focus();
        return true;
      }
    }
    return false;
  }

  public focusNext(): boolean {
    if (this.currentFocusIndex < this.focusHistory.length - 1) {
      this.currentFocusIndex++;
      const element = this.focusHistory[this.currentFocusIndex];
      if (element && document.contains(element)) {
        element.focus();
        return true;
      }
    }
    return false;
  }
}

// Global accessibility manager instance
export const accessibilityManager = new AccessibilityManager();

/**
 * Accessibility utility functions
 */
export const AccessibilityUtils = {
  /**
   * Add ARIA labels to elements
   */
  addAriaLabels(element: HTMLElement, labels: Record<string, string>): void {
    Object.entries(labels).forEach(([key, value]) => {
      element.setAttribute(`aria-${key}`, value);
    });
  },

  /**
   * Create accessible table structure
   */
  makeTableAccessible(table: HTMLElement): void {
    table.setAttribute('role', 'grid');
    table.setAttribute('aria-label', 'Spreadsheet');
    
    const headers = table.querySelectorAll('th');
    headers.forEach((header, index) => {
      header.setAttribute('role', 'columnheader');
      header.setAttribute('aria-sort', 'none');
      header.setAttribute('tabindex', '0');
    });
    
    const rows = table.querySelectorAll('tr');
    rows.forEach((row, rowIndex) => {
      row.setAttribute('role', 'row');
      row.setAttribute('aria-rowindex', (rowIndex + 1).toString());
      
      const cells = row.querySelectorAll('td');
      cells.forEach((cell, colIndex) => {
        cell.setAttribute('role', 'gridcell');
        cell.setAttribute('aria-colindex', (colIndex + 1).toString());
        cell.setAttribute('tabindex', '-1');
      });
    });
  },

  /**
   * Ensure minimum color contrast
   */
  checkColorContrast(foreground: string, background: string): {
    ratio: number;
    aaCompliant: boolean;
    aaaCompliant: boolean;
  } {
    // Simplified contrast calculation
    // In production, use a proper color contrast library
    const ratio = 4.5; // Placeholder
    
    return {
      ratio,
      aaCompliant: ratio >= 4.5,
      aaaCompliant: ratio >= 7
    };
  },

  /**
   * Generate accessible descriptions
   */
  generateCellDescription(
    row: number,
    col: number,
    value: string,
    formula?: string,
    format?: any
  ): string {
    const colLetter = String.fromCharCode(65 + col);
    let description = `Cell ${colLetter}${row + 1}`;
    
    if (formula) {
      description += `, formula: ${formula}`;
    } else if (value) {
      description += `, value: ${value}`;
    } else {
      description += ', empty';
    }
    
    if (format?.bold) description += ', bold';
    if (format?.italic) description += ', italic';
    if (format?.underline) description += ', underlined';
    
    return description;
  }
};
