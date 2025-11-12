  # Implementation Plan

## Current Status Summary (Refreshed - January 2025)

This task list has been refreshed based on comprehensive codebase analysis. The application has achieved significant implementation progress:

**✅ Fully Implemented Features:**
- Formula engine with 200+ functions (math, statistical, text, date/time, lookup, logical, financial, database)
- Array formula functions (SORT, FILTER, UNIQUE, SEQUENCE) with backend support
- Dynamic array infrastructure (SpillRange tracking, spill conflict detection, #SPILL! errors)
- Cell formatting system with conditional formatting
- Data validation with multiple rule types
- Sorting and filtering (single/multi-column, autofilter)
- Charts and visualizations (Chart component, ChartDialog, backend commands)
- Named ranges with formula integration
- Find and replace (values and formulas, regex support)
- Row/column operations (insert, delete, hide, resize, auto-fit)
- Copy/paste operations with clipboard and paste special
- Undo/redo system with action pattern
- Cell comments with metadata
- Freeze panes with virtualization support
- Sheet protection and cell locking
- Import/export (Excel via calamine/rust_xlsxwriter, CSV)
- Keyboard navigation and shortcuts (comprehensive)
- Cell selection and multi-selection with visual feedback
- Hyperlinks (backend commands: add, edit, remove, get) with navigation support
- Print preview UI component (complete with zoom and navigation)
- Autofill pattern detection engine (AutofillEngine in autofill.rs)

**🔧 Partially Implemented (Frontend Ready, Backend Missing):**
- **Sparklines** - Frontend component and Grid integration complete, backend commands NOT implemented
- **Page Layout** - Data structures and PrintPreview UI complete, backend commands NOT implemented
- **File Persistence** - NativeFormatHandler and VersionManager modules exist, commands NOT implemented
- **Accessibility** - Commands registered in main.rs, likely NOT fully implemented

**📊 Data Structures Defined (Full Implementation Needed):**
- Goal Seek, Data Tables, Scenarios, Statistical Analysis (TypeScript types only)
- Pivot Tables (TypeScript types only, Rust structs need creation)

**⏳ Critical Implementation Gaps (Commands Registered but NOT Implemented):**
1. **Sparkline Commands** - add_sparkline, update_sparkline, delete_sparkline, get_sparkline_data
2. **Autofill Commands** - fill_range, autofill_cells, fill_range_with_type
3. **Workbook Operations** - rename_sheet, reorder_sheets, duplicate_sheet, hide_sheet, unhide_sheet, set_sheet_tab_color
4. **File Persistence** - save_workbook, load_workbook, autosave_workbook, get_version_history
5. **Page Layout** - get_page_setup, print_sheet (plus additional commands needed)
6. **Accessibility** - get_cell_accessibility_info, get_sheet_accessibility_summary, get_keyboard_navigation_help, set_accessibility_mode

**🚧 Not Started:**
1. **Pivot Tables** - Full implementation (data structures, calculation engine, commands, UI)
2. **Data Analysis Tools** - Goal seek, data tables, scenarios, statistical analysis (full implementation)
3. **Array Formula UI** - Spill range visualization, #SPILL! error display, prevent editing spilled cells
4. **TRANSPOSE Function** - Missing from array functions
5. **UI Enhancements** - Formula bar autocomplete, status bar component, enhanced context menus
6. **Performance Optimizations** - Memoization cache, dirty flag system, calculation throttling
7. **Accessibility UI** - ARIA roles, screen reader support, high contrast theme, customizable font sizes
8. **Hyperlink UI Polish** - Distinct styling, tooltips, complete navigation

---

- [x] 1. Enhance formula engine core infrastructure
  - Extend the existing parser to support all operators (comparison, logical) and reference types (absolute, mixed, relative)
  - Implement dependency graph with cycle detection and topological sorting
  - Add support for range references (A1:B10) in parser and evaluator
  - _Requirements: 1.1, 1.2, 1.5, 1.6, 1.7, 1.9, 1.10, 1.11, 1.12, 1.13_

- [x] 2. Implement mathematical and statistical functions
  - [x] 2.1 Create function registry system with metadata and categorization
    - Build FunctionRegistry struct with HashMap storage
    - Define FunctionMetadata with name, category, arg counts, and implementation pointer
    - Create registration mechanism for adding functions
    - _Requirements: 2.8_
  
  - [x] 2.2 Implement basic math functions (SUM, AVERAGE, MIN, MAX, COUNT, COUNTA, COUNTBLANK)
    - Write implementations for each function handling CellValue types
    - Add proper error handling for invalid inputs
    - Register functions in the registry
    - _Requirements: 2.1_
  
  - [x] 2.3 Implement rounding functions (ROUND, ROUNDUP, ROUNDDOWN, CEILING, FLOOR, TRUNC)
    - Code rounding logic for each function variant
    - Handle edge cases and precision
    - _Requirements: 2.2_
  
  - [x] 2.4 Implement statistical functions (MEDIAN, MODE, STDEV, VAR, PERCENTILE, QUARTILE)
    - Write statistical calculation algorithms
    - Handle sorted data requirements
    - _Requirements: 2.3_
  
  - [x] 2.5 Implement trigonometric and logarithmic functions
    - Add SIN, COS, TAN, ASIN, ACOS, ATAN, ATAN2
    - Add LOG, LOG10, LN, EXP, POWER, SQRT, ABS, SIGN
    - Add RAND, RANDBETWEEN
    - _Requirements: 2.4, 2.5, 2.6, 2.7_

- [x] 3. Implement text functions
  - [x] 3.1 Create text extraction functions (LEFT, RIGHT, MID, LEN)
    - Handle string slicing and length calculations
    - Add UTF-8 character handling
    - _Requirements: 3.1_
  
  - [x] 3.2 Create text search and transformation functions
    - Implement FIND, SEARCH with case sensitivity
    - Implement UPPER, LOWER, PROPER, TRIM
    - _Requirements: 3.2, 3.3_
  
  - [x] 3.3 Create text combination and manipulation functions
    - Implement CONCATENATE, CONCAT, TEXTJOIN
    - Implement SUBSTITUTE, REPLACE
    - Implement TEXT, VALUE conversion functions
    - _Requirements: 3.4, 3.5, 3.6_

- [x] 4. Implement date and time functions
  - [x] 4.1 Create date creation and extraction functions
    - Implement DATE, TODAY, NOW with proper date handling
    - Implement YEAR, MONTH, DAY, WEEKDAY extraction
    - _Requirements: 4.1, 4.2_
  
  - [x] 4.2 Create time and date arithmetic functions
    - Implement TIME, HOUR, MINUTE, SECOND
    - Implement DATEDIF, DAYS, NETWORKDAYS
    - Add locale-aware date formatting
    - _Requirements: 4.3, 4.4, 4.5_

- [x] 5. Implement lookup and reference functions
  - [x] 5.1 Create basic lookup functions (VLOOKUP, HLOOKUP, LOOKUP)
    - Implement vertical and horizontal table lookups
    - Handle exact and approximate matches
    - _Requirements: 5.1, 5.2, 5.5_
  
  - [x] 5.2 Create advanced lookup functions (INDEX, MATCH, XLOOKUP)
    - Implement INDEX for array indexing
    - Implement MATCH for position finding
    - Implement XLOOKUP with multiple match modes
    - _Requirements: 5.3, 5.1_
  
  - [x] 5.3 Create reference manipulation functions
    - Implement INDIRECT, OFFSET, ROW, COLUMN, CHOOSE
    - Handle dynamic reference resolution
    - _Requirements: 5.4, 5.5_

- [x] 6. Implement logical and conditional functions
  - [x] 6.1 Create IF function with nested condition support
    - Implement IF with proper branching logic
    - Handle nested IF statements
    - _Requirements: 6.1_
  
  - [x] 6.2 Create conditional aggregation functions
    - Implement SUMIF, SUMIFS, COUNTIF, COUNTIFS
    - Implement AVERAGEIF, AVERAGEIFS
    - Handle multiple criteria evaluation
    - _Requirements: 6.2_
  
  - [x] 6.3 Create logical test and error handling functions
    - Implement AND, OR, NOT, XOR
    - Implement IFERROR, IFNA, ISERROR, ISNA
    - Implement ISNUMBER, ISTEXT, ISBLANK, ISLOGICAL
    - _Requirements: 6.3, 6.4, 6.5_

- [x] 7. Integrate formula engine with data layer
  - [x] 7.1 Add formula storage to Cell structure
    - Extend Cell struct to store both raw formula string and parsed AST
    - Update data.rs to include formula field in Cell
    - _Requirements: 1.1_
  
  - [x] 7.2 Create formula evaluation command
    - Add evaluate_formula Tauri command that parses and evaluates formulas
    - Integrate Parser and Evaluator with cell data
    - Return computed CellValue to frontend
    - _Requirements: 1.1, 1.3_
  
  - [x] 7.3 Implement dependency tracking in data store
    - Add DependencyGraph to DataStore
    - Update dependencies when formulas are added/modified
    - Detect circular references before accepting formula changes
    - _Requirements: 1.2, 1.9_
  
  - [x] 7.4 Implement automatic recalculation
    - When a cell value changes, identify affected cells using dependency graph
    - Recalculate affected cells in topological order
    - Update cell values in data store
    - _Requirements: 1.3, 1.12, 1.13_
  
  - [x] 7.5 Add formula display in frontend
    - Update Grid component to detect formula cells (starting with =)
    - Display computed value in cell, show formula in edit mode
    - Add formula bar component to show/edit active cell formula
    - _Requirements: 1.1_

- [x] 8. Implement financial functions
  - [x] 8.1 Create register_financial_functions method
    - Add stub method that will register all financial functions
    - Call from FunctionRegistry::new()
    - _Requirements: 31.1, 31.2, 31.3, 31.4_
  
  - [x] 8.2 Implement present/future value functions (PV, FV, NPV)
    - Implement PV for present value calculations
    - Implement FV for future value calculations
    - Implement NPV for net present value with cash flow arrays
    - _Requirements: 31.1_
  
  - [x] 8.3 Implement payment functions (PMT, PPMT, IPMT)
    - Implement PMT for loan payment calculations
    - Implement PPMT for principal payment component
    - Implement IPMT for interest payment component
    - _Requirements: 31.2_
  
  - [x] 8.4 Implement rate and period functions (RATE, NPER, IRR, XIRR)
    - Implement RATE using iterative solving
    - Implement NPER for number of periods
    - Implement IRR for internal rate of return
    - Implement XIRR for irregular cash flows
    - _Requirements: 31.3_
  
  - [x] 8.5 Implement depreciation functions (SLN, DB, DDB, SYD)
    - Implement SLN for straight-line depreciation
    - Implement DB for declining balance
    - Implement DDB for double declining balance
    - Implement SYD for sum-of-years digits
    - _Requirements: 31.4_

- [x] 9. Implement database functions
  - [x] 9.1 Create database function infrastructure
    - Implement criteria range parsing logic
    - Create helper to match records against criteria
    - _Requirements: 32.1, 32.2_
  
  - [x] 9.2 Implement database aggregation functions
    - Implement DSUM for summing matching records
    - Implement DAVERAGE for averaging matching records
    - Implement DCOUNT and DCOUNTA for counting
    - Implement DMAX and DMIN for extremes
    - Implement DGET for extracting single values
    - _Requirements: 32.1, 32.2, 32.3, 32.4, 32.5, 32.6_

- [x] 10. Enhance data storage layer
  - [x] 10.1 Extend Cell structure with metadata
    - Add CellMetadata struct with format, style, validation, comment fields
    - Update Cell struct to include metadata field
    - Update serialization/deserialization in data.rs
    - _Requirements: 7.7, 18.1, 18.2_
  
  - [x] 10.2 Implement Sheet structure enhancements
    - Add row_heights: HashMap<usize, f64> to Sheet
    - Add column_widths: HashMap<usize, f64> to Sheet
    - Add hidden_rows: HashSet<usize> and hidden_columns: HashSet<usize>
    - Add freeze_panes: Option<FreezePane> field
    - Add protection: Option<SheetProtection> field
    - _Requirements: 17.5, 17.6, 19.1, 19.2, 19.3, 20.1, 20.2_
  
  - [x] 10.3 Implement Workbook structure
    - Create Workbook struct to replace HashMap<String, Sheet>
    - Add sheets: Vec<Sheet> field
    - Add active_sheet: usize field
    - Add named_ranges: HashMap<String, NamedRange>
    - Update DataStore to use Workbook instead of HashMap
    - _Requirements: 13.1, 13.2_
  
  - [x] 10.4 Add undo/redo infrastructure
    - Create Action trait with execute and undo methods
    - Implement UpdateCellAction, FormatCellAction, InsertRowAction
    - Add undo_stack and redo_stack to Workbook
    - Create UndoManager to handle action history
    - _Requirements: 16.1, 16.2_

- [x] 11. Implement cell formatting system
  - [x] 11.1 Create formatting data structures
    - Create NumberFormat enum (General, Number, Currency, Percentage, Date, Custom)
    - Create TextFormat struct (font_family, font_size, color, bold, italic, underline)
    - Create Alignment struct (horizontal, vertical)
    - Create Borders struct and Color type
    - Create CellFormat struct combining all format types
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_
  
  - [x] 11.2 Add formatting commands
    - Create format_cell Tauri command to apply formatting
    - Create get_cell_format command to retrieve formatting
    - Update update_cell command to preserve formatting
    - _Requirements: 7.7_
  
  - [x] 11.3 Implement frontend formatting UI
    - Create FormatToolbar component with font, size, color pickers
    - Add bold, italic, underline buttons
    - Add alignment buttons
    - Add number format dropdown
    - Wire toolbar to formatting commands
    - _Requirements: 7.1, 7.2, 7.3, 7.5_
  
  - [x] 11.4 Add text wrapping and cell merging
    - Add wrap_text field to CellFormat
    - Create merge_cells and unmerge_cells commands
    - Track merged cell ranges in Sheet structure
    - Update Grid rendering to handle merged cells
    - _Requirements: 7.6_

- [x] 12. Implement conditional formatting
  - [x] 12.1 Create conditional formatting data structures
    - Create FormatRule enum (CellValue, Formula, ColorScale, DataBar, IconSet)
    - Create ConditionalFormat struct with rule, format, priority
    - Add conditional_formats: Vec<ConditionalFormat> to Sheet
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_
  
  - [x] 12.2 Implement conditional format evaluation
    - Create evaluate_conditional_format function
    - Handle cell value comparisons
    - Handle formula-based rules
    - Support color scales, data bars, icon sets
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_
  
  - [x] 12.3 Add conditional formatting commands
    - Create add_conditional_format command
    - Create remove_conditional_format command
    - Update cell rendering to apply conditional formats
    - Handle priority ordering when multiple rules match
    - _Requirements: 8.6, 8.7_

- [x] 13. Implement data validation
  - [x] 13.1 Create validation data structures
    - Create ValidationRule enum (NumberRange, TextLength, DateRange, List, CustomFormula)
    - Create ValidationConfig struct with rule, error_message, input_message
    - Add validation field to CellMetadata
    - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_
  
  - [x] 13.2 Implement validation enforcement
    - Create validate_cell_input function
    - Update update_cell command to validate before accepting changes
    - Return validation errors to frontend
    - _Requirements: 9.6, 9.7_
  
  - [x] 13.3 Add validation UI
    - Show input messages when cell is selected
    - Display error dialog on invalid input
    - Create dropdown component for list validation
    - Integrate dropdown with Grid cell editor
    - _Requirements: 9.4, 9.6, 9.7_

- [x] 14. Implement sorting and filtering
  - [x] 14.1 Create sorting data structures and logic
    - Create SortColumn struct (column_index, ascending, custom_order)
    - Create SortConfig struct with Vec<SortColumn>
    - Implement sort_range function in Rust
    - Handle single and multi-column sorting
    - _Requirements: 10.1, 10.2, 10.3_
  
  - [x] 14.2 Create filtering data structures and logic
    - Create ColumnFilter enum (Text, Number, Date, Custom)
    - Create FilterConfig struct with HashMap<usize, ColumnFilter>
    - Create AutoFilter struct with range and config
    - Implement filter evaluation logic
    - _Requirements: 10.4, 10.5, 10.6, 10.7, 10.8_
  
  - [x] 14.3 Add sort and filter commands
    - Create sort_range Tauri command
    - Create apply_filter command
    - Create clear_filter command
    - Update Sheet to track filtered rows
    - _Requirements: 10.1, 10.4, 10.9_
  
  - [x] 14.4 Implement sort and filter UI
    - Add sort menu to column headers in Grid
    - Create multi-column sort dialog
    - Add filter dropdown menus to header rows
    - Implement filter selection interface
    - Update Grid to hide filtered rows
    - _Requirements: 10.1, 10.2, 10.4, 10.9_

- [x] 15. Implement charts and visualizations
  - [x] 15.1 Create chart data structures
    - Create ChartType enum (Column, Bar, Line, Pie, Scatter, Area, Donut)
    - Create ChartOptions struct (title, axis labels, legend, colors, stacked)
    - Create Chart struct (id, type, data_range, options, position, size)
    - Add charts: Vec<Chart> to Sheet
    - _Requirements: 11.1, 11.2, 11.3, 11.4, 11.5, 11.6, 11.7_
  
  - [x] 15.2 Add chart commands
    - Create create_chart command to add chart to sheet
    - Create update_chart command to modify chart properties
    - Create delete_chart command
    - Create get_chart_data command to extract data from range
    - _Requirements: 11.7, 11.10_
  
  - [x] 15.3 Integrate charting library in frontend
    - Add Chart.js or D3.js to package.json
    - Create Chart component wrapper
    - Render charts based on Chart data structure
    - Position charts on grid overlay
    - _Requirements: 11.1, 11.2, 11.3, 11.4, 11.5, 11.6_
  
  - [x] 15.4 Implement chart creation and customization UI
    - Create chart creation dialog with type selection
    - Add data range selector
    - Add customization controls (titles, labels, legends, colors)
    - Implement chart auto-update when source data changes
    - _Requirements: 11.8, 11.9, 11.10_

- [x] 16. Implement named ranges
  - [x] 16.1 Create named range data structures
    - Create NamedRange struct (name, range, scope)
    - Add named_ranges: HashMap<String, NamedRange> to Workbook
    - Support sheet-scoped and workbook-scoped ranges
    - _Requirements: 13.1, 13.5_
  
  - [x] 16.2 Add named range commands
    - Create create_named_range command
    - Create delete_named_range command
    - Create get_named_ranges command
    - Validate name uniqueness
    - _Requirements: 13.2, 13.4_
  
  - [x] 16.3 Update formula engine for named ranges
    - Modify parser to recognize named range identifiers
    - Add named range resolution in evaluator
    - Handle named ranges in dependency tracking
    - _Requirements: 13.3, 13.6_
  
  - [x] 16.4 Create name manager UI
    - Build name manager dialog
    - Add create/edit/delete controls
    - Display list of named ranges with definitions
    - _Requirements: 13.2, 13.4_

- [x] 17. Implement find and replace
  - [x] 17.1 Create search functionality
    - Implement find_cells function in Rust
    - Support searching in values and formulas
    - Support case-sensitive/insensitive search
    - Support whole word matching
    - Support regex patterns
    - _Requirements: 14.1, 14.2, 14.3, 14.4_
  
  - [x] 17.2 Add find and replace commands
    - Create find_in_sheet command
    - Create replace_in_cell command
    - Create replace_all command
    - Support search scope (current sheet, all sheets)
    - _Requirements: 14.5, 14.6, 14.7_
  
  - [x] 17.3 Create find and replace UI
    - Build find dialog with search options
    - Build replace dialog
    - Implement navigation between matches
    - Highlight found cells in Grid
    - Add keyboard shortcuts (Ctrl+F, Ctrl+H)
    - _Requirements: 14.5, 14.6, 14.7_

- [x] 18. Implement row and column operations
  - [x] 18.1 Create insert/delete commands
    - Create insert_rows command
    - Create insert_columns command
    - Create delete_rows command
    - Create delete_columns command
    - Implement formula reference adjustment logic
    - _Requirements: 17.1, 17.2, 17.3, 17.4, 17.8_
  
  - [x] 18.2 Create hide/unhide commands
    - Create hide_rows and unhide_rows commands
    - Create hide_columns and unhide_columns commands
    - Update Sheet to track hidden rows/columns
    - _Requirements: 17.5_
  
  - [x] 18.3 Create resize commands
    - Create set_row_height command
    - Create set_column_width command
    - Create auto_fit_rows and auto_fit_columns commands
    - _Requirements: 17.6, 17.7_
  
  - [x] 18.4 Add row/column operation UI
    - Add context menu to row/column headers
    - Add insert/delete options
    - Add hide/unhide options
    - Add resize handles to headers
    - Implement auto-fit on double-click
    - _Requirements: 17.1, 17.2, 17.3, 17.4, 17.5, 17.6, 17.7_

- [x] 19. Implement copy/paste and clipboard operations
  - [x] 19.1 Create clipboard data structure
    - Create ClipboardData struct (values, formulas, formats, range)
    - Add clipboard state to frontend
    - _Requirements: 15.1, 15.4_
  
  - [x] 19.2 Implement copy/cut/paste commands
    - Create copy_range command
    - Create cut_range command
    - Create paste_range command with options
    - Support paste special (values only, formulas only, formats only)
    - Support paste operations (transpose, add, subtract, multiply, divide)
    - _Requirements: 15.1, 15.2, 15.3, 15.4, 15.5_
  
  - [x] 19.3 Implement formula reference adjustment
    - Adjust relative references when pasting
    - Preserve absolute references ($A$1)
    - Preserve mixed references ($A1, A$1)
    - _Requirements: 15.6, 15.7_
  
  - [x] 19.4 Add clipboard UI
    - Add keyboard shortcuts (Ctrl+C, Ctrl+X, Ctrl+V)
    - Add paste special dialog
    - Show visual feedback for copied/cut range
    - _Requirements: 15.1, 15.2, 15.3_

- [x] 20. Implement undo/redo system
  - [x] 20.1 Integrate undo/redo with commands
    - Update all mutating commands to use Action pattern
    - Push actions to undo stack on execution
    - Clear redo stack when new action is performed
    - _Requirements: 16.2, 16.5_
  
  - [x] 20.2 Create undo/redo commands
    - Create undo command
    - Create redo command
    - Maintain history of at least 100 actions
    - _Requirements: 16.1, 16.5_
  
  - [x] 20.3 Add undo/redo UI
    - Add undo/redo buttons to toolbar
    - Add keyboard shortcuts (Ctrl+Z, Ctrl+Y)
    - Show undo/redo status in UI
    - _Requirements: 16.3, 16.4_

- [x] 21. Implement cell comments
  - [x] 21.1 Create comment data structures
    - Create Comment struct (author, timestamp, content)
    - Add comment field to CellMetadata
    - _Requirements: 18.1, 18.2, 18.5_
  
  - [x] 21.2 Add comment commands
    - Create add_comment command
    - Create edit_comment command
    - Create delete_comment command
    - Create get_comment command
    - _Requirements: 18.3, 18.4_
  
  - [x] 21.3 Implement comment UI
    - Show visual indicator for cells with comments
    - Display comment on hover or selection
    - Create comment editor dialog
    - Support multi-line comments
    - _Requirements: 18.2, 18.3, 18.4, 18.6_

- [x] 22. Implement freeze panes
  - [x] 22.1 Create freeze panes data structure
    - Create FreezePane struct (row, column)
    - Add freeze_panes field to Sheet
    - _Requirements: 19.1, 19.2, 19.3_
  
  - [x] 22.2 Add freeze panes commands
    - Create freeze_panes command
    - Create unfreeze_panes command
    - Support freeze top row, first column, custom position
    - _Requirements: 19.1, 19.2, 19.3, 19.4_
  
  - [x] 22.3 Update Grid rendering for frozen panes
    - Modify virtualization to keep frozen rows/columns visible
    - Update scroll behavior to maintain frozen areas
    - Add visual separator for frozen panes
    - _Requirements: 19.5_

- [x] 23. Implement cell and sheet protection
  - [x] 23.1 Create protection data structures  
    - Create Operation enum (SelectLockedCells, FormatCells, InsertRows, etc.)
    - Create SheetProtection struct (password_hash, allowed_operations)
    - Add locked field to CellMetadata
    - Add protection field to Sheet
    - _Requirements: 20.1, 20.2, 20.3_
  
  - [x] 23.2 Add protection commands
    - Create protect_sheet command with password
    - Create unprotect_sheet command
    - Create lock_cells and unlock_cells commands
    - _Requirements: 20.2, 20.5_
  
  - [x] 23.3 Implement protection enforcement
    - Check protection before allowing cell edits
    - Check allowed operations before executing commands
    - Return informative error messages
    - _Requirements: 20.4, 20.6_
  
  - [x] 23.4 Add protection UI
    - Create protect sheet dialog with password input
    - Add lock/unlock cell controls
    - Show protection status in UI
    - Display protection violation messages
    - _Requirements: 20.2, 20.5, 20.6_

- [x] 24. Implement import/export functionality
  - [x] 24.1 Add Excel import/export dependencies
    - Add calamine crate for reading Excel files
    - Add rust_xlsxwriter crate for writing Excel files
    - Add csv crate for CSV handling
    - _Requirements: 21.1, 21.2, 21.3, 21.4_
  
  - [x] 24.2 Implement Excel import
    - Create import_excel function using calamine
    - Parse .xlsx and .xls files
    - Extract sheets, cells, formulas, formatting
    - Convert to internal Workbook structure
    - _Requirements: 21.1, 21.6, 21.7_
  
  - [x] 24.3 Implement Excel export
    - Create export_excel function using rust_xlsxwriter
    - Write sheets, cells, formulas, formatting to .xlsx
    - Preserve structure and formatting
    - _Requirements: 21.2, 21.6_
  
  - [x] 24.4 Implement CSV import/export
    - Create import_csv and export_csv functions
    - Support configurable delimiters
    - Handle proper escaping
    - _Requirements: 21.3, 21.4_
  
  - [x] 24.5 Add import/export commands and UI
    - Create import_file and export_file Tauri commands
    - Add file open/save dialogs using Tauri dialog API
    - Add format selection options
    - _Requirements: 21.1, 21.2, 21.3, 21.4_

- [x] 25. Implement keyboard navigation and shortcuts
  - [x] 25.1 Implement cell navigation
    - Arrow key navigation already implemented in Grid component
    - Tab/Shift+Tab for horizontal navigation already implemented
    - Enter/Shift+Enter for vertical navigation already implemented
    - Ctrl+Arrow for jumping to data boundaries already implemented
    - Ctrl+Home and Ctrl+End for sheet boundaries already implemented
    - Page Up/Page Down for vertical scrolling already implemented
    - _Requirements: 23.1, 23.2, 23.3, 23.4, 23.5_
  
  - [x] 25.2 Implement editing shortcuts
    - F2 for edit mode, Escape for cancel already implemented in Grid
    - Ctrl+B, Ctrl+I, Ctrl+U for formatting shortcuts already implemented
    - Delete key to clear cell contents already implemented
    - Ctrl+D to fill down, Ctrl+R to fill right already implemented
    - _Requirements: 23.6, 23.7, 23.8, 23.9_

- [x] 26. Implement cell selection and multi-selection
  - [x] 26.1 Implement selection state management
    - CellSelection type already exists in types.ts
    - Selection state already implemented in Grid component
    - Selected cells, ranges tracked in Grid state
    - Selection context for copy/paste operations already implemented
    - _Requirements: 24.1, 24.2, 24.3, 24.4, 24.5, 24.6_
  
  - [x] 26.2 Implement selection interactions in Grid
    - Single cell selection with mouse click already implemented
    - Range selection with click and drag already implemented
    - Shift+Click for extending selection already implemented
    - Ctrl+Click for non-contiguous selection already implemented
    - Row/column selection by clicking headers already implemented
    - Ctrl+A for select all already implemented
    - Selection during keyboard navigation already implemented
    - _Requirements: 24.1, 24.2, 24.3, 24.4, 24.5, 24.6_
  
    - [x] 26.3 Add visual selection feedback
    - Visual highlighting for selected cells already implemented with distinct styling
    - Selection border around selected range already implemented (2px solid #0078d4 for full selection, #005a9e for partial)
    - Selected row/column headers already highlighted
    - Fill handle for autofill operations already rendered in Grid
    - _Requirements: 24.7, 24.8_
w
- [ ] 27. Implement autofill and smart fill
  - [x] 27.1 Implement autofill commands in commands.rs
    - Autofill logic already exists in src-tauri/src/formula/autofill.rs (AutofillEngine with FillPattern detection)
    - Commands registered in main.rs: fill_range, autofill_cells, fill_range_with_type but NOT implemented
    - Implement fill_range command accepting sheet_id, start_row, start_col, end_row, end_col, direction
    - Implement autofill_cells command accepting sheet_id, source_range, target_range
    - Implement fill_range_with_type command accepting sheet_id, range, fill_type (Copy, Series, FormattingOnly, ValuesOnly)
    - Use AutofillEngine from autofill.rs to detect patterns (numeric sequences, date sequences, text patterns)
    - Support fill directions: Down, Right, Up, Left (create FillDirection enum)
    - Adjust relative formula references during fill (A1 -> A2, B1 -> B2)
    - Preserve absolute references ($A$1 stays $A$1) and mixed references ($A1, A$1)
    - Handle edge cases: empty cells, error values, merged cells
    - _Requirements: 25.1, 25.2, 25.3, 25.4, 25.6, 25.7_
  
  - [x] 27.2 Implement fill handle drag behavior in Grid
    - Fill handle visual indicator already exists in Grid component
    - Implement drag behavior for fill handle (mousedown, mousemove, mouseup handlers)
    - Call fill_range command on drag completion with detected range
    - Show fill options menu after fill operation (copy cells, fill series, fill formatting only)
    - Update keyboard shortcuts (Ctrl+D, Ctrl+R) to call backend fill_range commands
    - _Requirements: 25.5, 25.7_

- [ ] 28. Implement workbook-level operations
  - [x] 28.1 Add sheet management commands in Rust backend
    - Sheet structure already exists in data.rs with tab_color and hidden fields
    - get_all_sheets command already implemented and returns SheetMetadata with hidden and tab_color
    - Commands registered in main.rs but NOT implemented: rename_sheet, reorder_sheets, duplicate_sheet, hide_sheet, unhide_sheet, set_sheet_tab_color
    - Implement rename_sheet command with validation (check for duplicate names, not empty, max 31 characters)
    - Implement reorder_sheets command accepting sheet_ids in new order (Vec<String>)
    - Implement duplicate_sheet command (deep clone sheet with all cells, formats, charts, named ranges, protection, new unique ID)
    - Implement hide_sheet command (ensure at least one visible sheet remains, return error if trying to hide last visible sheet)
    - Implement unhide_sheet command accepting sheet_id
    - Implement set_sheet_tab_color command accepting sheet_id and color hex string (e.g., "#FF5733")
    - Update active_sheet index when sheets are reordered (maintain reference to same sheet)
    - Update Workbook structure if needed to track sheet order
    - _Requirements: 30.1, 30.2, 30.3, 30.4, 30.5_
  
  - [x] 28.2 Implement formula reference updates for sheet operations
    - Update formulas when sheets are renamed (Sheet1!A1 -> NewName!A1)
    - Parse all formulas in workbook to find sheet references
    - Handle cross-sheet references in all formulas (iterate through all sheets)
    - Update named ranges that reference renamed sheets
    - Update chart data ranges when sheets are renamed
    - Update conditional format formulas with sheet references
    - Create helper function update_sheet_references(old_name, new_name)
    - Handle quoted sheet names with spaces or special characters
    - _Requirements: 30.7_
  
  - [x] 28.3 Enhance Tabs component UI
    - Tabs component already exists in src/components/Tabs.tsx
    - Add double-click to rename functionality with inline editing (input field replaces tab label)
    - Add drag-and-drop for reordering sheets using react-beautiful-dnd or @dnd-kit/core
    - Add context menu with options: rename, duplicate, hide/unhide, delete, set color
    - Add tab color picker in context menu (color input or preset palette with common colors)
    - Show hidden sheets in a separate dropdown menu or context menu option
    - Add visual indicator for hidden sheets (grayed out or italic in dropdown)
    - Apply tab color as border or background color on tab
    - Call backend commands when user performs actions
    - _Requirements: 30.1, 30.2, 30.3, 30.4, 30.5_

- [ ] 29. Implement core UI enhancements
  - [x] 29.1 Enhance formula bar component
    - FormulaBar component already exists in src/components/FormulaBar.tsx
    - Add function autocomplete dropdown that appears when typing function names
    - Filter function list based on typed characters (use FunctionRegistry from backend)
    - Add function help tooltips showing syntax and description on hover or selection
    - Add formula syntax highlighting for better readability (color code functions, operators, references)
    - Support multi-line formula editing for complex formulas (expand textarea height)
    - Add expand/collapse button for long formulas (toggle between single-line and multi-line)
    - Fetch function list from backend (create get_function_list command if needed)
    - _Requirements: 1.1_
  
  - [x] 29.2 Create status bar component
    - Create new StatusBar component in src/components/StatusBar.tsx
    - Show calculation status (Ready, Calculating, Error)
    - Show selected cell count and aggregate functions (Sum, Average, Count)
    - Show current cell position (row/column)
    - Show save status (Saved, Unsaved changes, Saving...)
    - Show zoom level control
    - Integrate with App.tsx layout
    - _Requirements: 33.6, 34.5_
  
  - [x] 29.3 Enhance Grid component context menus
    - Grid component already exists with extensive functionality
    - Enhance existing cell context menu with more options (copy, paste, paste special, insert, delete, format, add comment)
    - Row/column header context menus already partially implemented, add missing options
    - Add visual indicators for comments (small red triangle in top-right corner of cell)
    - Add visual indicators for errors (small green triangle in top-left corner of cell)
    - Add visual indicators for formulas (subtle different background color or small fx icon)
    - Improve cell rendering performance with React.memo memoization for cell components
    - Add support for displaying formatted number values (currency symbols, percentage signs, thousand separators)
    - Apply number format from CellFormat when rendering cell values
    - _Requirements: 18.2, 1.8_

- [ ] 30. Implement performance optimizations
  - [x] 30.1 Optimize calculation engine in Rust
    - Lazy evaluation partially implemented (evaluate_lazy method exists in evaluator)
    - Add memoization cache HashMap for expensive function results (key: formula hash, value: result)
    - Implement dirty flag system for incremental recalculation (add dirty: bool to Cell)
    - Mark cells as dirty when their dependencies change
    - Only recalculate dirty cells during recalculation pass
    - rayon already imported and used for parallel processing in commands.rs
    - Add calculation throttling for large workbooks using tokio timers
    - Implement recalculate_workbook_throttled command with debouncing
    - Progress tracking infrastructure already implemented (ProgressTracker), integrate with long calculations
    - _Requirements: 33.1, 33.5_
  
  - [x] 30.2 Optimize rendering in Grid component
    - Virtualization already implemented using @tanstack/react-virtual
    - Verify and tune virtualization parameters (overscan, estimateSize)
    - Implement debouncing for rapid cell updates using lodash.debounce or custom hook
    - Optimize cell rendering with React.memo for individual cell components
    - Consider canvas rendering for large visible ranges (>1000 visible cells)
    - Implement progressive rendering for initial load (render in chunks)
    - Batch state updates using React.startTransition for non-urgent updates
    - _Requirements: 33.3_
  
  - [x] 30.3 Optimize memory usage
    - Sparse storage already implemented (BTreeMap for cells in Rust backend)
    - Verify sparse storage is working efficiently (only non-empty cells stored)
    - Implement string interning for repeated values (use HashMap<String, Arc<String>>)
    - Add lazy loading for inactive sheets (only load active sheet data to frontend)
    - Implement cell value compression for large datasets (gzip for serialization)
    - Add memory usage monitoring and warnings (track cell count, data size)
    - Create get_memory_stats command to report memory usage
    - _Requirements: 33.2, 33.4_
  
  - [x] 30.4 Add progress indicators and responsiveness
    - Show progress bar for long-running operations (>1 second) using modal or toast
    - Keep UI responsive during calculations with async processing (use tokio spawn)
    - Add loading states to all Tauri commands in frontend (useState for loading flags)
    - Add cancellation support for long operations (use tokio CancellationToken)
    - Show calculation progress in status bar when StatusBar component is implemented
    - Create ProgressDialog component for long operations with cancel button
    - Integrate ProgressTracker from backend with frontend progress display
    - _Requirements: 33.6, 33.7_

- [ ] 31. Implement autosave and file persistence
  - [x] 31.1 Create native file format for storage
    - Commands registered in main.rs but NOT implemented: save_workbook, load_workbook, autosave_workbook
    - NativeFormatHandler and VersionManager already exist in import_export.rs module
    - Define .kss file format (Kiro SpreadSheet) using JSON with serde_json
    - Workbook and Sheet structures already have Serialize/Deserialize derives
    - Implement save_workbook command in commands.rs calling NativeFormatHandler::save
    - Implement load_workbook command calling NativeFormatHandler::load
    - Include all data: cells, formulas, formats, charts, named ranges, protection, page setup, sparklines, hyperlinks
    - Add file_version field to Workbook struct (e.g., "1.0.0") for future compatibility
    - Add compression support using flate2 crate (gzip compression for large files)
    - Add current_file_path field to Workbook struct to track save location
    - Handle file I/O errors gracefully (return Result<(), String>)
    - _Requirements: 34.1, 34.2, 34.3_
  
  - [x] 31.2 Implement autosave system in Rust backend
    - Implement autosave_workbook command (registered but not implemented)
    - Use tokio::spawn to create background autosave task
    - Use tokio::time::interval for periodic saves (default 60 seconds)
    - Save to recovery file in temp directory: std::env::temp_dir().join("nexus_sheets_recovery.kss")
    - Add unsaved_changes: bool field to Workbook struct
    - Only autosave if unsaved_changes is true
    - Set unsaved_changes to true on any cell update command
    - Set unsaved_changes to false after successful save
    - Store autosave task handle in global state (Arc<Mutex<Option<JoinHandle>>>)
    - Create stop_autosave command to cancel background task
    - Add autosave_enabled and autosave_interval fields to Workbook
    - _Requirements: 34.1, 34.2_
  
  - [x] 31.3 Implement crash recovery
    - Create check_recovery_files command to scan temp directory on app launch
    - Use std::fs::read_dir to find .kss.recovery files
    - Return Vec<RecoveryFileInfo> with path, timestamp, original_file_path
    - Create load_recovery_file command accepting recovery file path
    - Show RecoveryDialog in App.tsx on mount if recovery files exist (useEffect)
    - Create RecoveryDialog component with list of recovery files and actions (recover, discard, ignore)
    - Clean up recovery files after successful recovery or dismissal (std::fs::remove_file)
    - Store recovery metadata in .kss.recovery.meta JSON file (original path, timestamp, workbook name)
    - Parse metadata when checking recovery files
    - _Requirements: 34.3_
  
  - [x] 31.4 Add manual save functionality
    - Implement save_workbook command (save to current_file_path if set, otherwise prompt for path)
    - Create save_workbook_as command accepting file_path parameter
    - Use Tauri dialog API: tauri::api::dialog::FileDialogBuilder for save/open dialogs
    - Update current_file_path in Workbook after save
    - Set unsaved_changes to false after successful save
    - Add keyboard shortcut (Ctrl+S) in App.tsx using useEffect with keydown event listener
    - Update window title with filename and unsaved indicator (*) using tauri::Window::set_title
    - Display save status in UI (show "Saved" or "Unsaved changes" message)
    - Handle errors gracefully (show error dialog if save fails)
    - _Requirements: 34.4, 34.5_
    
  - [x] 31.5 Implement version history
    - VersionManager already exists in import_export.rs module
    - get_version_history command already registered in main.rs
    - Implement get_version_history command calling VersionManager::list_versions
    - Create .versions subfolder next to saved file using std::fs::create_dir_all
    - On each manual save, copy current file to .versions with timestamp: filename_YYYYMMDD_HHMMSS.kss
    - Maintain maximum 10 versions (delete oldest when limit exceeded)
    - Store version metadata in .meta JSON files (timestamp, user from std::env::var("USER"), description)
    - Create load_version command to restore from specific version
    - Create VersionHistoryDialog component in src/components/ with version list and restore button
    - Display version timestamp, user, and description in dialog
    - _Requirements: 34.6_

- [ ] 32. Implement pivot tables
  - [x] 32.1 Create pivot table data structures in Rust
    - Pivot table types NOT found in data.rs - need to be created
    - Create PivotTable struct with id, name, source_range, row_fields, column_fields, value_fields, filter_fields
    - Create PivotField struct with name, field_type (Row | Column | Value | Filter), grouping_options
    - Create ValueField struct with source_column, aggregation_type, display_name
    - Create AggregationType enum (Sum, Count, Average, Min, Max, StdDev, Var)
    - Create GroupingOptions struct for date grouping (years, quarters, months, days) and number grouping (intervals)
    - Add pivot_tables: Vec<PivotTable> field to Sheet structure
    - Add Serialize and Deserialize derives to all pivot table structs
    - _Requirements: 12.1, 12.2, 12.3_
  
  - [x] 32.2 Implement pivot table calculation engine in Rust
    - Create pivot_table module in src-tauri/src/ (pivot_table.rs and mod.rs entry)
    - Create PivotTableBuilder struct that processes source data range
    - Implement grouping logic for row and column fields (create groups HashMap)
    - Implement aggregation calculations for value fields (sum, count, avg, min, max, stddev, var)
    - Support date grouping (years, quarters, months, days) using chrono crate
    - Support number range grouping with custom intervals (e.g., 0-10, 10-20)
    - Generate pivot table output as cell data in target range (2D grid of results)
    - Handle empty cells and error values in source data (skip or treat as zero)
    - Create helper functions for extracting unique values and building cross-tabulation
    - _Requirements: 12.2, 12.3, 12.4, 12.5_
  
  - [x] 32.3 Add pivot table commands
    - Create create_pivot_table command accepting source range, fields, target location
    - Create update_pivot_table command for modifying pivot table configuration
    - Create refresh_pivot_table command to recalculate with current data
    - Create delete_pivot_table command
    - Create get_pivot_tables command returning all pivot tables for a sheet
    - Register commands in main.rs
    - _Requirements: 12.1, 12.8_
  
  - [x] 32.4 Implement pivot table UI
    - Create PivotTableDialog component in src/components/
    - Add field selection interface with drag and drop (react-beautiful-dnd)
    - Add field list showing available columns from source data
    - Add drop zones for row fields, column fields, value fields, filter fields
    - Add aggregation function selector dropdown for value fields
    - Add grouping options panel (date intervals, number ranges)
    - Add filtering controls for filter fields
    - Add sorting controls for row/column fields
    - Display pivot table results in grid (read-only cells)
    - Add refresh button to update pivot table with current data
    - _Requirements: 12.1, 12.6, 12.7, 12.8_

- [x] 33. Implement array formulas and dynamic arrays
  - [x] 33.1 Extend formula engine for array support
    - CellValue::Array variant already exists in evaluator
    - Array arithmetic operations already implemented in evaluator
    - Array comparison operations already supported
    - Array-to-scalar and scalar-to-array operations already handled
    - _Requirements: 27.1, 27.4_
  
  - [x] 33.2 Implement dynamic array spilling
    - SpillRange struct already exists in data.rs
    - spill_ranges HashMap already added to Sheet structure
    - has_spill_conflict, clear_spill_range, set_spill_range methods already implemented
    - clear_spilled_cells method already implemented
    - SpillError (#SPILL!) already defined in FormulaError enum
    - _Requirements: 27.2, 27.5, 27.6_
  
  - [x] 33.3 Implement array functions
    - [x] SORT function already implemented in functions.rs
    - [x] FILTER function already implemented in functions.rs
    - [x] UNIQUE function already implemented in functions.rs
    - [x] SEQUENCE function already implemented in functions.rs
    - [ ] Implement TRANSPOSE function in src-tauri/src/formula/functions.rs
    - Accept single argument (2D array or range reference)
    - Swap rows and columns: result[col][row] = input[row][col]
    - Return CellValue::Array with transposed data
    - Handle single row/column arrays (convert row to column, column to row)
    - Register function in FunctionRegistry
    - _Requirements: 27.3_
  
  - [x] 33.4 Add array formula UI support
    - Display spill ranges with visual indicators (blue border around spilled cells) in Grid
    - Show #SPILL! errors when spill is blocked (display error value in cell)
    - Handle array formula entry (Ctrl+Shift+Enter for legacy arrays if needed)
    - Update grid rendering to fetch and display spilled array values
    - Prevent editing of spilled cells (only source cell editable, show message on attempt)
    - Add visual distinction for spilled cells (lighter background or border)
    - Fetch spill range information from backend when rendering cells
    - _Requirements: 27.6, 27.7_

- [ ] 34. Implement sparklines
  - [x] 34.1 Create sparkline data structures in Rust backend
    - Sparkline types already defined in src/types.ts (TypeScript frontend)
    - Create Sparkline struct in src-tauri/src/data.rs with data_range, sparkline_type, options fields
    - Create SparklineType enum (Line, Column, WinLoss) in data.rs
    - Create SparklineOptions struct with line_color, fill_color, negative_color, high_point_color, low_point_color, show_markers, axis_color
    - Add sparkline field to CellMetadata struct (Option<Sparkline>)
    - Add Serialize and Deserialize derives to all sparkline structs
    - _Requirements: 28.1, 28.2, 28.3_
  
  - [x] 34.2 Implement sparkline commands in commands.rs
    - Commands are registered in main.rs but NOT implemented in commands.rs
    - Implement add_sparkline command accepting sheet_id, row, col, data_range, sparkline_type, options
    - Implement update_sparkline command for modifying sparkline configuration
    - Implement delete_sparkline command accepting sheet_id, row, col
    - Implement get_sparkline_data command to extract data from range (parse range, get cell values, convert to Vec<f64>)
    - Store sparkline in cell.metadata.sparkline field
    - Handle range parsing and validation (ensure valid cell references)
    - Return sparkline data as Vec<f64> for rendering
    - _Requirements: 28.1, 28.2, 28.3_
  
  - [x] 34.3 Implement sparkline rendering in Grid
    - Sparkline component already implemented in src/components/Sparkline.tsx
    - Line sparklines rendering using SVG already implemented
    - Column sparklines rendering using SVG already implemented
    - Win/loss sparklines rendering using SVG already implemented
    - Color customization (line color, fill color, negative color) already implemented
    - High/low points with markers already implemented
    - Negative values with different color already implemented
    - Sparklines rendered inline within cells (Grid integration exists)
    - Grid component already calls get_sparkline_data and renders Sparkline component
    - _Requirements: 28.1, 28.2, 28.3, 28.4, 28.5_
  
  - [x] 34.4 Add sparkline auto-update with dependency tracking
    - Integrate sparklines with dependency graph system
    - When sparkline is added, register dependencies for all cells in data_range
    - When cells in data_range change, mark sparkline cell for re-render
    - Implement get_affected_sparklines helper function to find sparklines referencing changed cells
    - Update sparkline data automatically when source data changes
    - Call get_sparkline_data on cell updates to refresh sparkline rendering
    - _Requirements: 28.6_

- [ ] 35. Implement hyperlinks
  - [x] 35.1 Create hyperlink data structures
    - Hyperlink struct with HyperlinkType enum already exists in data.rs
    - Supports URL, email, cell reference, and sheet reference types
    - Already added to CellMetadata
    - _Requirements: 29.1, 29.2, 29.3, 29.4_
  
  - [x] 35.2 Add hyperlink commands
    - add_hyperlink Tauri command implemented in commands.rs
    - edit_hyperlink command implemented
    - remove_hyperlink command implemented
    - get_hyperlink command implemented
    - Commands registered in main.rs
    - _Requirements: 29.6_
  
  - [x] 35.3 Implement hyperlink UI in Grid
    - HyperlinkDialog component already exists
    - Hyperlink click handling already implemented in Grid
    - Add distinct styling (blue color, underlined text) for cells with hyperlinks in Grid rendering
    - Add tooltip on hover showing link destination (use title attribute or custom tooltip)
    - Complete cell reference navigation (parse cell address and scroll to target cell)
    - Implement sheet reference navigation (switch active sheet and navigate to cell)
    - External URL opening already implemented (uses window.open)
    - Add visual indicator in cell (small link icon or underline)
    - _Requirements: 29.5, 29.6, 29.7_

  - [ ] 36. Implement printing and page layout
  - [x] 36.1 Create page layout data structures in Rust
    - PageSetup struct with orientation, size, margins already exists in data.rs
    - PageSize enum (A3, A4, A5, Letter, Legal, Tabloid, Custom) already exists
    - Margins struct with top, bottom, left, right values already exists
    - HeaderFooter struct with left, center, right sections and formatting already exists
    - page_setup field already added to Sheet structure with default implementation
    - _Requirements: 22.1, 22.2, 22.3, 22.4, 22.5_
  
  - [x] 36.2 Add page layout commands
    - Commands registered in main.rs: get_page_setup, print_sheet but NOT implemented
    - PageSetup struct already exists in data.rs with all fields
    - Implement get_page_setup command returning Sheet.page_setup (already exists in Sheet struct)
    - Create set_page_orientation command accepting sheet_id and PageOrientation ("Portrait" | "Landscape")
    - Create set_page_size command accepting sheet_id and PageSize enum (A3, A4, A5, Letter, Legal, Tabloid, Custom)
    - Create set_margins command accepting sheet_id and Margins struct (top, bottom, left, right in inches)
    - Create set_header_footer command accepting sheet_id, HeaderFooter struct with dynamic fields
    - Support dynamic fields in header/footer: {PAGE}, {PAGES}, {DATE}, {TIME}, {FILE}, {SHEET}
    - Create set_print_area command accepting sheet_id and range string (e.g., "A1:Z100")
    - Create set_scaling command accepting sheet_id, scaling_type (Percentage | FitToPages), and values
    - Create set_repeat_rows_columns command accepting sheet_id, repeat_rows (e.g., "1:2"), repeat_cols (e.g., "A:B")
    - Update Sheet.page_setup field when commands are called
    - Validate inputs (margins >= 0, scaling 10-400%, valid range strings)
    - _Requirements: 22.1, 22.2, 22.3, 22.4, 22.5, 22.6, 22.7_
  
  - [x] 36.3 Implement print preview UI
    - PrintPreview component implemented in src/components/PrintPreview.tsx
    - Renders pages with margins and layout
    - Shows headers and footers with dynamic fields
    - Displays page numbers
    - Zoom controls implemented (25% to 200%)
    - Page navigation controls implemented
    - _Requirements: 22.8_
  
  - [x] 36.4 Implement print functionality
    - print_sheet command registered in main.rs but NOT implemented
    - Implement print_sheet command accepting sheet_id
    - Generate HTML string with print-ready layout (table with cells, proper styling)
    - Apply page layout settings: orientation, size, margins from Sheet.page_setup
    - Calculate page breaks based on print_area and page size
    - Add CSS @page rules for margins, size, orientation
    - Add CSS @media print rules for proper printing
    - Replace dynamic fields in header/footer: {PAGE}, {PAGES}, {DATE}, {TIME}, {FILE}, {SHEET}
    - Repeat header rows/columns on each page using CSS (thead with page-break-inside: avoid)
    - Return HTML string to frontend
    - In frontend, open print dialog using window.print() with generated HTML
    - Support print to PDF using browser's print to PDF feature
    - Add print preview button that opens PrintPreview component before printing
    - _Requirements: 22.1, 22.2, 22.3, 22.4, 22.5, 22.6, 22.7, 22.8_

- [ ] 37. Implement data analysis tools
  - [x] 37.1 Implement goal seek algorithm and command
    - GoalSeekParams and GoalSeekResult types already defined in src/types.ts (TypeScript)
    - GoalSeekDialog UI component already exists in src/components/GoalSeekDialog.tsx
    - Create GoalSeekParams and GoalSeekResult structs in data.rs matching TypeScript types
    - Create goal_seek Tauri command accepting sheet_id, target_cell_row, target_cell_col, target_value, changing_cell_row, changing_cell_col
    - Implement iterative solving algorithm (bisection method for reliability or Newton-Raphson for speed)
    - Set maximum iterations (1000) and tolerance (0.0001)
    - On each iteration: set changing_cell value, recalculate target_cell, check if close to target_value
    - Return GoalSeekResult with solution value, achieved_value, iterations, success flag
    - Handle convergence failures (return success: false with error message)
    - Add bounds checking to prevent infinite loops
    - Register command in main.rs
    - _Requirements: 26.1_
  
  - [x] 37.2 Implement data tables calculation
    - DataTableParams, DataTableInputType, and DataTableResult types already defined in src/types.ts
    - DataTableDialog UI component already exists in src/components/DataTableDialog.tsx
    - Create matching structs in data.rs (DataTableParams, DataTableResult, DataTableInputType enum)
    - Create calculate_data_table command accepting sheet_id and DataTableParams
    - Implement one-variable table: iterate through input_values, set input_cell, evaluate result_cell
    - Implement two-variable table: nested iteration for both input dimensions
    - Return 2D array of results (Vec<Vec<f64>>) for display in grid
    - Handle formula errors gracefully (store error values as NaN or special marker)
    - Register command in main.rs
    - _Requirements: 26.2_
  
  - [x] 37.3 Implement scenario manager
    - Scenario, ScenarioCell, ScenarioSummary, and ScenarioResult types already defined in src/types.ts
    - ScenarioManager UI component already exists in src/components/ScenarioManager.tsx
    - Create matching structs in data.rs (Scenario, ScenarioCell, ScenarioResult)
    - Add scenarios: Vec<Scenario> field to Sheet structure
    - Create add_scenario command accepting sheet_id, name, changing_cells, comment
    - Create edit_scenario command accepting sheet_id, scenario_name, updated fields
    - Create delete_scenario command accepting sheet_id, scenario_name
    - Create apply_scenario command to set scenario cell values in sheet
    - Create get_scenarios command returning Vec<Scenario> for sheet
    - Create generate_scenario_summary command creating comparison report (ScenarioSummary)
    - Register all commands in main.rs
    - _Requirements: 26.3_
  
  - [x] 37.4 Implement statistical analysis tools
    - DescriptiveStatistics, CorrelationResult, CovarianceResult, RegressionResult types already defined in src/types.ts
    - Create matching structs in data.rs with Serialize/Deserialize
    - Create calculate_descriptive_statistics command accepting sheet_id, data_range
    - Implement algorithms: mean (sum/count), median (sort and find middle), mode (frequency map), std_dev (sqrt of variance)
    - Calculate quartiles using percentile algorithm (25th, 50th, 75th percentiles)
    - Create calculate_correlation command accepting sheet_id, data_ranges (Vec<String>)
    - Implement Pearson correlation coefficient: r = Σ((x-x̄)(y-ȳ)) / √(Σ(x-x̄)²Σ(y-ȳ)²)
    - Return correlation matrix (n×n) for n data ranges
    - Create calculate_covariance command with similar structure
    - Create calculate_regression command accepting sheet_id, x_range, y_range
    - Implement linear regression using least squares: slope = Σ((x-x̄)(y-ȳ)) / Σ(x-x̄)², intercept = ȳ - slope*x̄
    - Calculate r-squared, standard error, residuals
    - Create StatisticalAnalysisDialog component in src/components/ with range selection and output display
    - Register all commands in main.rs
    - _Requirements: 26.4, 26.5, 26.6_



- [ ] 38. Implement accessibility features
  - [x] 38.1 Add screen reader support to Grid component
    - Accessibility commands already registered in main.rs: get_cell_accessibility_info, get_sheet_accessibility_summary, get_keyboard_navigation_help, set_accessibility_mode
    - Commands likely NOT fully implemented - verify and complete implementation
    - Implement get_cell_accessibility_info command returning cell address, value, formula, format description
    - Implement get_sheet_accessibility_summary command returning sheet stats (row count, col count, formula count)
    - Implement get_keyboard_navigation_help command returning list of keyboard shortcuts
    - Implement set_accessibility_mode command to enable/disable accessibility features
    - Add role="grid" to main grid container element in Grid.tsx
    - Add role="row" to each row element in virtualized rendering
    - Add role="gridcell" to each cell element
    - Add aria-label to cells with cell address and value (e.g., "Cell A1, value 100")
    - Add aria-selected="true" to selected cells, aria-selected="false" to others
    - Create aria-live="polite" region for announcements (hidden div for screen readers)
    - Announce cell values and formulas on selection change using aria-live region
    - Announce calculation status changes (calculating, ready, error) in aria-live region
    - Add aria-label to all toolbar buttons and controls in FormatToolbar and other components
    - Test with NVDA (Windows) and VoiceOver (macOS)
    - _Requirements: 35.1, 35.3, 35.4_
  
  - [x] 38.2 Add high contrast theme support
    - Create high contrast color scheme in styles.css with CSS variables
    - Define colors with 7:1 contrast ratio for text (WCAG AAA compliance)
    - Add theme state to App.tsx (light, dark, high-contrast) using useState
    - Add theme toggle button in toolbar or settings menu
    - Apply theme classes to all components (Grid, Tabs, FormatToolbar, etc.)
    - Test with Windows High Contrast mode to ensure compatibility
    - Support system theme preferences using prefers-contrast media query
    - Ensure all visual indicators work in high contrast mode (selection, borders, icons)
    - Persist theme preference in localStorage
    - _Requirements: 35.2_
  
  - [x] 38.3 Add customizable font sizes
    - Add font size state to App.tsx (small: 12px, medium: 14px, large: 16px, extra-large: 18px)
    - Add font size selector in settings menu or toolbar dropdown
    - Apply font size to grid cells via CSS variable (--cell-font-size)
    - Apply font size to all UI elements (toolbar, formula bar, tabs) via CSS variables
    - Ensure row heights adjust automatically to font size (update ROW_HEIGHT constant dynamically)
    - Ensure column widths accommodate larger text (update auto-fit logic)
    - Add zoom control in status bar (75%, 100%, 125%, 150%, 200%) when StatusBar is implemented
    - Persist font size preference in localStorage
    - Update Grid virtualization parameters when font size changes
    - _Requirements: 35.5_
  
  - [x] 38.4 Ensure WCAG 2.1 Level AA compliance
    - Audit all UI elements for accessibility issues using axe DevTools or similar
    - Ensure all interactive elements are keyboard accessible (buttons, inputs, menus)
    - Ensure focus indicators are visible (2px outline minimum, high contrast)
    - Add skip links for navigation (skip to grid, skip to toolbar) at top of page
    - Ensure all images have alt text (if any images are used)
    - Ensure all form inputs have associated labels (use label element or aria-label)
    - Test with screen readers (NVDA on Windows, VoiceOver on macOS)
    - Test keyboard-only navigation (Tab, Shift+Tab, Arrow keys, Enter, Escape)
    - Fix any identified accessibility issues from audit
    - Document accessibility features in help dialog or README
    - Verify color contrast ratios meet WCAG AA standards (4.5:1 for normal text)
    - _Requirements: 35.6_
