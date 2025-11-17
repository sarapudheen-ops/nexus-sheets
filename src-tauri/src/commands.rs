use crate::data::{Cell, CellFormat, DataStore, Hyperlink, Sheet, MergedRange};
use crate::formula::{Evaluator, Parser};
use crate::import_export::{self, NativeFormatHandler, VersionManager, VersionInfo};
use serde::{Deserialize, Serialize};
use once_cell::sync::Lazy;
use std::sync::{Arc, Mutex};

pub static DATA_STORE: Lazy<Arc<Mutex<DataStore>>> = 
    Lazy::new(|| Arc::new(Mutex::new(DataStore::new())));

#[derive(Debug, Serialize, Deserialize)]
pub struct CellData {
    pub row: usize,
    pub col: usize,
    pub value: String,
    pub formula: Option<String>,
    pub is_formula: bool,
    pub format: Option<CellFormat>,
    pub hyperlink: Option<Hyperlink>,
}

#[allow(dead_code)]
#[tauri::command]
pub fn get_cell_locked_status(sheet_id: String, row: usize, col: usize) -> Result<bool, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;

    let sheet = workbook.sheets.iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;

    let locked = sheet
        .cells
        .get(&(row, col))
        .and_then(|c| c.metadata.style.clone())
        .map(|s| s.locked)
        .unwrap_or(false);
    Ok(locked)
}

#[tauri::command]
pub fn toggle_cell_lock(sheet_id: String, row: usize, col: usize) -> Result<bool, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;

    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;

    let cell = sheet.cells.entry((row, col)).or_insert_with(|| Cell::new_value(String::new()));
    let mut style = cell.metadata.style.clone().unwrap_or_default();
    style.locked = !style.locked;
    cell.metadata.style = Some(style.clone());
    Ok(style.locked)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SheetMetadata {
    pub id: String,
    pub name: String,
    pub row_count: usize,
    pub col_count: usize,
}

#[tauri::command]
pub fn get_sheet_data(
    sheet_id: String,
    start_row: usize,
    end_row: usize,
) -> Result<Vec<CellData>, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let mut cells = Vec::new();
    for row in start_row..=end_row.min(sheet.row_count) {
        for col in 0..sheet.col_count {
            if let Some(cell) = sheet.get_cell(row, col) {
                cells.push(CellData {
                    row,
                    col,
                    value: cell.display_value.clone(),
                    formula: if cell.is_formula {
                        Some(cell.raw_value.clone())
                    } else {
                        None
                    },
                    is_formula: cell.is_formula,
                    format: cell.metadata.format.clone(),
                    hyperlink: cell.metadata.hyperlink.clone(),
                });
            }
        }
    }
    Ok(cells)
}

#[tauri::command]
pub fn update_cell(
    sheet_id: String,
    row: usize,
    col: usize,
    value: String,
) -> Result<String, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let cell = if value.starts_with('=') {
        let formula = value[1..].to_string();
        let mut parser = Parser::new(formula.clone());
        match parser.tokenize() {
            Ok(tokens) => {
                let mut evaluator = Evaluator::new(tokens);
                match evaluator.parse() {
                    Ok(ast) => Cell::new_formula(value.clone(), ast, String::new()),
                    Err(_) => Cell::new_value(value),
                }
            }
            Err(_) => Cell::new_value(value),
        }
    } else {
        Cell::new_value(value)
    };

    sheet.set_cell(row, col, cell.clone());
    Ok(cell.display_value)
}

#[tauri::command]
pub fn get_all_sheets() -> Result<Vec<SheetMetadata>, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    Ok(workbook
        .sheets
        .iter()
        .map(|s| SheetMetadata {
            id: s.id.clone(),
            name: s.name.clone(),
            row_count: s.row_count,
            col_count: s.col_count,
        })
        .collect())
}

#[tauri::command]
pub fn create_sheet(name: String) -> Result<SheetMetadata, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let id = format!("sheet_{}", workbook.sheets.len() + 1);
    let sheet = Sheet::new(id.clone(), name.clone());
    let metadata = SheetMetadata {
        id: sheet.id.clone(),
        name: sheet.name.clone(),
        row_count: sheet.row_count,
        col_count: sheet.col_count,
    };
    workbook.add_sheet(sheet);
    Ok(metadata)
}

#[tauri::command]
pub fn delete_sheet(sheet_id: String) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let index = workbook
        .sheets
        .iter()
        .position(|s| s.id == sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    if workbook.sheets.len() <= 1 {
        return Err("Cannot delete the last sheet".to_string());
    }

    workbook.remove_sheet(index);
    Ok(())
}

// Stub functions for the other commands
#[tauri::command]
pub fn evaluate_formula() -> Result<String, String> {
    Ok(String::new())
}

#[tauri::command]
pub fn format_cell(sheet_id: String, row: usize, col: usize, format: CellFormat) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;

    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;

    let cell = sheet.cells.entry((row, col)).or_insert_with(|| Cell::new_value(String::new()));
    cell.metadata.format = Some(format);
    Ok(())
}

#[tauri::command]
pub fn get_cell_format(sheet_id: String, row: usize, col: usize) -> Result<Option<CellFormat>, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;

    let sheet = workbook.sheets.iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;

    let fmt = sheet.cells.get(&(row, col)).and_then(|c| c.metadata.format.clone());
    Ok(fmt)
}

#[tauri::command]
pub fn merge_cells(sheet_id: String, start_row: usize, start_col: usize, end_row: usize, end_col: usize) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;

    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;

    let range = MergedRange { start_row, start_col, end_row, end_col };
    if !sheet.merged_ranges.contains(&range) {
        sheet.merged_ranges.push(range);
    }
    Ok(())
}

#[tauri::command]
pub fn unmerge_cells(sheet_id: String, start_row: usize, start_col: usize, end_row: usize, end_col: usize) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;

    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;

    let target = MergedRange { start_row, start_col, end_row, end_col };
    sheet.merged_ranges.retain(|r| r != &target);
    Ok(())
}

#[tauri::command]
pub fn get_merged_ranges(sheet_id: String) -> Result<Vec<MergedRange>, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;

    let sheet = workbook.sheets.iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;

    Ok(sheet.merged_ranges.clone())
}

#[tauri::command]
pub fn add_conditional_format() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn remove_conditional_format() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn get_conditional_formats() -> Result<Vec<()>, String> {
    Ok(Vec::new())
}

#[tauri::command]
pub fn evaluate_cell_conditional_format() -> Result<Option<()>, String> {
    Ok(None)
}

#[tauri::command]
pub fn set_cell_validation() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn get_cell_validation() -> Result<Option<()>, String> {
    Ok(None)
}

#[tauri::command]
pub fn create_named_range() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn delete_named_range() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn get_named_ranges() -> Result<Vec<()>, String> {
    Ok(Vec::new())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SortCriteria {
    pub column: usize,
    pub order: String, // "asc" or "desc"
}

#[tauri::command]
pub fn sort_range(
    sheet_id: String,
    start_row: usize,
    start_col: usize,
    end_row: usize,
    end_col: usize,
    criteria: SortCriteria,
) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;

    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    // 1. Extract the data for the specified range.
    let mut data_to_sort: Vec<Vec<Option<Cell>>> = Vec::new();
    for r in start_row..=end_row {
        let mut row_data: Vec<Option<Cell>> = Vec::new();
        for c in start_col..=end_col {
            row_data.push(sheet.cells.remove(&(r, c)));
        }
        data_to_sort.push(row_data);
    }

    // 2. Sort the data based on the criteria.
    let sort_col_index = criteria.column.saturating_sub(start_col);
    if sort_col_index >= (end_col - start_col + 1) {
        return Err("Sort column is out of the selected range.".to_string());
    }

    data_to_sort.sort_by(|a, b| {
        let a_cell_opt = &a[sort_col_index];
        let b_cell_opt = &b[sort_col_index];

        let ordering = match (a_cell_opt, b_cell_opt) {
            (Some(a_cell), Some(b_cell)) => {
                let a_val_num = a_cell.display_value.parse::<f64>();
                let b_val_num = b_cell.display_value.parse::<f64>();

                if let (Ok(a_num), Ok(b_num)) = (a_val_num, b_val_num) {
                    a_num.partial_cmp(&b_num).unwrap_or(std::cmp::Ordering::Equal)
                } else {
                    a_cell.display_value.cmp(&b_cell.display_value)
                }
            },
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        };

        if criteria.order == "desc" {
            ordering.reverse()
        } else {
            ordering
        }
    });

    // 3. Insert the sorted data back into the sheet.
    for (row_idx, row_data) in data_to_sort.into_iter().enumerate() {
        let target_row = start_row + row_idx;
        for (col_idx, cell_opt) in row_data.into_iter().enumerate() {
            if let Some(cell) = cell_opt {
                let target_col = start_col + col_idx;
                sheet.cells.insert((target_row, target_col), cell);
            }
        }
    }

    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FilterCriteria {
    pub column: usize,
    pub value: String,
}

#[tauri::command]
pub fn apply_filter(
    sheet_id: String,
    start_row: usize,
    end_row: usize,
    criteria: FilterCriteria,
) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    // Clear existing hidden rows for this filter operation
    sheet.hidden_rows.clear();

    for r in start_row..=end_row {
        if let Some(cell) = sheet.cells.get(&(r, criteria.column)) {
            if !cell.display_value.contains(&criteria.value) {
                sheet.hidden_rows.insert(r);
            }
        } else {
            // If the cell is empty, it doesn't match, so hide it.
            sheet.hidden_rows.insert(r);
        }
    }

    Ok(())
}

