use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use chrono::{DateTime, Utc};
use crate::scripting::ScriptEvent;

/// Script storage and management system
pub struct MacroStore {
    scripts_dir: PathBuf,
    scripts: HashMap<String, Script>,
}

/// Individual script/macro definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Script {
    pub id: String,
    pub name: String,
    pub description: String,
    pub code: String,
    pub language: ScriptLanguage,
    pub triggers: Vec<ScriptTrigger>,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub author: Option<String>,
    pub version: u32,
    pub enabled: bool,
    pub permissions: ScriptPermissions,
}

/// Supported script languages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScriptLanguage {
    JavaScript,
    TypeScript, // Future support
}

/// Script execution triggers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScriptTrigger {
    /// Workbook events
    OnOpen,
    OnClose,
    OnBeforeSave,
    OnAfterSave,
    
    /// Sheet events
    OnSheetActivate { sheet_id: Option<String> },
    OnSheetAdd,
    OnSheetDelete { sheet_id: Option<String> },
    OnSheetRename { sheet_id: Option<String> },
    
    /// Cell events
    OnCellChange { 
        sheet_id: Option<String>,
        range: Option<String>,  // e.g., "A1:B10" or None for any cell
    },
    OnCellSelect {
        sheet_id: Option<String>,
        range: Option<String>,
    },
    
    /// Formula events
    OnFormulaError { sheet_id: Option<String> },
    OnCalculationComplete,
    
    /// User interface events
    OnMenuClick { menu_item: String },
    OnButtonClick { button_id: String },
    
    /// Time-based triggers (future implementation)
    OnTimer { interval_ms: u64 },
    OnSchedule { cron_expression: String },
    
    /// Manual execution
    Manual,
}

/// Script permissions for security
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptPermissions {
    /// Can read cell values
    pub can_read_cells: bool,
    /// Can write cell values
    pub can_write_cells: bool,
    /// Can modify sheets (create, delete, rename)
    pub can_modify_sheets: bool,
    /// Can show UI dialogs
    pub can_show_ui: bool,
    /// Can register custom functions
    pub can_register_functions: bool,
    /// Can access network
    pub can_network_access: bool,
    /// Can access file system
    pub can_file_access: bool,
    /// Maximum execution time in milliseconds
    pub max_execution_time_ms: u64,
    /// Maximum memory usage in bytes
    pub max_memory_bytes: usize,
}

impl Default for ScriptPermissions {
    fn default() -> Self {
        ScriptPermissions {
            can_read_cells: true,
            can_write_cells: true,
            can_modify_sheets: false,
            can_show_ui: true,
            can_register_functions: true,
            can_network_access: false,
            can_file_access: false,
            max_execution_time_ms: 30000, // 30 seconds
            max_memory_bytes: 64 * 1024 * 1024, // 64 MB
        }
    }
}

impl MacroStore {
    pub fn new() -> Result<Self, String> {
        let scripts_dir = Self::get_scripts_directory()?;
        
        // Create scripts directory if it doesn't exist
        fs::create_dir_all(&scripts_dir)
            .map_err(|e| format!("Failed to create scripts directory: {}", e))?;
        
        let mut store = MacroStore {
            scripts_dir,
            scripts: HashMap::new(),
        };
        
        // Load existing scripts
        store.load_all_scripts()?;
        
        Ok(store)
    }

    /// Get the scripts directory path
    fn get_scripts_directory() -> Result<PathBuf, String> {
        // Use app data directory for storing scripts
        let app_data_dir = dirs::data_dir()
            .ok_or_else(|| "Could not determine app data directory".to_string())?;
        
        Ok(app_data_dir.join("nexus-sheets").join("scripts"))
    }

    /// Load all scripts from disk
    fn load_all_scripts(&mut self) -> Result<(), String> {
        if !self.scripts_dir.exists() {
            return Ok(());
        }

        let entries = fs::read_dir(&self.scripts_dir)
            .map_err(|e| format!("Failed to read scripts directory: {}", e))?;

        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();
            
            if path.extension().map_or(false, |ext| ext == "json") {
                if let Ok(script) = self.load_script_from_file(&path) {
                    self.scripts.insert(script.id.clone(), script);
                }
            }
        }

