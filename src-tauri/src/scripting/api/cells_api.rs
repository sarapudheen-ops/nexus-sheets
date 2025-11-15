use super::{APIModule, APIResult, APIError, NativeFunction, native_fn, validate_sheet_id, validate_cell_coordinates};
use crate::commands::{get_cell_value as cmd_get_cell_value, set_cell_value as cmd_set_cell_value};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// API for cell operations (get/set value, formula, format)
pub struct CellsAPI;

impl CellsAPI {
    pub fn new() -> Self {
        CellsAPI
    }

    /// Get cell value at specified coordinates
    pub fn get_cell_value(&self, sheet_id: &str, row: usize, col: usize) -> Result<String, APIError> {
        validate_sheet_id(sheet_id)?;
        validate_cell_coordinates(row, col)?;

        // Call existing command function
        match cmd_get_cell_value(sheet_id.to_string(), row, col) {
            Ok(value) => Ok(value),
            Err(e) => Err(APIError::CellNotFound(format!("{}:{}:{}", sheet_id, row, col))),
        }
    }

    /// Set cell value at specified coordinates
    pub fn set_cell_value(&self, sheet_id: &str, row: usize, col: usize, value: &str) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;
        validate_cell_coordinates(row, col)?;

        // Call existing command function
        match cmd_set_cell_value(sheet_id.to_string(), row, col, value.to_string()) {
            Ok(_) => Ok(()),
            Err(e) => Err(APIError::InternalError(format!("Failed to set cell value: {}", e))),
        }
    }

    /// Get cell formula at specified coordinates
    pub fn get_cell_formula(&self, sheet_id: &str, row: usize, col: usize) -> Result<String, APIError> {
        validate_sheet_id(sheet_id)?;
        validate_cell_coordinates(row, col)?;

        // TODO: Implement get_cell_formula command
        // For now, return empty string for non-formula cells
        Ok("".to_string())
    }

    /// Set cell formula at specified coordinates
    pub fn set_cell_formula(&self, sheet_id: &str, row: usize, col: usize, formula: &str) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;
        validate_cell_coordinates(row, col)?;

        if !formula.starts_with('=') {
            return Err(APIError::FormulaError("Formula must start with '='".to_string()));
        }

        // Use set_cell_value for now - formulas are handled automatically
        self.set_cell_value(sheet_id, row, col, formula)
    }

    /// Get cell format information
    pub fn get_cell_format(&self, sheet_id: &str, row: usize, col: usize) -> Result<CellFormat, APIError> {
        validate_sheet_id(sheet_id)?;
        validate_cell_coordinates(row, col)?;

        // TODO: Implement get_cell_format command
        // Return default format for now
        Ok(CellFormat::default())
    }

    /// Set cell format
    pub fn set_cell_format(&self, sheet_id: &str, row: usize, col: usize, format: &CellFormat) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;
        validate_cell_coordinates(row, col)?;

        // TODO: Implement set_cell_format command
        // For now, just return success
        Ok(())
    }

    /// Clear cell content and formatting
    pub fn clear_cell(&self, sheet_id: &str, row: usize, col: usize) -> Result<(), APIError> {
        self.set_cell_value(sheet_id, row, col, "")
    }

    /// Copy cell to another location
    pub fn copy_cell(&self, 
        from_sheet: &str, from_row: usize, from_col: usize,
        to_sheet: &str, to_row: usize, to_col: usize
    ) -> Result<(), APIError> {
        let value = self.get_cell_value(from_sheet, from_row, from_col)?;
        self.set_cell_value(to_sheet, to_row, to_col, &value)
    }
}

impl Default for CellsAPI {
    fn default() -> Self {
        Self::new()
    }
}

