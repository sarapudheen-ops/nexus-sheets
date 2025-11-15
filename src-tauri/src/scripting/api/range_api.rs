use super::{APIModule, APIError, NativeFunction, native_fn, validate_sheet_id, validate_range_string};
use crate::scripting::api::cells_api::CellsAPI;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// API for range operations (get/set multiple cells at once)
pub struct RangeAPI {
    cells_api: CellsAPI,
}

impl RangeAPI {
    pub fn new() -> Self {
        RangeAPI {
            cells_api: CellsAPI::new(),
        }
    }

    /// Get values from a range (e.g., "A1:C3")
    pub fn get_range(&self, sheet_id: &str, range: &str) -> Result<Vec<Vec<String>>, APIError> {
        validate_sheet_id(sheet_id)?;
        validate_range_string(range)?;

        let (start_row, start_col, end_row, end_col) = self.parse_range(range)?;
        let mut result = Vec::new();

        for row in start_row..=end_row {
            let mut row_data = Vec::new();
            for col in start_col..=end_col {
                match self.cells_api.get_cell_value(sheet_id, row, col) {
                    Ok(value) => row_data.push(value),
                    Err(_) => row_data.push(String::new()), // Empty cell
                }
            }
            result.push(row_data);
        }

        Ok(result)
    }

    /// Set values to a range
    pub fn set_range(&self, sheet_id: &str, range: &str, data: &[Vec<String>]) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;
        validate_range_string(range)?;

        let (start_row, start_col, _end_row, _end_col) = self.parse_range(range)?;

        for (row_offset, row_data) in data.iter().enumerate() {
            for (col_offset, value) in row_data.iter().enumerate() {
                let row = start_row + row_offset;
                let col = start_col + col_offset;
                
                self.cells_api.set_cell_value(sheet_id, row, col, value)?;
            }
        }