#[tauri::command]
pub fn clear_filter(sheet_id: String) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    sheet.hidden_rows.clear();
    Ok(())
}

#[tauri::command]
pub fn get_filtered_rows() -> Result<Vec<usize>, String> {
    Ok(Vec::new())
}

#[tauri::command]
pub fn create_chart() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn update_chart() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn delete_chart() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn get_chart_data() -> Result<Option<()>, String> {
    Ok(None)
}

#[tauri::command]
pub fn get_charts() -> Result<Vec<()>, String> {
    Ok(Vec::new())
}

#[tauri::command]
pub fn find_in_sheet() -> Result<Vec<()>, String> {
    Ok(Vec::new())
}

#[tauri::command]
pub fn find_in_workbook() -> Result<Vec<()>, String> {
    Ok(Vec::new())
}

#[tauri::command]
pub fn replace_in_cell() -> Result<bool, String> {
    Ok(false)
}

#[tauri::command]
pub fn replace_all() -> Result<usize, String> {
    Ok(0)
}

#[tauri::command]
pub fn insert_rows(sheet_id: String, row: usize, count: usize) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    // Shift cells down
    let mut cells_to_move = Vec::new();
    for ((r, c), cell) in sheet.cells.iter() {
        if *r >= row {
            cells_to_move.push(((*r, *c), cell.clone()));
        }
    }
    
    // Remove old cells and insert at new positions
    for ((r, c), cell) in cells_to_move {
        sheet.cells.remove(&(r, c));
        sheet.cells.insert((r + count, c), cell);
    }
    
    // Shift row heights
    let mut heights_to_move = Vec::new();
    for (r, h) in sheet.row_heights.iter() {
        if *r >= row {
            heights_to_move.push((*r, *h));
        }
    }
    for (r, h) in heights_to_move {
        sheet.row_heights.remove(&r);
        sheet.row_heights.insert(r + count, h);
    }
    
    // Update row count
    sheet.row_count += count;
    
    Ok(())
}

#[tauri::command]
pub fn insert_columns(sheet_id: String, col: usize, count: usize) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    // Shift cells right
    let mut cells_to_move = Vec::new();
    for ((r, c), cell) in sheet.cells.iter() {
        if *c >= col {
            cells_to_move.push(((*r, *c), cell.clone()));
        }
    }
    
    // Remove old cells and insert at new positions
    for ((r, c), cell) in cells_to_move {
        sheet.cells.remove(&(r, c));
        sheet.cells.insert((r, c + count), cell);
    }
    
    // Shift column widths
    let mut widths_to_move = Vec::new();
    for (c, w) in sheet.column_widths.iter() {
        if *c >= col {
            widths_to_move.push((*c, *w));
        }
    }
    for (c, w) in widths_to_move {
        sheet.column_widths.remove(&c);
        sheet.column_widths.insert(c + count, w);
    }
    
    // Update column count
    sheet.col_count += count;
    
    Ok(())
}

#[tauri::command]
pub fn delete_rows(sheet_id: String, row: usize, count: usize) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    // Remove cells in the range
    let mut cells_to_remove = Vec::new();
    for ((r, c), _) in sheet.cells.iter() {
        if *r >= row && *r < row + count {
            cells_to_remove.push((*r, *c));
        }
    }
    for (r, c) in cells_to_remove {
        sheet.cells.remove(&(r, c));
    }
    
    // Shift cells up
    let mut cells_to_move = Vec::new();
    for ((r, c), cell) in sheet.cells.iter() {
        if *r >= row + count {
            cells_to_move.push(((*r, *c), cell.clone()));
        }
    }
    
    for ((r, c), cell) in cells_to_move {
        sheet.cells.remove(&(r, c));
        sheet.cells.insert((r - count, c), cell);
    }
    
    // Remove row heights in the range
    for r in row..row + count {
        sheet.row_heights.remove(&r);
    }
    
    // Shift row heights
    let mut heights_to_move = Vec::new();
    for (r, h) in sheet.row_heights.iter() {
        if *r >= row + count {
            heights_to_move.push((*r, *h));
        }
    }
    for (r, h) in heights_to_move {
        sheet.row_heights.remove(&r);
        sheet.row_heights.insert(r - count, h);
    }
    
    // Update row count
    sheet.row_count = sheet.row_count.saturating_sub(count);
    
    Ok(())
}

#[tauri::command]
pub fn delete_columns(sheet_id: String, col: usize, count: usize) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    // Remove cells in the range
    let mut cells_to_remove = Vec::new();
    for ((r, c), _) in sheet.cells.iter() {
        if *c >= col && *c < col + count {
            cells_to_remove.push((*r, *c));
        }
    }
    for (r, c) in cells_to_remove {
        sheet.cells.remove(&(r, c));
    }
    
    // Shift cells left
    let mut cells_to_move = Vec::new();
    for ((r, c), cell) in sheet.cells.iter() {
        if *c >= col + count {
            cells_to_move.push(((*r, *c), cell.clone()));
        }
    }
    
    for ((r, c), cell) in cells_to_move {
        sheet.cells.remove(&(r, c));
        sheet.cells.insert((r, c - count), cell);
    }
    
    // Remove column widths in the range
    for c in col..col + count {
        sheet.column_widths.remove(&c);
    }
    
    // Shift column widths
    let mut widths_to_move = Vec::new();
    for (c, w) in sheet.column_widths.iter() {
        if *c >= col + count {
            widths_to_move.push((*c, *w));
        }
    }
    for (c, w) in widths_to_move {
        sheet.column_widths.remove(&c);
        sheet.column_widths.insert(c - count, w);
    }
    
    // Update column count
    sheet.col_count = sheet.col_count.saturating_sub(count);
    
    Ok(())
}

#[tauri::command]
pub fn hide_rows(sheet_id: String, rows: Vec<usize>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    for row in rows {
        sheet.hidden_rows.insert(row);
    }
    
    Ok(())
}

#[tauri::command]
pub fn unhide_rows(sheet_id: String, rows: Vec<usize>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    for row in rows {
        sheet.hidden_rows.remove(&row);
    }
    
    Ok(())
}

#[tauri::command]
pub fn hide_columns(sheet_id: String, cols: Vec<usize>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    for col in cols {
        sheet.hidden_columns.insert(col);
    }
    
    Ok(())
}

#[tauri::command]
pub fn unhide_columns(sheet_id: String, cols: Vec<usize>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    for col in cols {
        sheet.hidden_columns.remove(&col);
    }
    
    Ok(())
}

#[tauri::command]
pub fn set_row_height(sheet_id: String, row: usize, height: f64) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    sheet.row_heights.insert(row, height);
    
    Ok(())
}

#[tauri::command]
pub fn set_column_width(sheet_id: String, col: usize, width: f64) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    sheet.column_widths.insert(col, width);
    
    Ok(())
}

#[tauri::command]
pub fn auto_fit_rows() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn auto_fit_columns() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn copy_range(sheet_id: String, start_row: usize, start_col: usize, end_row: usize, end_col: usize) -> Result<Vec<Vec<String>>, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    let mut result = Vec::new();
    
    for row in start_row..=end_row {
        let mut row_data = Vec::new();
        for col in start_col..=end_col {
            let cell = sheet.cells.get(&(row, col));
            let value = cell.map(|c| c.display_value.clone()).unwrap_or_default();
            row_data.push(value);
        }
        result.push(row_data);
    }
    
    Ok(result)
}

