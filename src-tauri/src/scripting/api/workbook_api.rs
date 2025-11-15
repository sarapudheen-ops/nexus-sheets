use super::{APIModule, APIError, NativeFunction, native_fn, validate_sheet_id};
use crate::commands::{create_sheet as cmd_create_sheet, delete_sheet as cmd_delete_sheet};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// API for workbook operations (sheets, navigation, etc.)
pub struct WorkbookAPI;

impl WorkbookAPI {
    pub fn new() -> Self {
        WorkbookAPI
    }

    /// Get the currently active sheet ID
    pub fn get_active_sheet(&self) -> Result<String, APIError> {
        // TODO: Implement get_active_sheet command
        // For now, return a default sheet ID
        Ok("sheet1".to_string())
    }

    /// Set the active sheet
    pub fn set_active_sheet(&self, sheet_id: &str) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;
        
        // TODO: Implement set_active_sheet command
        // For now, just return success
        Ok(())
    }

    /// Create a new sheet
    pub fn create_sheet(&self, name: &str) -> Result<String, APIError> {
        if name.is_empty() {
            return Err(APIError::InvalidArguments("Sheet name cannot be empty".to_string()));
        }

        match cmd_create_sheet(name.to_string()) {
            Ok(sheet_id) => Ok(sheet_id),
            Err(e) => Err(APIError::InternalError(format!("Failed to create sheet: {}", e))),
        }
    }

    /// Delete a sheet
    pub fn delete_sheet(&self, sheet_id: &str) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;

        match cmd_delete_sheet(sheet_id.to_string()) {
            Ok(_) => Ok(()),
            Err(e) => Err(APIError::InternalError(format!("Failed to delete sheet: {}", e))),
        }
    }

    /// Get list of all sheets
    pub fn get_sheets(&self) -> Result<Vec<SheetInfo>, APIError> {
        // TODO: Implement get_sheets command
        // For now, return mock data
        Ok(vec![
            SheetInfo {
                id: "sheet1".to_string(),
                name: "Sheet1".to_string(),
                index: 0,
                visible: true,
                protected: false,
            },
        ])
    }

    /// Rename a sheet
    pub fn rename_sheet(&self, sheet_id: &str, new_name: &str) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;
        
        if new_name.is_empty() {
            return Err(APIError::InvalidArguments("Sheet name cannot be empty".to_string()));
        }

        // TODO: Implement rename_sheet command
        Ok(())
    }

    /// Move sheet to new position
    pub fn move_sheet(&self, sheet_id: &str, new_index: usize) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;

        // TODO: Implement move_sheet command
        Ok(())
    }

    /// Hide/show sheet
    pub fn set_sheet_visibility(&self, sheet_id: &str, visible: bool) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;

        // TODO: Implement set_sheet_visibility command
        Ok(())
    }

    /// Protect/unprotect sheet
    pub fn set_sheet_protection(&self, sheet_id: &str, protected: bool, password: Option<&str>) -> Result<(), APIError> {
        validate_sheet_id(sheet_id)?;

        // TODO: Implement sheet protection
        Ok(())
    }

    /// Copy sheet
    pub fn copy_sheet(&self, sheet_id: &str, new_name: &str) -> Result<String, APIError> {
        validate_sheet_id(sheet_id)?;
        
        if new_name.is_empty() {
            return Err(APIError::InvalidArguments("New sheet name cannot be empty".to_string()));
        }

        // TODO: Implement copy_sheet command
        // For now, create new sheet with the name
        self.create_sheet(new_name)
    }

    /// Get workbook metadata
    pub fn get_workbook_info(&self) -> Result<WorkbookInfo, APIError> {
        // TODO: Implement get_workbook_info command
        Ok(WorkbookInfo {
            name: "Untitled Workbook".to_string(),
            path: None,
            created_at: chrono::Utc::now(),
            modified_at: chrono::Utc::now(),
            author: None,
            read_only: false,
            has_unsaved_changes: false,
        })
    }

    /// Save workbook
    pub fn save_workbook(&self, path: Option<&str>) -> Result<(), APIError> {
        // TODO: Implement save_workbook command
        Ok(())
    }

    /// Set workbook properties
    pub fn set_workbook_property(&self, key: &str, value: &str) -> Result<(), APIError> {
        if key.is_empty() {
            return Err(APIError::InvalidArguments("Property key cannot be empty".to_string()));
        }

        // TODO: Implement set_workbook_property command
        Ok(())
    }
}