        Ok(())
    }

    /// Load a single script from file
    fn load_script_from_file(&self, path: &Path) -> Result<Script, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read script file: {}", e))?;
        
        let script: Script = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse script JSON: {}", e))?;
        
        Ok(script)
    }

    /// Save a script to disk
    fn save_script_to_file(&self, script: &Script) -> Result<(), String> {
        let file_path = self.scripts_dir.join(format!("{}.json", script.id));
        
        let content = serde_json::to_string_pretty(script)
            .map_err(|e| format!("Failed to serialize script: {}", e))?;
        
        fs::write(&file_path, content)
            .map_err(|e| format!("Failed to write script file: {}", e))?;
        
        Ok(())
    }

    /// Save or update a script
    pub fn save_script(&mut self, mut script: Script) -> Result<(), String> {
        // Update modification time
        script.modified_at = Utc::now();
        
        // If it's a new script, set creation time and generate ID if needed
        if script.id.is_empty() {
            script.id = Self::generate_script_id();
            script.created_at = script.modified_at;
        }
        
        // Save to disk
        self.save_script_to_file(&script)?;
        
        // Update in-memory store
        self.scripts.insert(script.id.clone(), script);
        
        Ok(())
    }

    /// Get a script by ID
    pub fn get_script(&self, id: &str) -> Result<Script, String> {
        self.scripts.get(id)
            .cloned()
            .ok_or_else(|| format!("Script with ID '{}' not found", id))
    }

    /// Delete a script
    pub fn delete_script(&mut self, id: &str) -> Result<(), String> {
        // Remove from memory
        if self.scripts.remove(id).is_none() {
            return Err(format!("Script with ID '{}' not found", id));
        }
        
        // Remove file
        let file_path = self.scripts_dir.join(format!("{}.json", id));
        if file_path.exists() {
            fs::remove_file(&file_path)
                .map_err(|e| format!("Failed to delete script file: {}", e))?;
        }
        
        Ok(())
    }

    /// List all scripts
    pub fn list_scripts(&self) -> Result<Vec<Script>, String> {
        Ok(self.scripts.values().cloned().collect())
    }

    /// Get scripts that should be triggered by an event
    pub fn get_scripts_for_event(&self, event: &ScriptEvent) -> Result<Vec<Script>, String> {
        let mut triggered_scripts = Vec::new();
        
        for script in self.scripts.values() {
            if !script.enabled {
                continue;
            }
            
            for trigger in &script.triggers {
                if self.event_matches_trigger(event, trigger) {
                    triggered_scripts.push(script.clone());
                    break; // Only add script once even if multiple triggers match
                }
            }
        }
        
        Ok(triggered_scripts)
    }

    /// Check if an event matches a trigger
    fn event_matches_trigger(&self, event: &ScriptEvent, trigger: &ScriptTrigger) -> bool {
        match (&event.event_type.as_str(), trigger) {
            ("workbook_open", ScriptTrigger::OnOpen) => true,
            ("workbook_close", ScriptTrigger::OnClose) => true,
            ("before_save", ScriptTrigger::OnBeforeSave) => true,
            ("after_save", ScriptTrigger::OnAfterSave) => true,
            
            ("sheet_activate", ScriptTrigger::OnSheetActivate { sheet_id }) => {
                sheet_id.is_none() || sheet_id.as_ref() == event.sheet_id.as_ref()
            },
            ("sheet_add", ScriptTrigger::OnSheetAdd) => true,
            ("sheet_delete", ScriptTrigger::OnSheetDelete { sheet_id }) => {
                sheet_id.is_none() || sheet_id.as_ref() == event.sheet_id.as_ref()
            },
            
            ("cell_change", ScriptTrigger::OnCellChange { sheet_id, range }) => {
                let sheet_match = sheet_id.is_none() || sheet_id.as_ref() == event.sheet_id.as_ref();
                let range_match = range.is_none() || self.cell_in_range(&event.cell_address, range.as_ref());
                sheet_match && range_match
            },
            
            ("formula_error", ScriptTrigger::OnFormulaError { sheet_id }) => {
                sheet_id.is_none() || sheet_id.as_ref() == event.sheet_id.as_ref()
            },
            ("calculation_complete", ScriptTrigger::OnCalculationComplete) => true,
            
            _ => false,
        }
    }

    /// Check if a cell address is within a range (simplified implementation)
    fn cell_in_range(&self, cell_address: &Option<String>, range: &Option<String>) -> bool {
        // Simplified implementation - in real version, would parse ranges properly
        match (cell_address, range) {
            (Some(_), None) => true, // No range filter means all cells
            (Some(addr), Some(r)) => r.contains(addr), // Simple contains check
            _ => false,
        }
    }

    /// Generate a unique script ID
    fn generate_script_id() -> String {
        format!("script_{}", uuid::Uuid::new_v4().to_string().replace('-', "")[..8].to_string())
    }

    /// Create a sample script for testing
    pub fn create_sample_script(&mut self) -> Result<String, String> {
        let sample_script = Script {
            id: Self::generate_script_id(),
            name: "Sample Script".to_string(),
            description: "A sample script that logs cell changes".to_string(),
            code: r#"
// Sample Nexus Sheets Script
nexus.log("Script started!");

// Log when cells change
nexus.on("cellChange", function(event) {
    nexus.log("Cell changed: " + event.cellAddress + " = " + event.newValue);
});

// Example: Set a welcome message
nexus.setCellValue(nexus.getActiveSheet(), 0, 0, "Hello from JavaScript!");

nexus.log("Sample script completed successfully.");
"#.to_string(),
            language: ScriptLanguage::JavaScript,
            triggers: vec![
                ScriptTrigger::OnOpen,
                ScriptTrigger::OnCellChange { sheet_id: None, range: None }
            ],
            created_at: Utc::now(),
            modified_at: Utc::now(),
            author: Some("System".to_string()),
            version: 1,
            enabled: true,
            permissions: ScriptPermissions::default(),
        };
        
        let script_id = sample_script.id.clone();
        self.save_script(sample_script)?;
        Ok(script_id)
    }

    /// Import script from string
    pub fn import_script(&mut self, script_json: &str) -> Result<String, String> {
        let mut script: Script = serde_json::from_str(script_json)
            .map_err(|e| format!("Failed to parse script JSON: {}", e))?;
        
        // Generate new ID to avoid conflicts
        script.id = Self::generate_script_id();
        script.created_at = Utc::now();
        script.modified_at = Utc::now();
        
        let script_id = script.id.clone();
        self.save_script(script)?;
        Ok(script_id)
    }

    /// Export script to JSON string
    pub fn export_script(&self, id: &str) -> Result<String, String> {
        let script = self.get_script(id)?;
        serde_json::to_string_pretty(&script)
            .map_err(|e| format!("Failed to serialize script: {}", e))
    }

    /// Get scripts by trigger type
    pub fn get_scripts_by_trigger(&self, trigger_type: &str) -> Vec<Script> {
        self.scripts
            .values()
            .filter(|script| {
                script.enabled && script.triggers.iter().any(|trigger| {
                    match (trigger_type, trigger) {
                        ("open", ScriptTrigger::OnOpen) => true,
                        ("close", ScriptTrigger::OnClose) => true,
                        ("save", ScriptTrigger::OnBeforeSave | ScriptTrigger::OnAfterSave) => true,
                        ("cell_change", ScriptTrigger::OnCellChange { .. }) => true,
                        ("manual", ScriptTrigger::Manual) => true,
                        _ => false,
                    }
                })
            })
            .cloned()
            .collect()
    }
}