#[tauri::command]
pub fn cut_range(sheet_id: String, start_row: usize, start_col: usize, end_row: usize, end_col: usize) -> Result<Vec<Vec<String>>, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    let mut result = Vec::new();
    
    for row in start_row..=end_row {
        let mut row_data = Vec::new();
        for col in start_col..=end_col {
            let cell = sheet.cells.get(&(row, col));
            let value = cell.map(|c| c.display_value.clone()).unwrap_or_default();
            row_data.push(value);
            sheet.cells.remove(&(row, col));
        }
        result.push(row_data);
    }
    
    Ok(result)
}

#[tauri::command]
pub fn paste_range(sheet_id: String, start_row: usize, start_col: usize, data: Vec<Vec<String>>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    for (row_idx, row_data) in data.iter().enumerate() {
        for (col_idx, value) in row_data.iter().enumerate() {
            let row = start_row + row_idx;
            let col = start_col + col_idx;
            
            if let Some(cell) = sheet.cells.get_mut(&(row, col)) {
                cell.display_value = value.clone();
                cell.raw_value = value.clone();
                cell.is_formula = value.starts_with('=');
            } else {
                let cell = Cell::new_value(value.clone());
                sheet.cells.insert((row, col), cell);
            }
        }
    }
    
    Ok(())
}

#[tauri::command]
pub fn get_clipboard_data() -> Result<Option<()>, String> {
    Ok(None)
}

#[tauri::command]
pub fn undo() -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    if !workbook.undo_stack.is_empty() {
        let action = workbook.undo_stack.pop().unwrap();
        workbook.redo_stack.push(action);
    }
    
    Ok(())
}

#[tauri::command]
pub fn redo() -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    if !workbook.redo_stack.is_empty() {
        let action = workbook.redo_stack.pop().unwrap();
        workbook.undo_stack.push(action);
    }
    
    Ok(())
}

#[tauri::command]
pub fn add_hyperlink() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn edit_hyperlink() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn remove_hyperlink() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn get_hyperlink() -> Result<Option<Hyperlink>, String> {
    Ok(None)
}

#[tauri::command]
pub fn fill_range(
    sheet_id: String,
    start_row: usize,
    start_col: usize,
    end_row: usize,
    end_col: usize,
    fill_direction: String,  // "down", "right", "up", "left"
) -> Result<(), String> {
    use crate::formula::autofill::{AutoFiller, AutoFillRange, FillDirection};

    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let fill_direction_enum = match fill_direction.as_str() {
        "down" => FillDirection::Down,
        "right" => FillDirection::Right,
        "up" => FillDirection::Up,
        "left" => FillDirection::Left,
        _ => return Err("Invalid fill direction".to_string()),
    };

    // Create autofiller instance
    let mut autofiller = AutoFiller::new();

    // Calculate how many cells to fill based on direction
    let count = match fill_direction_enum {
        FillDirection::Down | FillDirection::Up => end_row - start_row + 1,
        FillDirection::Right | FillDirection::Left => end_col - start_col + 1,
    };

    // Determine the source range (first cell in the direction of fill)
    let source_range = match fill_direction_enum {
        FillDirection::Down | FillDirection::Up => {
            AutoFillRange::new(start_row, start_col, start_row, start_col) // Single cell
        }
        FillDirection::Right | FillDirection::Left => {
            AutoFillRange::new(start_row, start_col, start_row, start_col) // Single cell
        }
    };

    // Calculate target start position (skip the source cell)
    let (target_start_row, target_start_col) = match fill_direction_enum {
        FillDirection::Down => (start_row + 1, start_col),
        FillDirection::Right => (start_row, start_col + 1),
        FillDirection::Up => (start_row.saturating_sub(count - 1), start_col), // Fill up from start
        FillDirection::Left => (start_row, start_col.saturating_sub(count - 1)), // Fill left from start
    };

    // Perform the fill operation
    autofiller.fill_with_type(
        sheet,
        &source_range,
        target_start_row,
        target_start_col,
        crate::formula::autofill::FillType::Series, // Use series fill to detect patterns
        fill_direction_enum,
        count.saturating_sub(1), // We already have the source cell
    )?;

    Ok(())
}

#[tauri::command]
pub fn autofill_cells(
    sheet_id: String,
    source_start_row: usize,
    source_start_col: usize,
    source_end_row: usize,
    source_end_col: usize,
    target_start_row: usize,
    target_start_col: usize,
    target_end_row: usize,
    target_end_col: usize,
) -> Result<(), String> {
    use crate::formula::autofill::{AutoFiller, AutoFillRange, FillDirection};

    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let mut autofiller = AutoFiller::new();

    // Determine direction based on relative positions
    let _fill_direction = if target_start_row > source_end_row && target_start_col == source_start_col && target_end_col == source_end_col {
        FillDirection::Down
    } else if target_start_col > source_end_col && target_start_row == source_start_row && target_end_row == source_start_row {
        FillDirection::Right
    } else if target_end_row < source_start_row && target_start_col == source_start_col && target_end_col == source_end_col {
        FillDirection::Up
    } else if target_end_col < source_start_col && target_start_row == source_start_row && target_end_row == source_start_row {
        FillDirection::Left
    } else {
        return Err("Unsupported autofill direction".to_string());
    };

    // Create source and target ranges
    let source_range = AutoFillRange::new(source_start_row, source_start_col, source_end_row, source_end_col);
    let target_range = AutoFillRange::new(target_start_row, target_start_col, target_end_row, target_end_col);

    // Perform the fill operation
    autofiller.fill_with_type_and_ranges(
        sheet,
        &source_range,
        &target_range,
        crate::formula::autofill::FillType::Series, // Use series fill to detect patterns
    )?;

    Ok(())
}

#[tauri::command]
pub fn fill_range_with_type(
    sheet_id: String,
    start_row: usize,
    start_col: usize,
    end_row: usize,
    end_col: usize,
    fill_type: String,        // "copy", "series", "values_only", "formats_only"
    fill_direction: String,   // "down", "right", "up", "left"
) -> Result<(), String> {
    use crate::formula::autofill::{AutoFiller, AutoFillRange, FillType, FillDirection};

    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let fill_type_enum = match fill_type.as_str() {
        "copy" => FillType::Copy,
        "series" => FillType::Series,
        "values_only" => FillType::ValuesOnly,
        "formats_only" => FillType::FormatsOnly,
        _ => return Err("Invalid fill type".to_string()),
    };

    let fill_direction_enum = match fill_direction.as_str() {
        "down" => FillDirection::Down,
        "right" => FillDirection::Right,
        "up" => FillDirection::Up,
        "left" => FillDirection::Left,
        _ => return Err("Invalid fill direction".to_string()),
    };

    let mut autofiller = AutoFiller::new();

    // Calculate how many cells to fill based on direction
    let count = match fill_direction_enum {
        FillDirection::Down | FillDirection::Up => end_row - start_row + 1,
        FillDirection::Right | FillDirection::Left => end_col - start_col + 1,
    };

    // Determine the source range (first cell in the direction of fill)
    let source_range = match fill_direction_enum {
        FillDirection::Down | FillDirection::Up => {
            AutoFillRange::new(start_row, start_col, start_row, start_col) // Single cell
        }
        FillDirection::Right | FillDirection::Left => {
            AutoFillRange::new(start_row, start_col, start_row, start_col) // Single cell
        }
    };

    // Calculate target start position (skip the source cell)
    let (target_start_row, target_start_col) = match fill_direction_enum {
        FillDirection::Down => (start_row + 1, start_col),
        FillDirection::Right => (start_row, start_col + 1),
        FillDirection::Up => (start_row.saturating_sub(count - 1), start_col), // Fill up from start
        FillDirection::Left => (start_row, start_col.saturating_sub(count - 1)), // Fill left from start
    };

    // Perform the fill operation with the specified type
    autofiller.fill_with_type(
        sheet,
        &source_range,
        target_start_row,
        target_start_col,
        fill_type_enum,
        fill_direction_enum,
        count.saturating_sub(1), // We already have the source cell
    )?;

    Ok(())
}

