pub mod runtime;
pub mod sandbox;
pub mod api;
pub mod macro_store;
pub mod debugger;

pub use runtime::{ScriptRuntime, ScriptEngine};
pub use sandbox::{SecuritySandbox, SandboxLimits};
pub use api::{NexusAPI, ScriptContext};
pub use macro_store::{MacroStore, Script, ScriptTrigger};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Script execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptResult {
    pub success: bool,
    pub value: Option<String>,
    pub error: Option<String>,
    pub execution_time_ms: u64,
    pub memory_used: usize,
}

/// Script execution context with access to workbook data
#[derive(Debug, Clone)]
pub struct ExecutionContext {
    pub workbook_id: String,
    pub active_sheet_id: String,
    pub user_id: Option<String>,
    pub variables: HashMap<String, String>,
}

/// Event data for script triggers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptEvent {
    pub event_type: String,
    pub sheet_id: Option<String>,
    pub cell_address: Option<String>,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub user_id: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Main scripting engine interface
pub struct ScriptingEngine {
    runtime: ScriptRuntime,
    sandbox: SecuritySandbox,
    macro_store: MacroStore,
}

impl ScriptingEngine {
    pub fn new() -> Result<Self, String> {
        let runtime = ScriptRuntime::new()?;
        let sandbox = SecuritySandbox::new(SandboxLimits::default());
        let macro_store = MacroStore::new()?;

        Ok(ScriptingEngine {
            runtime,
            sandbox,
            macro_store,
        })
    }

    /// Execute a script with the given context
    pub async fn execute_script(
        &mut self,
        script_id: &str,
        context: ExecutionContext,
    ) -> Result<ScriptResult, String> {
        let script = self.macro_store.get_script(script_id)?;
        
        // Apply sandbox limits
        self.sandbox.prepare_execution(&context)?;
        
        // Execute with timeout and resource limits
        let start_time = std::time::Instant::now();
        
        let result = self.runtime.execute(&script.code, context).await;
        
        let execution_time = start_time.elapsed().as_millis() as u64;
        
        match result {
            Ok(value) => Ok(ScriptResult {
                success: true,
                value: Some(value),
                error: None,
                execution_time_ms: execution_time,
                memory_used: self.sandbox.get_memory_usage(),
            }),
            Err(error) => Ok(ScriptResult {
                success: false,
                value: None,
                error: Some(error),
                execution_time_ms: execution_time,
                memory_used: self.sandbox.get_memory_usage(),
            }),
        }
    }

    /// Handle script events (cell changes, sheet activation, etc.)
    pub async fn handle_event(&mut self, event: ScriptEvent) -> Result<Vec<ScriptResult>, String> {
        let triggered_scripts = self.macro_store.get_scripts_for_event(&event)?;
        let mut results = Vec::new();

        for script in triggered_scripts {
            let context = ExecutionContext {
                workbook_id: "current".to_string(), // TODO: Get from event context
                active_sheet_id: event.sheet_id.clone().unwrap_or_default(),
                user_id: event.user_id.clone(),
                variables: HashMap::new(),
            };

            let result = self.execute_script(&script.id, context).await?;
            results.push(result);
        }

        Ok(results)
    }

    /// Register a new script
    pub fn register_script(&mut self, script: Script) -> Result<(), String> {
        self.macro_store.save_script(script)
    }

    /// Get all available scripts
    pub fn list_scripts(&self) -> Result<Vec<Script>, String> {
        self.macro_store.list_scripts()
    }

    /// Delete a script
    pub fn delete_script(&mut self, script_id: &str) -> Result<(), String> {
        self.macro_store.delete_script(script_id)
    }
}

impl Default for ScriptingEngine {
    fn default() -> Self {
        Self::new().unwrap()
    }
}
