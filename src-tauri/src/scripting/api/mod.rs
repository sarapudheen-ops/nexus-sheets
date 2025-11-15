pub mod cells_api;
pub mod range_api;
pub mod workbook_api;
pub mod events_api;
pub mod ui_api;

use crate::scripting::ExecutionContext;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Main API interface for Nexus Sheets JavaScript runtime
pub struct NexusAPI {
    pub cells: cells_api::CellsAPI,
    pub ranges: range_api::RangeAPI,
    pub workbook: workbook_api::WorkbookAPI,
    pub events: events_api::EventsAPI,
    pub ui: ui_api::UIAPI,
}

impl NexusAPI {
    pub fn new() -> Self {
        NexusAPI {
            cells: cells_api::CellsAPI::new(),
            ranges: range_api::RangeAPI::new(),
            workbook: workbook_api::WorkbookAPI::new(),
            events: events_api::EventsAPI::new(),
            ui: ui_api::UIAPI::new(),
        }
    }

    /// Register all native functions with the JavaScript runtime
    pub fn register_native_functions(&self) -> HashMap<String, NativeFunction> {
        let mut functions = HashMap::new();
        
        // Cell functions
        functions.extend(self.cells.get_native_functions());
        
        // Range functions
        functions.extend(self.ranges.get_native_functions());
        
        // Workbook functions
        functions.extend(self.workbook.get_native_functions());
        
        // Event functions
        functions.extend(self.events.get_native_functions());
        
        // UI functions
        functions.extend(self.ui.get_native_functions());
        
        functions
    }
}

impl Default for NexusAPI {
    fn default() -> Self {
        Self::new()
    }
}

/// Script context with access to workbook data and API
#[derive(Debug, Clone)]
pub struct ScriptContext {
    pub execution_context: ExecutionContext,
    pub api: NexusAPI,
}

impl ScriptContext {
    pub fn new(execution_context: ExecutionContext) -> Self {
        ScriptContext {
            execution_context,
            api: NexusAPI::new(),
        }
    }
}

/// Native function signature for JavaScript bindings
pub type NativeFunction = Box<dyn Fn(&[String]) -> Result<String, String> + Send + Sync>;

/// Helper to create a properly typed native function
pub fn native_fn<F>(f: F) -> NativeFunction
where
    F: Fn(&[String]) -> Result<String, String> + Send + Sync + 'static,
{
    Box::new(f)
}

/// API result wrapper for consistent error handling
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APIResult<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> APIResult<T> {
    pub fn success(data: T) -> Self {
        APIResult {
            success: true,
            data: Some(data),
            error: None,
        }
    }
    
    pub fn error(message: String) -> Self {
        APIResult {
            success: false,
            data: None,
            error: Some(message),
        }
    }
}

/// Convert API result to JSON string for JavaScript
impl<T: Serialize> APIResult<T> {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| {
            r#"{"success":false,"data":null,"error":"Failed to serialize result"}"#.to_string()
        })
    }
}

/// Helper macros for API function registration
#[macro_export]
macro_rules! register_api_function {
    ($name:expr, $func:expr) => {{
        let func_name = $name.to_string();
        let func_impl = $func;
        (func_name, Box::new(func_impl) as NativeFunction)
    }};
}

/// Trait for API modules to implement
pub trait APIModule {
    fn get_native_functions(&self) -> HashMap<String, NativeFunction>;
}

/// Common error types for API operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum APIError {
    InvalidArguments(String),
    CellNotFound(String),
    SheetNotFound(String),
    PermissionDenied(String),
    InvalidRange(String),
    FormulaError(String),
    InternalError(String),
}

impl APIError {
    pub fn message(&self) -> String {
        match self {
            APIError::InvalidArguments(msg) => format!("Invalid arguments: {}", msg),
            APIError::CellNotFound(addr) => format!("Cell not found: {}", addr),
            APIError::SheetNotFound(name) => format!("Sheet not found: {}", name),
            APIError::PermissionDenied(op) => format!("Permission denied: {}", op),
            APIError::InvalidRange(range) => format!("Invalid range: {}", range),
            APIError::FormulaError(msg) => format!("Formula error: {}", msg),
            APIError::InternalError(msg) => format!("Internal error: {}", msg),
        }
    }
}

/// Validate common API parameters
pub fn validate_sheet_id(sheet_id: &str) -> Result<(), APIError> {
    if sheet_id.is_empty() {
        return Err(APIError::InvalidArguments("Sheet ID cannot be empty".to_string()));
    }
    Ok(())
}

pub fn validate_cell_coordinates(row: usize, col: usize) -> Result<(), APIError> {
    if row >= crate::data::EXCEL_MAX_ROWS {
        return Err(APIError::InvalidArguments(format!(
            "Row {} exceeds maximum of {}",
            row,
            crate::data::EXCEL_MAX_ROWS - 1
        )));
    }
    if col >= crate::data::EXCEL_MAX_COLS {
        return Err(APIError::InvalidArguments(format!(
            "Column {} exceeds maximum of {}",
            col,
            crate::data::EXCEL_MAX_COLS - 1
        )));
    }
    Ok(())
}

pub fn validate_range_string(range: &str) -> Result<(), APIError> {
    if range.is_empty() {
        return Err(APIError::InvalidArguments("Range cannot be empty".to_string()));
    }
    
    // Basic validation - in real implementation, use full range parser
    if !range.contains(':') && !range.chars().any(|c| c.is_ascii_digit()) {
        return Err(APIError::InvalidRange(format!("Invalid range format: {}", range)));
    }
    
    Ok(())
}
