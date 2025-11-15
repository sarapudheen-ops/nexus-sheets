# Nexus Sheets Feature Implementation Roadmap

## Overview
This document outlines the comprehensive feature implementation plan for building a robust spreadsheet application. The work is organized into three major pillars: Formula Engine, Core UI/UX, and Basic Formatting.

---

## 1. ROBUST FORMULA ENGINE

### 1.1 Comprehensive Function Library

#### Math Functions
- [ ] **SUM** - Sum a range of numbers
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`
  - Tests: `src-tauri/tests/formula_tests.rs`

- [ ] **AVERAGE** - Calculate average of numbers
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **COUNT** - Count numeric values
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **MIN** - Find minimum value
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **MAX** - Find maximum value
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **SUMIF** - Conditional sum
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`
  - Complexity: High (requires condition evaluation)

- [ ] **COUNTIF** - Conditional count
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`
  - Complexity: High (requires condition evaluation)

#### Logical Functions
- [ ] **IF** - Conditional logic
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`
  - Reference: `LOGICAL_FUNCTIONS_REFERENCE.md`

- [ ] **AND** - Logical AND
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **OR** - Logical OR
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **NOT** - Logical NOT
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **IFERROR** - Error handling
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`
  - Complexity: High (requires error propagation)

#### Lookup Functions
- [ ] **VLOOKUP** - Vertical lookup
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`
  - Complexity: High (requires table parsing)

- [ ] **HLOOKUP** - Horizontal lookup
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`
  - Complexity: High (requires table parsing)

- [ ] **INDEX** - Return value at index
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **MATCH** - Find position of value
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **XLOOKUP** - Modern lookup (priority)
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`
  - Complexity: High (modern alternative to VLOOKUP)

#### Text Functions
- [ ] **CONCAT** - Concatenate strings
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **TEXT** - Format text
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **LEFT** - Extract left characters
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **RIGHT** - Extract right characters
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **MID** - Extract middle characters
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **LEN** - String length
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **TRIM** - Remove whitespace
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **FIND** - Find substring position
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

#### Date/Time Functions
- [ ] **TODAY** - Current date
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`
  - Reference: `DATE_TIME_FUNCTIONS_REFERENCE.md`

- [ ] **NOW** - Current date and time
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **DATE** - Create date value
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **YEAR** - Extract year
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **MONTH** - Extract month
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

- [ ] **DAY** - Extract day
  - Status: Pending
  - Files: `src-tauri/src/formula/functions.rs`

### 1.2 Reliable Evaluation System

- [ ] **Dependency Graph Validation**
  - Status: Pending
  - Files: `src-tauri/src/formula/dependency.rs`
  - Description: Ensure dependency graph correctly tracks cell dependencies
  - Tests: Unit tests for circular reference detection

- [ ] **Circular Reference Detection**
  - Status: Pending
  - Files: `src-tauri/src/formula/dependency.rs`
  - Description: Prevent infinite loops from circular formulas
  - Complexity: High

- [ ] **Cell Update Propagation**
  - Status: Pending
  - Files: `src-tauri/src/formula/evaluator.rs`
  - Description: Ensure dependent cells update when precedents change
  - Complexity: High

- [ ] **Lazy Evaluation Optimization**
  - Status: Pending
  - Files: `src-tauri/src/formula/evaluator.rs`
  - Description: Only recalculate cells that have changed
  - Complexity: High

- [ ] **Memoization Cache**
  - Status: Pending
  - Files: `src-tauri/src/formula/evaluator.rs`
  - Description: Cache expensive function results

### 1.3 Reference Types Support

- [ ] **Relative References (A1)**
  - Status: Pending
  - Files: `src-tauri/src/formula/parser.rs`, `src-tauri/src/formula/autofill.rs`
  - Description: Support standard relative cell references

- [ ] **Absolute References ($A$1)**
  - Status: Pending
  - Files: `src-tauri/src/formula/parser.rs`, `src-tauri/src/formula/autofill.rs`
  - Description: Support absolute cell references

- [ ] **Mixed References ($A1, A$1)**
  - Status: Pending
  - Files: `src-tauri/src/formula/parser.rs`, `src-tauri/src/formula/autofill.rs`
  - Description: Support mixed absolute/relative references

- [ ] **Reference Adjustment on Copy/Paste**
  - Status: Pending
  - Files: `src-tauri/src/formula/autofill.rs`
  - Description: Correctly adjust references when copying formulas
  - Complexity: High

---

## 2. CORE UI/UX

### 2.1 Row/Column Operations

- [ ] **Insert Row**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/commands.rs`
  - Reference: `ROW_COLUMN_OPERATIONS_IMPLEMENTATION.md`

- [ ] **Delete Row**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/commands.rs`

- [ ] **Insert Column**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/commands.rs`

- [ ] **Delete Column**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/commands.rs`

- [ ] **Resize Row**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`

- [ ] **Resize Column**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`

- [ ] **Hide Row**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/data.rs`

- [ ] **Unhide Row**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/data.rs`

- [ ] **Hide Column**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/data.rs`