#[tauri::command]
pub fn rename_sheet(sheet_id: String, new_name: String) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let old_name = {
        let sheet = workbook
            .get_sheet_by_id(&sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?
            .name
            .clone();
        sheet
    };

    // Validate name is not empty
    if new_name.trim().is_empty() {
        return Err("Sheet name cannot be empty".to_string());
    }

    // Validate name doesn't already exist
    for s in &workbook.sheets {
        if s.name == new_name && s.id != sheet_id {
            return Err("A sheet with this name already exists".to_string());
        }
    }

    // Update the sheet name
    {
        let sheet = workbook
            .get_sheet_by_id_mut(&sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;
        sheet.name = new_name.clone();
    }

    // Update all cross-sheet references in all sheets
    update_sheet_references(&mut workbook, &old_name, &new_name)?;

    Ok(())
}

#[tauri::command]
pub fn reorder_sheets(new_order: Vec<String>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;

    // Validate that all sheet IDs are present and valid
    if new_order.len() != workbook.sheets.len() {
        return Err("Incorrect number of sheet IDs provided".to_string());
    }

    // Check that all sheet IDs exist
    for sheet_id in &new_order {
        if !workbook.sheets.iter().any(|s| s.id == *sheet_id) {
            return Err(format!("Sheet with ID {} not found", sheet_id));
        }
    }

    // Reorder the sheets
    workbook.sheets.sort_by(|a, b| {
        let pos_a = new_order.iter().position(|id| id == &a.id);
        let pos_b = new_order.iter().position(|id| id == &b.id);
        pos_a.cmp(&pos_b)
    });

    Ok(())
}

#[tauri::command]
pub fn duplicate_sheet(sheet_id: String, new_name: Option<String>) -> Result<SheetMetadata, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let source_sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    // Generate a new ID and name for the duplicate
    let new_sheet_id = format!("sheet_{}", workbook.sheets.len() + 1);
    let new_sheet_name = if let Some(name) = new_name {
        // Validate the provided name
        if name.trim().is_empty() {
            return Err("Sheet name cannot be empty".to_string());
        }
        
        // Check for name conflicts
        let mut unique_name = name.clone();
        let mut counter = 1;
        while workbook.sheets.iter().any(|s| s.name == unique_name) {
            unique_name = format!("{} ({})", name, counter);
            counter += 1;
        }
        unique_name
    } else {
        // Generate a default name based on the original sheet's name
        let mut counter = 1;
        let mut unique_name = format!("{} (Copy)", source_sheet.name);
        while workbook.sheets.iter().any(|s| s.name == unique_name) {
            unique_name = format!("{} (Copy {})", source_sheet.name, counter);
            counter += 1;
        }
        unique_name
    };

    // Create a deep copy of the source sheet
    let mut new_sheet = source_sheet.clone();
    new_sheet.id = new_sheet_id.clone();
    new_sheet.name = new_sheet_name.clone();

    // Add the new sheet to the workbook
    workbook.add_sheet(new_sheet);

    // Return metadata for the new sheet
    let new_sheet = workbook.get_sheet_by_id(&new_sheet_id).unwrap();
    Ok(SheetMetadata {
        id: new_sheet.id.clone(),
        name: new_sheet.name.clone(),
        row_count: new_sheet.row_count,
        col_count: new_sheet.col_count,
    })
}

#[tauri::command]
pub fn hide_sheet(sheet_id: String) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    // Ensure at least one sheet remains visible
    let visible_count = workbook.sheets.iter()
        .filter(|s| !workbook.hidden_sheets.contains(&s.id))
        .count();
    
    if visible_count <= 1 {
        return Err("Cannot hide the last visible sheet".to_string());
    }

    let sheet_exists = workbook.sheets.iter().any(|s| s.id == sheet_id);
    if !sheet_exists {
        return Err("Sheet not found".to_string());
    }

    workbook.hidden_sheets.insert(sheet_id);
    Ok(())
}

#[tauri::command]
pub fn unhide_sheet(sheet_id: String) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet_exists = workbook.sheets.iter().any(|s| s.id == sheet_id);
    if !sheet_exists {
        return Err("Sheet not found".to_string());
    }

    workbook.hidden_sheets.remove(&sheet_id);
    Ok(())
}

#[tauri::command]
pub fn set_sheet_tab_color(sheet_id: String, color: Option<String>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    sheet.tab_color = color;
    Ok(())
}

// Helper function to update all cross-sheet references in formulas when a sheet is renamed
fn update_sheet_references(workbook: &mut crate::data::Workbook, old_name: &str, new_name: &str) -> Result<(), String> {
    for sheet in &mut workbook.sheets {
        for (_, cell) in &mut sheet.cells {
            if cell.is_formula {
                // Check if the formula contains references to the old sheet name
                let old_formula = cell.raw_value.clone();
                let new_formula = update_formula_sheet_references(&old_formula, old_name, new_name);
                
                if old_formula != new_formula {
                    // Re-parse the formula and update the cell
                    let mut parser = crate::formula::parser::Parser::new(new_formula.clone());
                    if let Ok(tokens) = parser.tokenize() {
                        let mut evaluator = crate::formula::evaluator::Evaluator::new(tokens);
                        if let Ok(ast) = evaluator.parse() {
                            // Update the cell with the new formula
                            let new_display_value = cell.display_value.clone(); // Keep old display value temporarily
                            *cell = crate::data::Cell::new_formula(new_formula, ast, new_display_value);
                        }
                    }
                }
            }
        }
    }
    
    // Also update named ranges that might reference the sheet
    for (_, named_range) in &mut workbook.named_ranges {
        if named_range.range.contains(&format!("{}!", old_name)) {
            let new_range = named_range.range.replace(&format!("{}!", old_name), &format!("{}!", new_name));
            named_range.range = new_range;
        }
    }
    
    Ok(())
}

// Helper function to update sheet references in a formula string
fn update_formula_sheet_references(formula: &str, old_sheet_name: &str, new_sheet_name: &str) -> String {
    let mut result = formula.to_string();
    
    // Replace "OldSheet!" with "NewSheet!"
    result = result.replace(&format!("{}!", old_sheet_name), &format!("{}!", new_sheet_name));
    
    // Also handle quoted sheet names like 'Old Sheet Name'!A1
    let old_quoted = format!("'{}'!", old_sheet_name);
    let new_quoted = format!("'{}'!", new_sheet_name);
    result = result.replace(&old_quoted, &new_quoted);
    
    result
}

#[tauri::command]
pub fn save_workbook(file_path: String) -> Result<(), String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let dep_graph = data_store.dependency_graph.lock().map_err(|e| e.to_string())?;
    
    // Use the native format handler to save the workbook
    NativeFormatHandler::save_native_format(&*workbook, &*dep_graph, &file_path)?;
    
    Ok(())
}

#[tauri::command]
pub fn load_workbook(file_path: String) -> Result<(), String> {
    // Use the native format handler to load the workbook
    let (workbook_data, dep_graph_data) = NativeFormatHandler::load_native_format(&file_path)?;
    
    // Update the global data store with the loaded data
    {
        let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
        let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
        *workbook = workbook_data;
    }
    
    {
        let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
        let mut dep_graph = data_store.dependency_graph.lock().map_err(|e| e.to_string())?;
        *dep_graph = dep_graph_data;
    }
    
    Ok(())
}

#[tauri::command]
pub fn autosave_workbook() -> Result<(), String> {
    // Generate an autosave file path (this could be configurable)
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    
    let autosave_path = format!("/tmp/nexus_sheets_autosave_{}.kss", timestamp);
    
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let dep_graph = data_store.dependency_graph.lock().map_err(|e| e.to_string())?;
    
    // Use the native format handler to save the workbook
    NativeFormatHandler::save_native_format(&*workbook, &*dep_graph, &autosave_path)?;
    
    Ok(())
}

#[tauri::command]
pub fn import_from_file(file_path: String, file_type: String) -> Result<(), String> {
    let workbook = match file_type.as_str() {
        "excel" | "xlsx" | "xls" => import_export::import_excel(&file_path)?,
        "csv" => import_export::import_csv(&file_path, None)?,
        "kss" | "native" => {
            let (workbook_data, _) = NativeFormatHandler::load_native_format(&file_path)?;
            workbook_data
        }
        _ => return Err(format!("Unsupported file type: {}", file_type)),
    };
    
    // Update the global data store with the imported data
    {
        let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
        let mut data_store_workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
        *data_store_workbook = workbook;
    }
    
    // Note: For Excel/CSV imports, the dependency graph will need to be rebuilt
    // For native format, dependency graph is already included
    
    Ok(())
}

#[tauri::command]
pub fn export_to_file(file_path: String, file_type: String) -> Result<(), String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    match file_type.as_str() {
        "excel" | "xlsx" => import_export::export_excel(&*workbook, &file_path)?,
        "csv" => import_export::export_csv(&*workbook, &file_path, None)?,
        "kss" | "native" => {
            let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
            let dep_graph = data_store.dependency_graph.lock().map_err(|e| e.to_string())?;
            NativeFormatHandler::save_native_format(&*workbook, &*dep_graph, &file_path)?;
        }
        _ => return Err(format!("Unsupported file type: {}", file_type)),
    }
    
    Ok(())
}

#[tauri::command]
pub fn get_version_history() -> Result<Vec<VersionInfo>, String> {
    // For now, we'll use a default version manager path
    // In a real implementation, this would be configurable
    let version_manager = VersionManager::new("/tmp")?;
    version_manager.list_versions()
}

