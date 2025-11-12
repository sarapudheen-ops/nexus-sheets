# Sparkline Auto-Update Implementation

## Overview
Implemented automatic sparkline updates when source data changes, integrating with the existing dependency tracking system.

## Changes Made

### 1. Backend (Rust) - `src-tauri/src/commands.rs`

#### Added Helper Functions:
- **`extract_cells_from_range(sheet_id, range)`**: Parses a range string (e.g., "A1:B10") and returns all cell IDs in that range
- **`register_sparkline_dependencies(sparkline_cell, data_range)`**: Registers dependencies between a sparkline cell and its source data cells in the dependency graph
- **`remove_sparkline_dependencies(sparkline_cell)`**: Removes sparkline dependencies from the dependency graph
- **`find_affected_sparklines(cell_id)`**: Finds all sparkline cells that depend on a given cell

#### Updated Existing Commands:
- **`update_sparkline`**: Now updates the dependency graph when the data_range changes
- **`delete_sparkline`**: Now removes dependencies from the dependency graph when a sparkline is deleted

#### Added New Command:
- **`get_affected_sparklines(sheet_id, row, col)`**: Returns a list of sparkline cell coordinates that are affected by changes to the given cell

### 2. Backend - `src-tauri/src/main.rs`

Registered the sparkline commands in the Tauri handler:
- `add_sparkline`
- `update_sparkline`
- `delete_sparkline`
- `get_sparkline_data`
- `get_affected_sparklines`

### 3. Frontend - `src/components/Grid.tsx`

Updated the `handleCellChange` function to:
1. After updating a cell, call `get_affected_sparklines` to find sparklines that depend on the changed cell
2. For each affected sparkline, fetch fresh data using `get_sparkline_data`
3. Update the `sparklineData` state with the new data
4. The Grid component automatically re-renders sparklines with the updated data

## How It Works

### Dependency Tracking Flow:

1. **When a sparkline is added:**
   - The `add_sparkline` command parses the data_range
   - Extracts all cell IDs in the range
   - Registers dependencies in the dependency graph (sparkline cell depends on data cells)

2. **When a cell value changes:**
   - The `update_cell` command is called
   - After the cell is updated and formulas are recalculated
   - The frontend calls `get_affected_sparklines` to find sparklines that depend on the changed cell
   - For each affected sparkline, the frontend fetches fresh data
   - The sparkline is re-rendered with the new data

3. **When a sparkline is updated:**
   - If the data_range changes, the old dependencies are removed
   - New dependencies are registered for the new data_range

4. **When a sparkline is deleted:**
   - All dependencies are removed from the dependency graph

### Integration with Existing Systems:

- **Dependency Graph**: Sparklines are now tracked in the same dependency graph used for formulas
- **Recalculation**: When cells change, the dependency graph identifies affected sparklines
- **Frontend Updates**: The Grid component automatically refreshes sparkline data when notified of changes

## Benefits

1. **Automatic Updates**: Sparklines automatically update when their source data changes
2. **Efficient**: Only affected sparklines are updated, not all sparklines
3. **Consistent**: Uses the same dependency tracking system as formulas
4. **Real-time**: Updates happen immediately after cell changes

## Requirements Satisfied

- ✅ Update sparklines when source data changes (Requirement 28.6)
- ✅ Integrate with dependency tracking system
- ✅ Recalculate sparkline data on cell updates

## Testing Recommendations

1. Create a sparkline with a data range (e.g., A1:A10)
2. Modify values in the data range
3. Verify the sparkline updates automatically
4. Change the sparkline's data_range
5. Verify dependencies are updated correctly
6. Delete the sparkline
7. Verify dependencies are removed
8. Test with multiple sparklines depending on overlapping ranges
9. Test with sparklines on different sheets
10. Test performance with many sparklines