- [ ] **Unhide Column**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/data.rs`

### 2.2 Multi-Sheet Support

- [ ] **Add Sheet**
  - Status: Pending
  - Files: `src/components/Tabs.tsx`, `src-tauri/src/commands.rs`

- [ ] **Rename Sheet**
  - Status: Pending
  - Files: `src/components/Tabs.tsx`, `src-tauri/src/commands.rs`

- [ ] **Delete Sheet**
  - Status: Pending
  - Files: `src/components/Tabs.tsx`, `src-tauri/src/commands.rs`

- [ ] **Switch Between Sheets**
  - Status: Pending
  - Files: `src/components/Tabs.tsx`, `src/App.tsx`

- [ ] **Sheet-Scoped Named Ranges**
  - Status: Pending
  - Files: `src-tauri/src/data.rs`, `src-tauri/src/formula/evaluator.rs`
  - Description: Support named ranges scoped to specific sheets

### 2.3 Copy/Paste Operations

- [ ] **Copy Cell Values**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/commands.rs`

- [ ] **Paste Cell Values**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/commands.rs`

- [ ] **Copy Formulas with Reference Adjustment**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/formula/autofill.rs`
  - Complexity: High

- [ ] **Copy Formatting**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/commands.rs`

- [ ] **Paste Special (Values Only)**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/commands.rs`

- [ ] **Paste Special (Formulas Only)**
  - Status: Pending
  - Files: `src/components/SpreadsheetGrid.tsx`, `src-tauri/src/commands.rs`

### 2.4 Undo/Redo System

- [ ] **Undo Stack Implementation**
  - Status: Pending
  - Files: `src-tauri/src/data.rs`, `src-tauri/src/commands.rs`
  - Description: Track all user actions for undo

- [ ] **Redo Stack Implementation**
  - Status: Pending
  - Files: `src-tauri/src/data.rs`, `src-tauri/src/commands.rs`
  - Description: Track undone actions for redo

- [ ] **Undo Command**
  - Status: Pending
  - Files: `src/App.tsx`, `src-tauri/src/commands.rs`

- [ ] **Redo Command**
  - Status: Pending
  - Files: `src/App.tsx`, `src-tauri/src/commands.rs`

- [ ] **Keyboard Shortcuts (Ctrl+Z, Ctrl+Y)**
  - Status: Pending
  - Files: `src/App.tsx`

- [ ] **Multi-Level Undo/Redo**
  - Status: Pending
  - Files: `src-tauri/src/data.rs`
  - Description: Support multiple levels of undo/redo

---

## 3. BASIC FORMATTING

### 3.1 Cell-Level Formatting

- [ ] **Bold Text**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`

- [ ] **Italic Text**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`

- [ ] **Underline Text**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`

- [ ] **Font Size**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`

- [ ] **Text Color**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`

- [ ] **Fill Color (Background)**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`

- [ ] **Borders**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`
  - Complexity: High (multiple border styles)

- [ ] **Text Alignment (Left, Center, Right)**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`

### 3.2 Number Formatting

- [ ] **Currency Format**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`
  - Description: Display numbers as currency (e.g., $1,234.56)

- [ ] **Percentage Format**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`
  - Description: Display numbers as percentages (e.g., 50%)

- [ ] **Date Format**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`
  - Description: Display dates in various formats

- [ ] **Time Format**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`
  - Description: Display times in various formats

- [ ] **Scientific Notation**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`
  - Description: Display numbers in scientific notation (e.g., 1.23E+10)

- [ ] **Decimal Places Control**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`
  - Description: Control number of decimal places displayed

- [ ] **Thousands Separator**
  - Status: Pending
  - Files: `src/components/FormatToolbar.tsx`, `src-tauri/src/data.rs`
  - Description: Display numbers with thousands separators (e.g., 1,234,567)

---

## Implementation Strategy

### Phase 1: Foundation (Weeks 1-2)
1. Complete all Math Functions (SUM, AVERAGE, COUNT, MIN, MAX, SUMIF, COUNTIF)
2. Implement basic Logical Functions (IF, AND, OR, NOT)
3. Ensure Dependency Graph is solid and tested
4. Basic Row/Column Operations (Insert, Delete)

### Phase 2: Core Features (Weeks 3-4)
1. Implement Lookup Functions (VLOOKUP, HLOOKUP, INDEX, MATCH)
2. Implement Text Functions (CONCAT, LEFT, RIGHT, MID, LEN, TRIM, FIND)
3. Implement Date/Time Functions (TODAY, NOW, DATE, YEAR, MONTH, DAY)
4. Multi-Sheet Support (Add, Rename, Delete, Switch)

### Phase 3: Advanced Features (Weeks 5-6)
1. Copy/Paste with formula adjustment
2. Undo/Redo system
3. Cell-level formatting (bold, italic, colors)
4. Number formatting (currency, percentage, date, time)

### Phase 4: Polish (Week 7+)
1. XLOOKUP implementation
2. IFERROR and error handling
3. Advanced formatting (borders, alignment)
4. Performance optimization

---

## Testing Strategy

- Unit tests for each function in `src-tauri/tests/`
- Integration tests for formula evaluation
- UI tests for grid interactions
- Performance benchmarks for large datasets

---

## Notes

- Prioritize XLOOKUP over VLOOKUP/HLOOKUP for modern functionality
- Ensure all formula functions handle edge cases (empty cells, errors, type mismatches)
- Maintain backward compatibility with existing code
- Document all new functions and features
- Consider accessibility (keyboard navigation, screen readers)