// Array Formula and Spill Range Commands

#[tauri::command]
pub fn get_spill_ranges(
    sheet_id: String
) -> Result<Vec<crate::data::SpillRange>, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    Ok(sheet.get_spill_ranges())
}

#[tauri::command]
pub fn get_spill_range(
    sheet_id: String,
    source_row: usize,
    source_col: usize
) -> Result<Option<crate::data::SpillRange>, String> {
    let binding = DATA_STORE.lock().unwrap();
    let workbook = binding.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    Ok(sheet.get_spill_range(source_row, source_col))
}

#[tauri::command]
pub fn is_cell_spilled(
    sheet_id: String,
    row: usize,
    col: usize
) -> Result<bool, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    // Check if this cell is part of any spill range (but not the source)
    for (_, spill_range) in &sheet.spill_ranges {
        if row >= spill_range.start_row && row <= spill_range.end_row &&
           col >= spill_range.start_col && col <= spill_range.end_col &&
           (row, col) != spill_range.source_cell {
            return Ok(true);
        }
    }

    Ok(false)
}

// Page Layout Commands

#[tauri::command]
pub fn set_page_orientation(sheet_id: String, orientation: String) -> Result<(), String> {
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let orientation_enum = match orientation.as_str() {
        "portrait" => crate::data::PageOrientation::Portrait,
        "landscape" => crate::data::PageOrientation::Landscape,
        _ => return Err("Invalid orientation. Use 'portrait' or 'landscape'".to_string()),
    };

    sheet.page_setup.orientation = orientation_enum;

    Ok(())
}

#[tauri::command]
pub fn set_page_size(sheet_id: String, size_type: String, width: Option<f64>, height: Option<f64>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let size_enum = match size_type.as_str() {
        "A3" => crate::data::PageSize::A3,
        "A4" => crate::data::PageSize::A4,
        "A5" => crate::data::PageSize::A5,
        "Letter" => crate::data::PageSize::Letter,
        "Legal" => crate::data::PageSize::Legal,
        "Tabloid" => crate::data::PageSize::Tabloid,
        "Custom" => {
            if let (Some(w), Some(h)) = (width, height) {
                crate::data::PageSize::Custom { width: w, height: h }
            } else {
                return Err("Custom page size requires both width and height parameters".to_string());
            }
        },
        _ => return Err("Invalid page size. Use A3, A4, A5, Letter, Legal, Tabloid, or Custom".to_string()),
    };

    sheet.page_setup.size = size_enum;

    Ok(())
}

#[tauri::command]
pub fn set_margins(sheet_id: String, top: Option<f64>, bottom: Option<f64>, left: Option<f64>, right: Option<f64>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let mut margins = sheet.page_setup.margins.clone();
    if let Some(top_val) = top {
        margins.top = top_val;
    }
    if let Some(bottom_val) = bottom {
        margins.bottom = bottom_val;
    }
    if let Some(left_val) = left {
        margins.left = left_val;
    }
    if let Some(right_val) = right {
        margins.right = right_val;
    }
    
    sheet.page_setup.margins = margins;

    Ok(())
}

#[tauri::command]
pub fn set_header_footer(sheet_id: String, position: String, left: Option<String>, center: Option<String>, right: Option<String>) -> Result<(), String> {
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let header_footer = crate::data::HeaderFooter {
        left_section: left.unwrap_or_default(),
        center_section: center.unwrap_or_default(),
        right_section: right.unwrap_or_default(),
        font_size: None, // Could be added as parameter if needed
        is_bold: false,  // Could be added as parameter if needed
    };

    match position.as_str() {
        "header" => sheet.page_setup.header = header_footer,
        "footer" => sheet.page_setup.footer = header_footer,
        _ => return Err("Position must be 'header' or 'footer'".to_string()),
    }

    Ok(())
}

#[tauri::command]
pub fn get_page_setup(sheet_id: String) -> Result<crate::data::PageSetup, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    Ok(sheet.page_setup.clone())
}

#[tauri::command]
pub fn print_sheet(sheet_id: String) -> Result<(), String> {
    // This command prepares the sheet for printing
    // In a real application, this might trigger the browser's print functionality
    // or generate print-ready content
    
    // We can at least validate that the sheet exists
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let _sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;
    
    // The actual printing would happen in the frontend
    
    Ok(())
}

// UI Enhancement Commands

#[tauri::command]
pub fn get_all_functions() -> Result<Vec<String>, String> {
    let registry = crate::formula::functions::FunctionRegistry::new();
    Ok(registry.get_all_function_names())
}

// Serializable structure to hold function information for UI
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FunctionInfo {
    pub name: String,
    pub category: crate::formula::functions::FunctionCategory,
    pub min_args: usize,
    pub max_args: Option<usize>,
}

#[tauri::command]
pub fn get_function_info(name: String) -> Result<Option<FunctionInfo>, String> {
    let registry = crate::formula::functions::FunctionRegistry::new();
    if let Some(info) = registry.get_function_info(&name) {
        Ok(Some(FunctionInfo {
            name: info.name.clone(),
            category: info.category.clone(),
            min_args: info.min_args,
            max_args: info.max_args,
        }))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn get_all_function_info() -> Result<Vec<FunctionInfo>, String> {
    let registry = crate::formula::functions::FunctionRegistry::new();
    let function_infos = registry.get_all_function_info();
    Ok(function_infos
        .into_iter()
        .map(|info| FunctionInfo {
            name: info.name,
            category: info.category,
            min_args: info.min_args,
            max_args: info.max_args,
        })
        .collect())
}

#[tauri::command]
pub fn get_functions_by_prefix(prefix: String) -> Result<Vec<String>, String> {
    let registry = crate::formula::functions::FunctionRegistry::new();
    Ok(registry.get_functions_by_prefix(&prefix))
}

/// Get cell value (simple version for scripting API)
#[tauri::command]
pub fn get_cell_value(sheet_id: String, row: usize, col: usize) -> Result<String, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    if let Some(cell) = sheet.get_cell(row, col) {
        Ok(cell.display_value.clone())
    } else {
        Ok(String::new())
    }
}

/// Set cell value (simple version for scripting API)
#[tauri::command]
pub fn set_cell_value(sheet_id: String, row: usize, col: usize, value: String) -> Result<(), String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let cell = Cell::new_value(value);
    sheet.set_cell(row, col, cell);
    Ok(())
}

#[tauri::command]
pub fn get_cell_value_with_metadata(sheet_id: String, row: usize, col: usize) -> Result<CellValueWithMetadata, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    if let Some(cell) = sheet.cells.get(&(row, col)) {
        Ok(CellValueWithMetadata {
            value: cell.display_value.clone(),
            is_formula: cell.is_formula,
            raw_formula: if cell.is_formula { Some(cell.raw_value.clone()) } else { None },
            format: cell.metadata.format.clone(),
            formula_error: None,
        })
    } else {
        Ok(CellValueWithMetadata {
            value: String::new(),
            is_formula: false,
            raw_formula: None,
            format: None,
            formula_error: None,
        })
    }
}

#[tauri::command]
pub fn get_sheet_status_info(sheet_id: String) -> Result<SheetStatusInfo, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    Ok(SheetStatusInfo {
        name: sheet.name.clone(),
        row_count: sheet.row_count,
        col_count: sheet.col_count,
        used_cell_count: sheet.cells.len(),
        formula_cell_count: sheet.cells.values().filter(|cell| cell.is_formula).count(),
        selected_ranges: vec![], // Would come from frontend state in a real implementation
    })
}

// Additional structures for UI enhancements
#[derive(serde::Serialize)]
pub struct CellValueWithMetadata {
    pub value: String,
    pub is_formula: bool,
    pub raw_formula: Option<String>,
    pub format: Option<crate::data::CellFormat>,
    pub formula_error: Option<String>,
}

#[derive(serde::Serialize)]
pub struct SheetStatusInfo {
    pub name: String,
    pub row_count: usize,
    pub col_count: usize,
    pub used_cell_count: usize,
    pub formula_cell_count: usize,
    pub selected_ranges: Vec<String>, // Example: ["A1:B2", "D5:F10"]
}

// Performance optimization commands

#[tauri::command]
pub fn clear_formula_cache() -> Result<(), String> {
    DATA_STORE.lock().unwrap().formula_cache.clear();
    Ok(())
}

#[tauri::command]
pub fn get_cache_stats() -> Result<(usize, String), String> {
    let size = DATA_STORE.lock().unwrap().formula_cache.size();
    Ok((size, format!("Cache contains {} entries", size)))
}