        Ok(())
    }

    /// Copy range to another location
    pub fn copy_range(
        &self,
        from_sheet: &str,
        from_range: &str,
        to_sheet: &str,
        to_row: usize,
        to_col: usize,
    ) -> Result<(), APIError> {
        let data = self.get_range(from_sheet, from_range)?;
        
        // Set data starting at the target position
        for (row_offset, row_data) in data.iter().enumerate() {
            for (col_offset, value) in row_data.iter().enumerate() {
                let target_row = to_row + row_offset;
                let target_col = to_col + col_offset;
                
                self.cells_api.set_cell_value(to_sheet, target_row, target_col, value)?;
            }
        }

        Ok(())
    }

    /// Clear all cells in a range
    pub fn clear_range(&self, sheet_id: &str, range: &str) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;
        validate_range_string(range)?;

        let (start_row, start_col, end_row, end_col) = self.parse_range(range)?;

        for row in start_row..=end_row {
            for col in start_col..=end_col {
                self.cells_api.clear_cell(sheet_id, row, col)?;
            }
        }

        Ok(())
    }

    /// Get range statistics (sum, average, count, etc.)
    pub fn get_range_stats(&self, sheet_id: &str, range: &str) -> Result<RangeStatistics, APIError> {
        let data = self.get_range(sheet_id, range)?;
        
        let mut numeric_values = Vec::new();
        let mut total_cells = 0;
        let mut non_empty_cells = 0;

        for row in &data {
            for cell in row {
                total_cells += 1;
                if !cell.is_empty() {
                    non_empty_cells += 1;
                    if let Ok(num) = cell.parse::<f64>() {
                        numeric_values.push(num);
                    }
                }
            }
        }

        let sum: f64 = numeric_values.iter().sum();
        let count = numeric_values.len();
        let average = if count > 0 { sum / count as f64 } else { 0.0 };
        
        let min = numeric_values.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let max = numeric_values.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));

        Ok(RangeStatistics {
            sum,
            average,
            count,
            min: if min.is_finite() { Some(min) } else { None },
            max: if max.is_finite() { Some(max) } else { None },
            total_cells,
            non_empty_cells,
            numeric_cells: numeric_values.len(),
        })
    }

    /// Apply a formula to each cell in a range
    pub fn apply_formula_to_range(
        &self,
        sheet_id: &str,
        range: &str,
        formula_template: &str,
    ) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;
        validate_range_string(range)?;

        let (start_row, start_col, end_row, end_col) = self.parse_range(range)?;

        for row in start_row..=end_row {
            for col in start_col..=end_col {
                // Replace placeholders in formula template
                let formula = formula_template
                    .replace("{ROW}", &(row + 1).to_string()) // Convert to 1-based
                    .replace("{COL}", &self.col_index_to_letter(col))
                    .replace("{CELL}", &format!("{}{}", self.col_index_to_letter(col), row + 1));
                
                if !formula.starts_with('=') {
                    return Err(APIError::FormulaError("Formula must start with '='".to_string()));
                }
                
                self.cells_api.set_cell_formula(sheet_id, row, col, &formula)?;
            }
        }

        Ok(())
    }

    /// Parse range string into coordinates (simplified implementation)
    fn parse_range(&self, range: &str) -> Result<(usize, usize, usize, usize), APIError> {
        // Handle single cell (e.g., "A1")
        if !range.contains(':') {
            let (row, col) = self.parse_cell_address(range)?;
            return Ok((row, col, row, col));
        }

        // Handle range (e.g., "A1:C3")
        let parts: Vec<&str> = range.split(':').collect();
        if parts.len() != 2 {
            return Err(APIError::InvalidRange(format!("Invalid range format: {}", range)));
        }

        let (start_row, start_col) = self.parse_cell_address(parts[0])?;
        let (end_row, end_col) = self.parse_cell_address(parts[1])?;

        Ok((start_row, start_col, end_row, end_col))
    }

    /// Parse cell address (e.g., "A1" -> (0, 0))
    fn parse_cell_address(&self, address: &str) -> Result<(usize, usize), APIError> {
        let address = address.trim().to_uppercase();
        
        // Find where letters end and numbers begin
        let mut col_str = String::new();
        let mut row_str = String::new();
        let mut found_digit = false;

        for ch in address.chars() {
            if ch.is_ascii_digit() {
                found_digit = true;
                row_str.push(ch);
            } else if ch.is_ascii_alphabetic() && !found_digit {
                col_str.push(ch);
            } else {
                return Err(APIError::InvalidRange(format!("Invalid cell address: {}", address)));
            }
        }

        if col_str.is_empty() || row_str.is_empty() {
            return Err(APIError::InvalidRange(format!("Invalid cell address: {}", address)));
        }

        // Convert column letters to index (A=0, B=1, ..., Z=25, AA=26, etc.)
        let col = self.col_letter_to_index(&col_str)?;
        
        // Convert row number to 0-based index
        let row: usize = row_str.parse()
            .map_err(|_| APIError::InvalidRange(format!("Invalid row number: {}", row_str)))?;
        
        if row == 0 {
            return Err(APIError::InvalidRange("Row numbers must be >= 1".to_string()));
        }
        
        Ok((row - 1, col)) // Convert to 0-based indexing
    }

    /// Convert column letters to index (A=0, B=1, ..., AA=26)
    fn col_letter_to_index(&self, col_str: &str) -> Result<usize, APIError> {
        let mut result = 0;
        for ch in col_str.chars() {
            if !ch.is_ascii_alphabetic() {
                return Err(APIError::InvalidRange(format!("Invalid column: {}", col_str)));
            }
            result = result * 26 + (ch as u8 - b'A' + 1) as usize;
        }
        Ok(result - 1) // Convert to 0-based
    }

    /// Convert column index to letters (0=A, 1=B, ..., 25=Z, 26=AA)
    fn col_index_to_letter(&self, mut col: usize) -> String {
        let mut result = String::new();
        col += 1; // Convert to 1-based
        
        while col > 0 {
            col -= 1; // Adjust for 0-based calculation
            result.insert(0, (b'A' + (col % 26) as u8) as char);
            col /= 26;
        }
        
        result
    }
}

impl Default for RangeAPI {
    fn default() -> Self {
        Self::new()
    }
}

