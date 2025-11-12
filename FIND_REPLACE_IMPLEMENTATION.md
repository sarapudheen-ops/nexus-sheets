# Find and Replace Implementation Summary

## Overview
Implemented comprehensive find and replace functionality for the spreadsheet application, including backend search logic, Tauri commands, and a full-featured UI dialog.

## Backend Implementation (Rust)

### Data Structures (src-tauri/src/data.rs)

1. **SearchOptions** - Configuration for search behavior:
   - `case_sensitive`: Boolean for case-sensitive matching
   - `whole_word`: Boolean for whole word matching
   - `use_regex`: Boolean to enable regex patterns
   - `search_formulas`: Boolean to search in formulas vs display values
   - `search_scope`: Enum (CurrentSheet | AllSheets)

2. **SearchResult** - Result structure containing:
   - `sheet_id`: ID of the sheet containing the match
   - `sheet_name`: Name of the sheet
   - `row`: Row index of the match
   - `col`: Column index of the match
   - `value`: Display value of the cell
   - `formula`: Optional formula if cell contains one

### Sheet Methods

1. **find_cells()** - Search within a single sheet:
   - Parameters: search_text, search_in_values, search_in_formulas, case_sensitive, whole_word, use_regex
   - Returns: Vec<(usize, usize)> - List of (row, col) tuples
   - Supports:
     - Regex pattern matching
     - Whole word matching
     - Case-sensitive/insensitive search
     - Searching in values and/or formulas

2. **matches_whole_word_static()** - Helper for whole word matching:
   - Splits text by non-alphanumeric characters
   - Compares each word for exact match

### Workbook Methods

1. **find_cells()** - Search with SearchOptions (alternative interface):
   - Uses SearchOptions struct for configuration
   - Returns Vec<SearchResult> with full result details
   - Supports current sheet or all sheets scope

2. **find_in_all_sheets()** - Search across all sheets:
   - Parameters: same as Sheet::find_cells()
   - Returns: Vec<(String, usize, usize)> - List of (sheet_id, row, col) tuples
   - Iterates through all sheets and aggregates results

## Tauri Commands (src-tauri/src/commands.rs)

### Find Commands

1. **find_in_sheet** - Find matches in a specific sheet:
   ```rust
   fn find_in_sheet(
       sheet_id: String,
       search_text: String,
       search_in_values: Option<bool>,
       search_in_formulas: Option<bool>,
       case_sensitive: Option<bool>,
       whole_word: Option<bool>,
       use_regex: Option<bool>,
   ) -> Result<Vec<FindResult>, String>
   ```

2. **find_in_workbook** - Find matches across all sheets:
   ```rust
   fn find_in_workbook(
       search_text: String,
       search_in_values: Option<bool>,
       search_in_formulas: Option<bool>,
       case_sensitive: Option<bool>,
       whole_word: Option<bool>,
       use_regex: Option<bool>,
   ) -> Result<Vec<FindResult>, String>
   ```

### Replace Commands

1. **replace_in_cell** - Replace content in a specific cell:
   ```rust
   fn replace_in_cell(
       sheet_id: String,
       row: usize,
       col: usize,
       new_value: String,
   ) -> Result<(), String>
   ```
   - Preserves cell metadata (formatting, validation, etc.)
   - Handles both formulas and values
   - Re-evaluates formulas if needed

2. **replace_all** - Replace all matches in scope:
   ```rust
   fn replace_all(
       sheet_id: Option<String>,
       search_text: String,
       replace_text: String,
       search_in_values: Option<bool>,
       search_in_formulas: Option<bool>,
       case_sensitive: Option<bool>,
       whole_word: Option<bool>,
       use_regex: Option<bool>,
   ) -> Result<ReplaceResult, String>
   ```
   - Returns ReplaceResult with matches_found and matches_replaced counts
   - Supports regex replacement patterns
   - Case-insensitive replacement helper function

### Helper Functions

1. **replace_case_insensitive()** - Case-insensitive string replacement:
   - Preserves original case in non-matching parts
   - Handles multiple occurrences

## Frontend Implementation (React/TypeScript)

### FindReplace Component (src/components/FindReplace.tsx)