#[tauri::command]
pub fn cache_formula_result(sheet_id: String, cell_ref: String, formula_args: Vec<String>, result: String) -> Result<(), String> {
    use crate::formula::CellValue;
    
    let cache_key = crate::data::FormulaCacheKey {
        sheet_id,
        cell_ref,
        arguments: formula_args,
    };
    
    // Convert string result to CellValue - in a real implementation, you'd properly deserialize
    // For this example, we'll create a string value
    let cell_value = CellValue::String(result);
    
    DATA_STORE.lock().unwrap().formula_cache.set(cache_key, cell_value);
    Ok(())
}

#[tauri::command]
pub fn get_cached_formula_result(sheet_id: String, cell_ref: String, formula_args: Vec<String>) -> Result<Option<String>, String> {
    let cache_key = crate::data::FormulaCacheKey {
        sheet_id,
        cell_ref,
        arguments: formula_args,
    };
    
    if let Some(result) = DATA_STORE.lock().unwrap().formula_cache.get(&cache_key) {
        // Convert CellValue back to string
        let result_str = match result {
            crate::formula::CellValue::String(s) => s,
            crate::formula::CellValue::Number(n) => n.to_string(),
            crate::formula::CellValue::Boolean(b) => b.to_string(),
            crate::formula::CellValue::Empty => String::new(),
            crate::formula::CellValue::Error(_) => "#ERROR!".to_string(),
            crate::formula::CellValue::Array(_) => "[ARRAY]".to_string(),
        };
        Ok(Some(result_str))
    } else {
        Ok(None)
    }
}

// Accessibility Commands

#[tauri::command]
pub fn get_cell_accessibility_info(sheet_id: String, row: usize, col: usize) -> Result<AccessibilityInfo, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let cell_value = if let Some(cell) = sheet.cells.get(&(row, col)) {
        cell.display_value.clone()
    } else {
        String::new()
    };

    // Calculate accessibility-friendly cell reference (e.g., "A1")  
    let col_letter = col_to_letter(col);
    let cell_ref = format!("{}{}", col_letter, row + 1); // 1-based indexing
    
    Ok(AccessibilityInfo {
        cell_ref: cell_ref.clone(),
        value: cell_value,
        is_formula: sheet.cells.get(&(row, col)).map_or(false, |c| c.is_formula),
        row,
        col,
        aria_label: format!("Cell {}, row {}, column {}: {}", 
                          cell_ref, row + 1, col + 1, 
                          if sheet.cells.get(&(row, col)).map_or(true, |c| c.display_value.is_empty()) {
                              "empty".to_string()
                          } else {
                              sheet.cells.get(&(row, col)).map_or("empty".to_string(), |c| c.display_value.clone())
                          }),
    })
}

#[tauri::command]
pub fn get_sheet_accessibility_summary(sheet_id: String) -> Result<SheetAccessibilitySummary, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let non_empty_cells = sheet.cells.values().filter(|c| !c.display_value.is_empty()).count();
    let formula_cells = sheet.cells.values().filter(|c| c.is_formula).count();
    
    // Calculate used range
    let mut max_row = 0;
    let mut max_col = 0;
    for (pos, _) in &sheet.cells {
        if pos.0 > max_row { max_row = pos.0; }
        if pos.1 > max_col { max_col = pos.1; }
    }

    Ok(SheetAccessibilitySummary {
        sheet_name: sheet.name.clone(),
        total_rows: sheet.row_count,
        total_cols: sheet.col_count,
        used_range_rows: max_row + 1,
        used_range_cols: max_col + 1,
        non_empty_cells,
        formula_cells,
        has_headers: false, // Would require explicit header detection
        is_protected: sheet.protection.is_some(),
    })
}

#[tauri::command]
pub fn get_keyboard_navigation_help() -> Result<Vec<KeyboardShortcut>, String> {
    // Return common keyboard shortcuts for accessibility
    Ok(vec![
        KeyboardShortcut { 
            key: "Ctrl + Arrow Keys".to_string(), 
            description: "Navigate between cells".to_string(),
            category: "Navigation".to_string()
        },
        KeyboardShortcut { 
            key: "F2".to_string(), 
            description: "Edit current cell".to_string(),
            category: "Editing".to_string()
        },
        KeyboardShortcut { 
            key: "Ctrl + Enter".to_string(), 
            description: "Enter data and stay in current cell".to_string(),
            category: "Editing".to_string()
        },
        KeyboardShortcut { 
            key: "Shift + F10".to_string(), 
            description: "Open context menu for cell".to_string(),
            category: "Menu".to_string()
        },
        KeyboardShortcut { 
            key: "Ctrl + Home".to_string(), 
            description: "Go to cell A1".to_string(),
            category: "Navigation".to_string()
        },
        KeyboardShortcut { 
            key: "Tab".to_string(), 
            description: "Move to next cell".to_string(),
            category: "Navigation".to_string()
        },
        KeyboardShortcut { 
            key: "Shift + Tab".to_string(), 
            description: "Move to previous cell".to_string(),
            category: "Navigation".to_string()
        },
        KeyboardShortcut { 
            key: "Ctrl + C".to_string(), 
            description: "Copy selected cell(s)".to_string(),
            category: "Data".to_string()
        },
        KeyboardShortcut { 
            key: "Ctrl + V".to_string(), 
            description: "Paste to selected cell(s)".to_string(),
            category: "Data".to_string()
        },
        KeyboardShortcut { 
            key: "Ctrl + Z".to_string(), 
            description: "Undo last action".to_string(),
            category: "Editing".to_string()
        },
        KeyboardShortcut { 
            key: "Ctrl + Y".to_string(), 
            description: "Redo last action".to_string(),
            category: "Editing".to_string()
        },
    ])
}

#[tauri::command]
pub fn set_accessibility_mode(enabled: bool) -> Result<(), String> {
    // In a real implementation, this would store the accessibility preference
    // For now, we'll just acknowledge the setting change
    println!("Accessibility mode set to: {}", enabled);
    Ok(())
}

// Helper function to convert column index to letter
fn col_to_letter(col: usize) -> String {
    let mut result = String::new();
    let mut col = col + 1; // 1-indexed

    while col > 0 {
        col -= 1;
        result.insert(0, (b'A' + (col % 26) as u8) as char);
        col /= 26;
    }

    result
}

// Accessibility structures
#[derive(serde::Serialize)]
pub struct AccessibilityInfo {
    pub cell_ref: String,      // e.g. "A1"
    pub value: String,         // The current cell value
    pub is_formula: bool,      // Whether the cell contains a formula
    pub row: usize,
    pub col: usize,
    pub aria_label: String,    // Full ARIA label for screen readers
}

#[derive(serde::Serialize)]
pub struct SheetAccessibilitySummary {
    pub sheet_name: String,
    pub total_rows: usize,
    pub total_cols: usize,
    pub used_range_rows: usize,
    pub used_range_cols: usize,
    pub non_empty_cells: usize,
    pub formula_cells: usize,
    pub has_headers: bool,
    pub is_protected: bool,
}

#[derive(serde::Serialize)]
pub struct KeyboardShortcut {
    pub key: String,
    pub description: String,
    pub category: String,
}

// Enhanced Hyperlink commands with styling and tooltip support

#[tauri::command]
pub fn get_cell_hyperlink_with_styling(sheet_id: String, row: usize, col: usize) -> Result<Option<crate::data::HyperlinkWithStyling>, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    // Get the cell and check for hyperlink
    if let Some(cell) = sheet.cells.get(&(row, col)) {
        if let Some(hyperlink) = &cell.metadata.hyperlink {
            // Return the hyperlink with styling information for UI
            Ok(Some(crate::data::HyperlinkWithStyling {
                url: String::new(), // Use an appropriate field from hyperlink or set a default
                display_text: if let Some(text) = &hyperlink.display_text {
                    if !text.is_empty() {
                        text.clone()
                    } else {
                        cell.display_value.clone()
                    }
                } else {
                    cell.display_value.clone()
                },
                tooltip: hyperlink.tooltip.clone().unwrap_or_else(|| "Link".to_string()),
                styling: crate::data::HyperlinkStyling {
                    color: "#0000FF".to_string(), // Blue
                    underline: true,
                    is_visited: false, // Would track this in a real implementation
                },
            }))
        } else {
            Ok(None)
        }
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn get_hyperlinks_in_range(sheet_id: String, start_row: usize, start_col: usize, end_row: usize, end_col: usize) -> Result<Vec<crate::data::CellHyperlinkLocation>, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let mut hyperlinks = Vec::new();
    
    for row in start_row..=end_row {
        for col in start_col..=end_col {
            if let Some(cell) = sheet.cells.get(&(row, col)) {
                if let Some(hyperlink) = &cell.metadata.hyperlink {
                    hyperlinks.push(crate::data::CellHyperlinkLocation {
                        row,
                        col,
                        url: String::new(), // Use an appropriate field from hyperlink or set a default
                        display_text: if let Some(text) = &hyperlink.display_text {
                            if !text.is_empty() {
                                text.clone()
                            } else {
                                cell.display_value.clone()
                            }
                        } else {
                            cell.display_value.clone()
                        },
                    });
                }
            }
        }
    }

    Ok(hyperlinks)
}