impl APIModule for RangeAPI {
    fn get_native_functions(&self) -> HashMap<String, NativeFunction> {
        let mut functions = HashMap::new();

        // getRange(sheet, range)
        functions.insert(
            "__nexus_native_get_range".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 2 {
                    return Err("getRange requires 2 arguments: sheet, range".to_string());
                }
                
                let sheet_id = &args[0];
                let range = &args[1];
                
                let api = RangeAPI::new();
                match api.get_range(sheet_id, range) {
                    Ok(data) => serde_json::to_string(&data).map_err(|e| e.to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // setRange(sheet, range, data_json)
        functions.insert(
            "__nexus_native_set_range".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 3 {
                    return Err("setRange requires 3 arguments: sheet, range, data".to_string());
                }
                
                let sheet_id = &args[0];
                let range = &args[1];
                let data_json = &args[2];
                
                let data: Vec<Vec<String>> = serde_json::from_str(data_json)
                    .map_err(|_| "Invalid data JSON")?;
                
                let api = RangeAPI::new();
                match api.set_range(sheet_id, range, &data) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // copyRange(fromSheet, fromRange, toSheet, toRow, toCol)
        functions.insert(
            "__nexus_native_copy_range".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 5 {
                    return Err("copyRange requires 5 arguments: fromSheet, fromRange, toSheet, toRow, toCol".to_string());
                }
                
                let from_sheet = &args[0];
                let from_range = &args[1];
                let to_sheet = &args[2];
                let to_row: usize = args[3].parse().map_err(|_| "Invalid row number")?;
                let to_col: usize = args[4].parse().map_err(|_| "Invalid column number")?;
                
                let api = RangeAPI::new();
                match api.copy_range(from_sheet, from_range, to_sheet, to_row, to_col) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // clearRange(sheet, range)
        functions.insert(
            "__nexus_native_clear_range".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 2 {
                    return Err("clearRange requires 2 arguments: sheet, range".to_string());
                }
                
                let sheet_id = &args[0];
                let range = &args[1];
                
                let api = RangeAPI::new();
                match api.clear_range(sheet_id, range) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // getRangeStats(sheet, range)
        functions.insert(
            "__nexus_native_get_range_stats".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 2 {
                    return Err("getRangeStats requires 2 arguments: sheet, range".to_string());
                }
                
                let sheet_id = &args[0];
                let range = &args[1];
                
                let api = RangeAPI::new();
                match api.get_range_stats(sheet_id, range) {
                    Ok(stats) => serde_json::to_string(&stats).map_err(|e| e.to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        functions
    }
}

/// Range statistics for analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RangeStatistics {
    pub sum: f64,
    pub average: f64,
    pub count: usize,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub total_cells: usize,
    pub non_empty_cells: usize,
    pub numeric_cells: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_address_parsing() {
        let api = RangeAPI::new();
        
        assert_eq!(api.parse_cell_address("A1").unwrap(), (0, 0));
        assert_eq!(api.parse_cell_address("B2").unwrap(), (1, 1));
        assert_eq!(api.parse_cell_address("Z26").unwrap(), (25, 25));
        assert_eq!(api.parse_cell_address("AA1").unwrap(), (0, 26));
    }

    #[test]
    fn test_range_parsing() {
        let api = RangeAPI::new();
        
        assert_eq!(api.parse_range("A1").unwrap(), (0, 0, 0, 0));
        assert_eq!(api.parse_range("A1:C3").unwrap(), (0, 0, 2, 2));
        assert_eq!(api.parse_range("B2:D5").unwrap(), (1, 1, 4, 3));
    }

    #[test]
    fn test_column_conversion() {
        let api = RangeAPI::new();
        
        assert_eq!(api.col_letter_to_index("A").unwrap(), 0);
        assert_eq!(api.col_letter_to_index("Z").unwrap(), 25);
        assert_eq!(api.col_letter_to_index("AA").unwrap(), 26);
        
        assert_eq!(api.col_index_to_letter(0), "A");
        assert_eq!(api.col_index_to_letter(25), "Z");
        assert_eq!(api.col_index_to_letter(26), "AA");
    }
}