impl APIModule for CellsAPI {
    fn get_native_functions(&self) -> HashMap<String, NativeFunction> {
        let mut functions = HashMap::new();

        // getCellValue(sheet, row, col)
        functions.insert(
            "__nexus_native_get_cell_value".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 3 {
                    return Err("getCellValue requires 3 arguments: sheet, row, col".to_string());
                }
                
                let sheet_id = &args[0];
                let row: usize = args[1].parse().map_err(|_| "Invalid row number")?;
                let col: usize = args[2].parse().map_err(|_| "Invalid column number")?;
                
                let api = CellsAPI::new();
                match api.get_cell_value(sheet_id, row, col) {
                    Ok(value) => Ok(value),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // setCellValue(sheet, row, col, value)
        functions.insert(
            "__nexus_native_set_cell_value".to_string(),
            Box::new(|args: &[String]| -> Result<String, String> {
                if args.len() != 4 {
                    return Err("setCellValue requires 4 arguments: sheet, row, col, value".to_string());
                }
                
                let sheet_id = &args[0];
                let row: usize = args[1].parse().map_err(|_| "Invalid row number")?;
                let col: usize = args[2].parse().map_err(|_| "Invalid column number")?;
                let value = &args[3];
                
                let api = CellsAPI::new();
                match api.set_cell_value(sheet_id, row, col, value) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // getCellFormula(sheet, row, col)
        functions.insert(
            "__nexus_native_get_cell_formula".to_string(),
            Box::new(|args: &[String]| -> Result<String, String> {
                if args.len() != 3 {
                    return Err("getCellFormula requires 3 arguments: sheet, row, col".to_string());
                }
                
                let sheet_id = &args[0];
                let row: usize = args[1].parse().map_err(|_| "Invalid row number")?;
                let col: usize = args[2].parse().map_err(|_| "Invalid column number")?;
                
                let api = CellsAPI::new();
                match api.get_cell_formula(sheet_id, row, col) {
                    Ok(formula) => Ok(formula),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // setCellFormat(sheet, row, col, format_json)
        functions.insert(
            "__nexus_native_set_cell_format".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 4 {
                    return Err("setCellFormat requires 4 arguments: sheet, row, col, format".to_string());
                }
                
                let sheet_id = &args[0];
                let row: usize = args[1].parse().map_err(|_| "Invalid row number")?;
                let col: usize = args[2].parse().map_err(|_| "Invalid column number")?;
                let format_json = &args[3];
                
                // Parse format from JSON
                let format: CellFormat = serde_json::from_str(format_json)
                    .map_err(|_| "Invalid format JSON")?;
                
                let api = CellsAPI::new();
                match api.set_cell_format(sheet_id, row, col, &format) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // clearCell(sheet, row, col)
        functions.insert(
            "__nexus_native_clear_cell".to_string(),
            Box::new(|args: &[String]| -> Result<String, String> {
                if args.len() != 3 {
                    return Err("clearCell requires 3 arguments: sheet, row, col".to_string());
                }
                
                let sheet_id = &args[0];
                let row: usize = args[1].parse().map_err(|_| "Invalid row number")?;
                let col: usize = args[2].parse().map_err(|_| "Invalid column number")?;
                
                let api = CellsAPI::new();
                match api.clear_cell(sheet_id, row, col) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        functions
    }
}

/// Cell formatting structure for JavaScript API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellFormat {
    pub font_family: Option<String>,
    pub font_size: Option<u8>,
    pub font_color: Option<String>,
    pub background_color: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub number_format: Option<String>,
    pub alignment: Option<String>, // "left", "center", "right"
    pub vertical_alignment: Option<String>, // "top", "middle", "bottom"
}

impl Default for CellFormat {
    fn default() -> Self {
        CellFormat {
            font_family: None,
            font_size: None,
            font_color: None,
            background_color: None,
            bold: false,
            italic: false,
            underline: false,
            number_format: None,
            alignment: None,
            vertical_alignment: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_coordinates_validation() {
        assert!(validate_cell_coordinates(0, 0).is_ok());
        assert!(validate_cell_coordinates(1000, 1000).is_ok());
        assert!(validate_cell_coordinates(crate::data::EXCEL_MAX_ROWS, 0).is_err());
        assert!(validate_cell_coordinates(0, crate::data::EXCEL_MAX_COLS).is_err());
    }

    #[test]
    fn test_cell_format_serialization() {
        let format = CellFormat {
            bold: true,
            font_color: Some("#FF0000".to_string()),
            ..Default::default()
        };
        
        let json = serde_json::to_string(&format).unwrap();
        let parsed: CellFormat = serde_json::from_str(&json).unwrap();
        
        assert_eq!(format.bold, parsed.bold);
        assert_eq!(format.font_color, parsed.font_color);
    }
}