// Pivot Table Commands

#[tauri::command]
pub fn create_pivot_table(
    sheet_id: String,
    pivot_table_id: String,
    name: String,
    source_range: String,
    row_fields: Vec<String>,
    column_fields: Vec<String>,
    value_fields: Vec<(String, String)>, // (source_column, aggregation_type)
    filter_fields: Vec<String>,
) -> Result<(), String> {
    use crate::data::{PivotTable, PivotField, PivotFieldType, ValueField, AggregationType};
    
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    // Convert string fields to PivotField structs
    let row_pivot_fields: Vec<PivotField> = row_fields.iter().map(|name| PivotField {
        name: name.clone(),
        field_type: PivotFieldType::Row,
        grouping_options: crate::data::GroupingOptions {
            date_grouping: None,
            number_grouping: None,
            custom_grouping: None,
        },
        show_totals: true,
        sort_order: crate::data::SortOrder::Ascending,
    }).collect();

    let column_pivot_fields: Vec<PivotField> = column_fields.iter().map(|name| PivotField {
        name: name.clone(),
        field_type: PivotFieldType::Column,
        grouping_options: crate::data::GroupingOptions {
            date_grouping: None,
            number_grouping: None,
            custom_grouping: None,
        },
        show_totals: true,
        sort_order: crate::data::SortOrder::Ascending,
    }).collect();

    let filter_pivot_fields: Vec<PivotField> = filter_fields.iter().map(|name| PivotField {
        name: name.clone(),
        field_type: PivotFieldType::Filter,
        grouping_options: crate::data::GroupingOptions {
            date_grouping: None,
            number_grouping: None,
            custom_grouping: None,
        },
        show_totals: false,
        sort_order: crate::data::SortOrder::Ascending,
    }).collect();

    // Convert value fields
    let value_pivot_fields: Vec<ValueField> = value_fields.iter().map(|(col, agg)| {
        let aggregation = match agg.as_str() {
            "sum" => AggregationType::Sum,
            "count" => AggregationType::Count,
            "average" => AggregationType::Average,
            "min" => AggregationType::Min,
            "max" => AggregationType::Max,
            "stddev" => AggregationType::StdDev,
            "var" => AggregationType::Var,
            _ => AggregationType::Sum, // Default
        };
        
        ValueField {
            source_column: col.clone(),
            aggregation_type: aggregation,
            display_name: format!("{} of {}", agg, col),
            number_format: None,
            show_as: None,
        }
    }).collect();

    let pivot_table = PivotTable {
        id: pivot_table_id,
        name,
        source_range,
        row_fields: row_pivot_fields,
        column_fields: column_pivot_fields,
        value_fields: value_pivot_fields,
        filter_fields: filter_pivot_fields,
        calculated_data: Vec::new(),
        row_count: 0,
        col_count: 0,
        position: (0, 0),
    };

    sheet.create_pivot_table(pivot_table)?;
    Ok(())
}

#[tauri::command]
pub fn update_pivot_table(
    sheet_id: String,
    pivot_table_id: String,
    name: Option<String>,
    source_range: Option<String>,
    row_fields: Option<Vec<String>>,
    column_fields: Option<Vec<String>>,
    value_fields: Option<Vec<(String, String)>>,
    filter_fields: Option<Vec<String>>,
) -> Result<(), String> {
    use crate::data::{PivotField, PivotFieldType, ValueField, AggregationType};
    
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    // Get the existing pivot table
    let mut pivot_table = sheet
        .get_pivot_table(&pivot_table_id)
        .ok_or_else(|| "Pivot table not found".to_string())?
        .clone();

    // Update fields if provided
    if let Some(n) = name {
        pivot_table.name = n;
    }
    if let Some(sr) = source_range {
        pivot_table.source_range = sr;
    }
    if let Some(rf) = row_fields {
        pivot_table.row_fields = rf.iter().map(|name| PivotField {
            name: name.clone(),
            field_type: PivotFieldType::Row,
            grouping_options: crate::data::GroupingOptions {
                date_grouping: None,
                number_grouping: None,
                custom_grouping: None,
            },
            show_totals: true,
            sort_order: crate::data::SortOrder::Ascending,
        }).collect();
    }
    if let Some(cf) = column_fields {
        pivot_table.column_fields = cf.iter().map(|name| PivotField {
            name: name.clone(),
            field_type: PivotFieldType::Column,
            grouping_options: crate::data::GroupingOptions {
                date_grouping: None,
                number_grouping: None,
                custom_grouping: None,
            },
            show_totals: true,
            sort_order: crate::data::SortOrder::Ascending,
        }).collect();
    }
    if let Some(vf) = value_fields {
        pivot_table.value_fields = vf.iter().map(|(col, agg)| {
            let aggregation = match agg.as_str() {
                "sum" => AggregationType::Sum,
                "count" => AggregationType::Count,
                "average" => AggregationType::Average,
                "min" => AggregationType::Min,
                "max" => AggregationType::Max,
                "stddev" => AggregationType::StdDev,
                "var" => AggregationType::Var,
                _ => AggregationType::Sum,
            };
            
            ValueField {
                source_column: col.clone(),
                aggregation_type: aggregation,
                display_name: format!("{} of {}", agg, col),
                number_format: None,
                show_as: None,
            }
        }).collect();
    }
    if let Some(ff) = filter_fields {
        pivot_table.filter_fields = ff.iter().map(|name| PivotField {
            name: name.clone(),
            field_type: PivotFieldType::Filter,
            grouping_options: crate::data::GroupingOptions {
                date_grouping: None,
                number_grouping: None,
                custom_grouping: None,
            },
            show_totals: false,
            sort_order: crate::data::SortOrder::Ascending,
        }).collect();
    }

    sheet.update_pivot_table(pivot_table)?;
    Ok(())
}

#[tauri::command]
pub fn refresh_pivot_table(
    sheet_id: String,
    pivot_table_id: String,
) -> Result<(), String> {
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    // Clone the sheet to use as source
    let source_sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?
        .clone();
    
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    sheet.refresh_pivot_table(&pivot_table_id, &source_sheet)?;
    Ok(())
}

#[tauri::command]
pub fn delete_pivot_table(
    sheet_id: String,
    pivot_table_id: String,
) -> Result<(), String> {
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    sheet.delete_pivot_table(&pivot_table_id)?;
    Ok(())
}

#[tauri::command]
pub fn get_pivot_tables(
    sheet_id: String,
) -> Result<Vec<crate::data::PivotTable>, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    Ok(sheet.pivot_tables.clone())
}

// Sparkline Commands

#[tauri::command]
pub fn add_sparkline(
    sheet_id: String,
    row: usize,
    col: usize,
    data_range: String,
    sparkline_type: String,
    line_color: Option<String>,
    fill_color: Option<String>,
    negative_color: Option<String>,
    high_point_color: Option<String>,
    low_point_color: Option<String>,
    show_markers: Option<bool>,
) -> Result<(), String> {
    use crate::data::{Sparkline, SparklineType, SparklineOptions};
    
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let sparkline_type_enum = match sparkline_type.as_str() {
        "line" => SparklineType::Line,
        "column" => SparklineType::Column,
        "winloss" => SparklineType::WinLoss,
        _ => return Err("Invalid sparkline type. Use 'line', 'column', or 'winloss'".to_string()),
    };

    let options = SparklineOptions {
        line_color: line_color.unwrap_or_else(|| "#0078d4".to_string()),
        fill_color: Some(fill_color.unwrap_or_else(|| "#0078d4".to_string())),
        negative_color: Some(negative_color.unwrap_or_else(|| "#f48771".to_string())),
        high_point_color: Some(high_point_color.unwrap_or_else(|| "#4ec9b0".to_string())),
        low_point_color: Some(low_point_color.unwrap_or_else(|| "#f48771".to_string())),
        show_markers: show_markers.unwrap_or(false),
        axis_color: Some("#888".to_string()),
    };

    let sparkline = Sparkline {
        data_range,
        sparkline_type: sparkline_type_enum,
        options,
    };

    // Get or create the cell
    if let Some(cell) = sheet.get_cell(row, col) {
        let mut updated_cell = cell.clone();
        updated_cell.metadata.sparkline = Some(sparkline);
        sheet.set_cell(row, col, updated_cell);
    } else {
        let mut new_cell = crate::data::Cell::new_value(String::new());
        new_cell.metadata.sparkline = Some(sparkline);
        sheet.set_cell(row, col, new_cell);
    }

    Ok(())
}