A modal dialog component with the following features:

#### Props
- `isOpen`: Boolean to control visibility
- `onClose`: Callback to close the dialog
- `mode`: "find" | "replace" - Determines which mode to display
- `currentSheetId`: ID of the currently active sheet
- `onNavigateToCell`: Callback to navigate to a found cell

#### State Management
- Search text and replace text inputs
- Search options (values, formulas, case sensitive, whole word, regex)
- Search scope (current sheet or all sheets)
- Results array and current result index
- Loading and message states

#### Features

1. **Find Functionality**:
   - Find All: Searches and displays all matches
   - Find Next: Navigate to next match (Enter key)
   - Find Previous: Navigate to previous match (Shift+Enter)
   - Real-time result count display
   - Circular navigation through results

2. **Replace Functionality**:
   - Replace: Replace current match and move to next
   - Replace All: Replace all matches in scope
   - Result count feedback

3. **Search Options**:
   - Search in values (checkbox)
   - Search in formulas (checkbox)
   - Case sensitive (checkbox)
   - Match whole word (checkbox)
   - Use regular expressions (checkbox)
   - Search scope (radio: current sheet / all sheets)

4. **Keyboard Shortcuts**:
   - Enter: Find next match
   - Shift+Enter: Find previous match
   - Escape: Close dialog

5. **User Feedback**:
   - Match count display
   - Current match position (e.g., "Match 3 of 10")
   - Error messages for invalid input
   - Success messages for replacements

### App Integration (src/App.tsx)

1. **State Management**:
   - `findReplaceMode`: Tracks whether find or replace dialog is open
   - Keyboard event listeners for Ctrl+F and Ctrl+H

2. **Keyboard Shortcuts**:
   - Ctrl+F: Open Find dialog
   - Ctrl+H: Open Find and Replace dialog

3. **Navigation Handler**:
   - `handleNavigateToCell()`: Switches sheets and selects cells
   - Integrates with Grid component for cell selection

4. **UI Integration**:
   - Toolbar buttons for Find and Replace
   - Modal overlay for dialog
   - Keyboard shortcut hints in button labels

### Styling (src/styles.css)

Comprehensive styling for the find/replace dialog:
- Dark theme consistent with application
- Modal overlay with backdrop
- Responsive layout
- Accessible form controls
- Button states (hover, disabled)
- Message display area
- Flexible action button layout

## Features Implemented

### Requirements Met

✅ **14.1** - Find text in cell values and formulas
✅ **14.2** - Case-sensitive and case-insensitive search
✅ **14.3** - Whole word matching
✅ **14.4** - Regular expression search patterns
✅ **14.5** - Replace single occurrences
✅ **14.6** - Replace all occurrences
✅ **14.7** - Search scope (current sheet or all sheets)

### Additional Features

- Navigation between matches with keyboard shortcuts
- Real-time match counting
- Circular navigation through results
- Preserves cell metadata during replacement
- Regex replacement support
- Visual feedback for all operations
- Error handling and user-friendly messages

## Usage

### Opening Find/Replace
- Press Ctrl+F to open Find dialog
- Press Ctrl+H to open Find and Replace dialog
- Click toolbar buttons

### Finding
1. Enter search text
2. Configure search options
3. Click "Find All" to see all matches
4. Use "Find Next"/"Find Previous" or Enter/Shift+Enter to navigate

### Replacing
1. Enter search text and replacement text
2. Configure search options
3. Click "Find All" to preview matches
4. Click "Replace" to replace current match
5. Click "Replace All" to replace all matches at once

## Technical Notes

- Regex compilation errors are handled gracefully
- Invalid regex patterns return empty results
- Cell metadata (formatting, validation) is preserved during replacement
- Formulas are re-evaluated after replacement
- Search is performed on sparse cell storage for efficiency
- Results include sheet context for cross-sheet navigation

## Testing Recommendations

1. Test regex patterns (valid and invalid)
2. Test case-sensitive vs insensitive search
3. Test whole word matching with various delimiters
4. Test search in formulas vs values
5. Test replace with formulas
6. Test cross-sheet search and navigation
7. Test keyboard shortcuts
8. Test edge cases (empty search, no matches, etc.)