impl Default for WorkbookAPI {
    fn default() -> Self {
        Self::new()
    }
}

impl APIModule for WorkbookAPI {
    fn get_native_functions(&self) -> HashMap<String, NativeFunction> {
        let mut functions = HashMap::new();

        // getActiveSheet()
        functions.insert(
            "__nexus_native_get_active_sheet".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if !args.is_empty() {
                    return Err("getActiveSheet takes no arguments".to_string());
                }
                
                let api = WorkbookAPI::new();
                match api.get_active_sheet() {
                    Ok(sheet_id) => Ok(sheet_id),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // setActiveSheet(sheetId)
        functions.insert(
            "__nexus_native_set_active_sheet".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 1 {
                    return Err("setActiveSheet requires 1 argument: sheetId".to_string());
                }
                
                let sheet_id = &args[0];
                let api = WorkbookAPI::new();
                match api.set_active_sheet(sheet_id) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // createSheet(name)
        functions.insert(
            "__nexus_native_create_sheet".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 1 {
                    return Err("createSheet requires 1 argument: name".to_string());
                }
                
                let name = &args[0];
                let api = WorkbookAPI::new();
                match api.create_sheet(name) {
                    Ok(sheet_id) => Ok(sheet_id),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // deleteSheet(sheetId)
        functions.insert(
            "__nexus_native_delete_sheet".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 1 {
                    return Err("deleteSheet requires 1 argument: sheetId".to_string());
                }
                
                let sheet_id = &args[0];
                let api = WorkbookAPI::new();
                match api.delete_sheet(sheet_id) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // getSheets()
        functions.insert(
            "__nexus_native_get_sheets".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if !args.is_empty() {
                    return Err("getSheets takes no arguments".to_string());
                }
                
                let api = WorkbookAPI::new();
                match api.get_sheets() {
                    Ok(sheets) => serde_json::to_string(&sheets).map_err(|e| e.to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // renameSheet(sheetId, newName)
        functions.insert(
            "__nexus_native_rename_sheet".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 2 {
                    return Err("renameSheet requires 2 arguments: sheetId, newName".to_string());
                }
                
                let sheet_id = &args[0];
                let new_name = &args[1];
                let api = WorkbookAPI::new();
                match api.rename_sheet(sheet_id, new_name) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // copySheet(sheetId, newName)
        functions.insert(
            "__nexus_native_copy_sheet".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 2 {
                    return Err("copySheet requires 2 arguments: sheetId, newName".to_string());
                }
                
                let sheet_id = &args[0];
                let new_name = &args[1];
                let api = WorkbookAPI::new();
                match api.copy_sheet(sheet_id, new_name) {
                    Ok(new_sheet_id) => Ok(new_sheet_id),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // saveWorkbook(path?)
        functions.insert(
            "__nexus_native_save_workbook".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() > 1 {
                    return Err("saveWorkbook takes 0 or 1 argument: path (optional)".to_string());
                }
                
                let path = args.first().map(|s| s.as_str());
                let api = WorkbookAPI::new();
                match api.save_workbook(path) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        functions
    }
}

/// Sheet information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetInfo {
    pub id: String,
    pub name: String,
    pub index: usize,
    pub visible: bool,
    pub protected: bool,
}

/// Workbook information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkbookInfo {
    pub name: String,
    pub path: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub modified_at: chrono::DateTime<chrono::Utc>,
    pub author: Option<String>,
    pub read_only: bool,
    pub has_unsaved_changes: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sheet_validation() {
        let api = WorkbookAPI::new();
        
        assert!(api.create_sheet("Test Sheet").is_ok());
        assert!(api.create_sheet("").is_err());
        assert!(api.rename_sheet("sheet1", "New Name").is_ok());
        assert!(api.rename_sheet("sheet1", "").is_err());
    }

    #[test]
    fn test_sheet_info_serialization() {
        let sheet = SheetInfo {
            id: "sheet1".to_string(),
            name: "Test Sheet".to_string(),
            index: 0,
            visible: true,
            protected: false,
        };
        
        let json = serde_json::to_string(&sheet).unwrap();
        let parsed: SheetInfo = serde_json::from_str(&json).unwrap();
        
        assert_eq!(sheet.id, parsed.id);
        assert_eq!(sheet.name, parsed.name);
    }
}