#[tauri::command]
pub fn update_sparkline(
    sheet_id: String,
    row: usize,
    col: usize,
    data_range: Option<String>,
    sparkline_type: Option<String>,
    line_color: Option<String>,
    fill_color: Option<String>,
    negative_color: Option<String>,
    high_point_color: Option<String>,
    low_point_color: Option<String>,
    show_markers: Option<bool>,
) -> Result<(), String> {
    use crate::data::{SparklineType};
    
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let cell = sheet.get_cell(row, col)
        .ok_or_else(|| "Cell not found".to_string())?;
    
    let mut updated_cell = cell.clone();
    let sparkline = updated_cell.metadata.sparkline.as_mut()
        .ok_or_else(|| "No sparkline found in this cell".to_string())?;

    // Update fields if provided
    if let Some(dr) = data_range {
        sparkline.data_range = dr;
    }
    if let Some(st) = sparkline_type {
        sparkline.sparkline_type = match st.as_str() {
            "line" => SparklineType::Line,
            "column" => SparklineType::Column,
            "winloss" => SparklineType::WinLoss,
            _ => return Err("Invalid sparkline type".to_string()),
        };
    }
    if let Some(lc) = line_color {
        sparkline.options.line_color = lc;
    }
    if let Some(fc) = fill_color {
        sparkline.options.fill_color = Some(fc);
    }
    if let Some(nc) = negative_color {
        sparkline.options.negative_color = Some(nc);
    }
    if let Some(hpc) = high_point_color {
        sparkline.options.high_point_color = Some(hpc);
    }
    if let Some(lpc) = low_point_color {
        sparkline.options.low_point_color = Some(lpc);
    }
    if let Some(sm) = show_markers {
        sparkline.options.show_markers = sm;
    }
    
    sheet.set_cell(row, col, updated_cell);

    Ok(())
}

#[tauri::command]
pub fn delete_sparkline(
    sheet_id: String,
    row: usize,
    col: usize,
) -> Result<(), String> {
    let data_store = DATA_STORE.lock().unwrap();
    let mut workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id_mut(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    let cell = sheet.get_cell(row, col)
        .ok_or_else(|| "Cell not found".to_string())?;
    
    let mut updated_cell = cell.clone();
    updated_cell.metadata.sparkline = None;
    sheet.set_cell(row, col, updated_cell);
    Ok(())
}

#[tauri::command]
pub fn get_sparkline_data(
    sheet_id: String,
    data_range: String,
) -> Result<Vec<f64>, String> {
    let data_store = DATA_STORE.lock().unwrap();
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    let sheet = workbook
        .get_sheet_by_id(&sheet_id)
        .ok_or_else(|| "Sheet not found".to_string())?;

    // Parse the range (e.g., "A1:A10")
    let (start_row, start_col, end_row, end_col) = parse_range_string(&data_range)?;

    let mut values = Vec::new();

    // Extract values from the range
    for row in start_row..=end_row {
        for col in start_col..=end_col {
            if let Some(cell) = sheet.get_cell(row, col) {
                // Try to parse as number
                if let Ok(num) = cell.display_value.parse::<f64>() {
                    values.push(num);
                } else {
                    // If not a number, use 0
                    values.push(0.0);
                }
            } else {
                values.push(0.0);
            }
        }
    }

    Ok(values)
}


// Helper function to parse range strings like "A1:B10"
fn parse_range_string(range_str: &str) -> Result<(usize, usize, usize, usize), String> {
    let parts: Vec<&str> = range_str.split(':').collect();
    if parts.len() != 2 {
        return Err("Invalid range format. Expected format: A1:B10".to_string());
    }

    let (start_col, start_row) = parse_cell_address(parts[0])?;
    let (end_col, end_row) = parse_cell_address(parts[1])?;

    Ok((start_row, start_col, end_row, end_col))
}

// Helper function to parse cell address like "A1"
fn parse_cell_address(addr: &str) -> Result<(usize, usize), String> {
    let mut col_str = String::new();
    let mut row_str = String::new();
    
    for ch in addr.chars() {
        if ch.is_alphabetic() {
            col_str.push(ch);
        } else if ch.is_numeric() {
            row_str.push(ch);
        }
    }
    
    if col_str.is_empty() || row_str.is_empty() {
        return Err(format!("Invalid cell address: {}", addr));
    }
    
    // Convert column letters to number (A=0, B=1, ..., Z=25, AA=26, etc.)
    let mut col = 0usize;
    for ch in col_str.chars() {
        col = col * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1);
    }
    col -= 1; // Convert to 0-indexed
    
    // Parse row number (1-indexed in Excel notation, convert to 0-indexed)
    let row = row_str.parse::<usize>()
        .map_err(|_| format!("Invalid row number: {}", row_str))?;
    
    if row == 0 {
        return Err("Row number must be greater than 0".to_string());
    }
    
    Ok((col, row - 1))
}

// PERFORMANCE OPTIMIZATION: Batch loading commands for Excel-scale performance

#[derive(Debug, Serialize, Deserialize)]
pub struct ConditionalFormatResult {
    pub row: Option<usize>,
    pub col: Option<usize>,
    pub format: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ValidationConfig {
    pub row: Option<usize>,
    pub col: Option<usize>,
    pub rule: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Comment {
    pub row: Option<usize>,
    pub col: Option<usize>,
    pub text: String,
}

#[tauri::command]
pub fn get_conditional_formats_range(
    sheet_id: String,
    start_row: usize,
    end_row: usize,
    start_col: usize,
    end_col: usize,
) -> Result<Vec<ConditionalFormatResult>, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    let mut formats = Vec::new();
    
    // Batch collect conditional formats for the range
    for row in start_row..=end_row.min(crate::data::EXCEL_MAX_ROWS - 1) {
        for col in start_col..=end_col.min(crate::data::EXCEL_MAX_COLS - 1) {
            if let Some(cell) = sheet.cells.get(&(row, col)) {
                // Check if cell has formatting that indicates conditional formatting
                if let Some(format) = &cell.metadata.format {
                    if format.background.is_some() || format.text_format.is_some() {
                        formats.push(ConditionalFormatResult {
                            row: Some(row),
                            col: Some(col),
                            format: format!("has_format:{}", format.background.as_ref().unwrap_or(&"transparent".to_string())),
                        });
                    }
                }
            }
        }
    }
    
    Ok(formats)
}

#[tauri::command]
pub fn get_validations_range(
    sheet_id: String,
    start_row: usize,
    end_row: usize,
    start_col: usize,
    end_col: usize,
) -> Result<Vec<ValidationConfig>, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    let mut validations = Vec::new();
    
    // Batch collect validation rules for the range
    for row in start_row..=end_row.min(crate::data::EXCEL_MAX_ROWS - 1) {
        for col in start_col..=end_col.min(crate::data::EXCEL_MAX_COLS - 1) {
            if let Some(cell) = sheet.cells.get(&(row, col)) {
                if let Some(validation) = &cell.metadata.validation {
                    validations.push(ValidationConfig {
                        row: Some(row),
                        col: Some(col),
                        rule: format!("{:?}", validation.rule), // Convert ValidationRule to string
                    });
                }
            }
        }
    }
    
    Ok(validations)
}

#[tauri::command]
pub fn get_comments_range(
    sheet_id: String,
    start_row: usize,
    end_row: usize,
    start_col: usize,
    end_col: usize,
) -> Result<Vec<Comment>, String> {
    let data_store = DATA_STORE.lock().map_err(|e| e.to_string())?;
    let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
    
    let sheet = workbook.sheets.iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    
    let mut comments = Vec::new();
    
    // Batch collect comments for the range
    for row in start_row..=end_row.min(crate::data::EXCEL_MAX_ROWS - 1) {
        for col in start_col..=end_col.min(crate::data::EXCEL_MAX_COLS - 1) {
            if let Some(cell) = sheet.cells.get(&(row, col)) {
                if let Some(comment) = &cell.metadata.comment {
                    comments.push(Comment {
                        row: Some(row),
                        col: Some(col),
                        text: comment.content.clone(),
                    });
                }
            }
        }
    }
    
    Ok(comments)
}