impl Default for MacroStore {
    fn default() -> Self {
        Self::new().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_store() -> (MacroStore, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let mut store = MacroStore {
            scripts_dir: temp_dir.path().to_path_buf(),
            scripts: HashMap::new(),
        };
        fs::create_dir_all(&store.scripts_dir).unwrap();
        (store, temp_dir)
    }

    #[test]
    fn test_script_save_load() {
        let (mut store, _temp_dir) = create_test_store();
        
        let script = Script {
            id: "test_script".to_string(),
            name: "Test Script".to_string(),
            description: "Test".to_string(),
            code: "nexus.log('test');".to_string(),
            language: ScriptLanguage::JavaScript,
            triggers: vec![ScriptTrigger::Manual],
            created_at: Utc::now(),
            modified_at: Utc::now(),
            author: None,
            version: 1,
            enabled: true,
            permissions: ScriptPermissions::default(),
        };
        
        store.save_script(script.clone()).unwrap();
        let loaded_script = store.get_script("test_script").unwrap();
        
        assert_eq!(script.name, loaded_script.name);
        assert_eq!(script.code, loaded_script.code);
    }

    #[test]
    fn test_event_matching() {
        let store = MacroStore::default();
        
        let event = ScriptEvent {
            event_type: "cell_change".to_string(),
            sheet_id: Some("sheet1".to_string()),
            cell_address: Some("A1".to_string()),
            old_value: None,
            new_value: Some("new_value".to_string()),
            user_id: None,
            timestamp: Utc::now(),
        };
        
        let trigger = ScriptTrigger::OnCellChange {
            sheet_id: Some("sheet1".to_string()),
            range: None,
        };
        
        assert!(store.event_matches_trigger(&event, &trigger));
    }
}
