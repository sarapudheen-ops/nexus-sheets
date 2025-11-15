use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Script debugger for step-through debugging and breakpoints
pub struct ScriptDebugger {
    breakpoints: Arc<Mutex<HashMap<String, Vec<u32>>>>, // script_id -> line_numbers
    debug_sessions: Arc<Mutex<HashMap<String, DebugSession>>>, // session_id -> session
}

/// Debug session state
#[derive(Debug, Clone)]
pub struct DebugSession {
    pub id: String,
    pub script_id: String,
    pub state: DebugState,
    pub current_line: Option<u32>,
    pub stack_trace: Vec<StackFrame>,
    pub variables: HashMap<String, VariableValue>,
    pub output: Vec<DebugOutput>,
}

/// Debug execution state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DebugState {
    NotStarted,
    Running,
    Paused,
    SteppingOver,
    SteppingInto,
    SteppingOut,
    Finished,
    Error(String),
}

/// Stack frame information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackFrame {
    pub function_name: String,
    pub line_number: u32,
    pub column_number: Option<u32>,
    pub source_file: Option<String>,
}

/// Variable value in debug session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableValue {
    pub name: String,
    pub value: String,
    pub data_type: String,
    pub scope: VariableScope,
}

/// Variable scope
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VariableScope {
    Global,
    Local,
    Parameter,
    Closure,
}

/// Debug output message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugOutput {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub level: OutputLevel,
    pub message: String,
    pub source: Option<String>,
}

/// Output message level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OutputLevel {
    Log,
    Info,
    Warn,
    Error,
    Debug,
}

impl ScriptDebugger {
    pub fn new() -> Self {
        ScriptDebugger {
            breakpoints: Arc::new(Mutex::new(HashMap::new())),
            debug_sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Set a breakpoint at a specific line
    pub fn set_breakpoint(&self, script_id: &str, line_number: u32) -> Result<(), String> {
        let mut breakpoints = self.breakpoints.lock().map_err(|e| e.to_string())?;
        
        let script_breakpoints = breakpoints.entry(script_id.to_string()).or_insert_with(Vec::new);
        
        if !script_breakpoints.contains(&line_number) {
            script_breakpoints.push(line_number);
            script_breakpoints.sort();
        }
        
        Ok(())
    }

    /// Remove a breakpoint
    pub fn remove_breakpoint(&self, script_id: &str, line_number: u32) -> Result<(), String> {
        let mut breakpoints = self.breakpoints.lock().map_err(|e| e.to_string())?;
        
        if let Some(script_breakpoints) = breakpoints.get_mut(script_id) {
            script_breakpoints.retain(|&line| line != line_number);
            if script_breakpoints.is_empty() {
                breakpoints.remove(script_id);
            }
        }
        
        Ok(())
    }

    /// Get all breakpoints for a script
    pub fn get_breakpoints(&self, script_id: &str) -> Result<Vec<u32>, String> {
        let breakpoints = self.breakpoints.lock().map_err(|e| e.to_string())?;
        
        Ok(breakpoints.get(script_id).cloned().unwrap_or_default())
    }

    /// Clear all breakpoints for a script
    pub fn clear_breakpoints(&self, script_id: &str) -> Result<(), String> {
        let mut breakpoints = self.breakpoints.lock().map_err(|e| e.to_string())?;
        breakpoints.remove(script_id);
        Ok(())
    }

    /// Start a new debug session
    pub fn start_debug_session(&self, script_id: &str) -> Result<String, String> {
        let session_id = format!("debug_session_{}", uuid::Uuid::new_v4().to_string().replace('-', "")[..8].to_string());
        
        let session = DebugSession {
            id: session_id.clone(),
            script_id: script_id.to_string(),
            state: DebugState::NotStarted,
            current_line: None,
            stack_trace: Vec::new(),
            variables: HashMap::new(),
            output: Vec::new(),
        };
        
        let mut sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        sessions.insert(session_id.clone(), session);
        
        Ok(session_id)
    }

    /// Get debug session info
    pub fn get_debug_session(&self, session_id: &str) -> Result<DebugSession, String> {
        let sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        
        sessions.get(session_id)
            .cloned()
            .ok_or_else(|| format!("Debug session '{}' not found", session_id))
    }

    /// Update debug session state
    pub fn update_debug_state(&self, session_id: &str, state: DebugState) -> Result<(), String> {
        let mut sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            session.state = state;
            Ok(())
        } else {
            Err(format!("Debug session '{}' not found", session_id))
        }
    }

    /// Set current execution line
    pub fn set_current_line(&self, session_id: &str, line_number: u32) -> Result<(), String> {
        let mut sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            session.current_line = Some(line_number);
            Ok(())
        } else {
            Err(format!("Debug session '{}' not found", session_id))
        }
    }

    /// Add stack frame
    pub fn push_stack_frame(&self, session_id: &str, frame: StackFrame) -> Result<(), String> {
        let mut sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            session.stack_trace.push(frame);
            Ok(())
        } else {
            Err(format!("Debug session '{}' not found", session_id))
        }
    }

    /// Remove stack frame
    pub fn pop_stack_frame(&self, session_id: &str) -> Result<Option<StackFrame>, String> {
        let mut sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            Ok(session.stack_trace.pop())
        } else {
            Err(format!("Debug session '{}' not found", session_id))
        }
    }

    /// Update variable value
    pub fn set_variable(&self, session_id: &str, name: &str, value: VariableValue) -> Result<(), String> {
        let mut sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            session.variables.insert(name.to_string(), value);
            Ok(())
        } else {
            Err(format!("Debug session '{}' not found", session_id))
        }
    }

    /// Get variable value
    pub fn get_variable(&self, session_id: &str, name: &str) -> Result<Option<VariableValue>, String> {
        let sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        
        if let Some(session) = sessions.get(session_id) {
            Ok(session.variables.get(name).cloned())
        } else {
            Err(format!("Debug session '{}' not found", session_id))
        }
    }

    /// Add debug output
    pub fn add_output(&self, session_id: &str, level: OutputLevel, message: &str, source: Option<&str>) -> Result<(), String> {
        let mut sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            let output = DebugOutput {
                timestamp: chrono::Utc::now(),
                level,
                message: message.to_string(),
                source: source.map(|s| s.to_string()),
            };
            session.output.push(output);
            Ok(())
        } else {
            Err(format!("Debug session '{}' not found", session_id))
        }
    }

    /// Check if line has breakpoint
    pub fn has_breakpoint(&self, script_id: &str, line_number: u32) -> bool {
        self.breakpoints
            .lock()
            .map(|bp| {
                bp.get(script_id)
                    .map(|lines| lines.contains(&line_number))
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    }

    /// Continue execution (resume from pause)
    pub fn continue_execution(&self, session_id: &str) -> Result<(), String> {
        self.update_debug_state(session_id, DebugState::Running)
    }

    /// Step over (execute next line)
    pub fn step_over(&self, session_id: &str) -> Result<(), String> {
        self.update_debug_state(session_id, DebugState::SteppingOver)
    }

    /// Step into (enter function call)
    pub fn step_into(&self, session_id: &str) -> Result<(), String> {
        self.update_debug_state(session_id, DebugState::SteppingInto)
    }

    /// Step out (exit current function)
    pub fn step_out(&self, session_id: &str) -> Result<(), String> {
        self.update_debug_state(session_id, DebugState::SteppingOut)
    }

    /// Stop debug session
    pub fn stop_debug_session(&self, session_id: &str) -> Result<(), String> {
        let mut sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        
        if sessions.remove(session_id).is_some() {
            Ok(())
        } else {
            Err(format!("Debug session '{}' not found", session_id))
        }
    }

    /// Get all active debug sessions
    pub fn get_active_sessions(&self) -> Result<Vec<String>, String> {
        let sessions = self.debug_sessions.lock().map_err(|e| e.to_string())?;
        Ok(sessions.keys().cloned().collect())
    }

    /// Evaluate expression in debug context
    pub fn evaluate_expression(&self, session_id: &str, expression: &str) -> Result<String, String> {
        // TODO: Implement expression evaluation in debug context
        // This would involve evaluating JavaScript expressions using the current variable state
        Ok(format!("Evaluating: {}", expression))
    }
}

impl Default for ScriptDebugger {
    fn default() -> Self {
        Self::new()
    }
}

/// Debug command for controlling execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DebugCommand {
    SetBreakpoint { script_id: String, line: u32 },
    RemoveBreakpoint { script_id: String, line: u32 },
    Continue { session_id: String },
    StepOver { session_id: String },
    StepInto { session_id: String },
    StepOut { session_id: String },
    Stop { session_id: String },
    Evaluate { session_id: String, expression: String },
}

/// Debug event for notifying UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DebugEvent {
    SessionStarted { session_id: String },
    Paused { session_id: String, line: u32 },
    Resumed { session_id: String },
    VariableChanged { session_id: String, name: String, value: String },
    Output { session_id: String, message: String, level: OutputLevel },
    Error { session_id: String, error: String },
    SessionEnded { session_id: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_breakpoint_management() {
        let debugger = ScriptDebugger::new();
        
        debugger.set_breakpoint("script1", 10).unwrap();
        debugger.set_breakpoint("script1", 20).unwrap();
        
        let breakpoints = debugger.get_breakpoints("script1").unwrap();
        assert_eq!(breakpoints, vec![10, 20]);
        
        assert!(debugger.has_breakpoint("script1", 10));
        assert!(!debugger.has_breakpoint("script1", 15));
        
        debugger.remove_breakpoint("script1", 10).unwrap();
        assert!(!debugger.has_breakpoint("script1", 10));
    }

    #[test]
    fn test_debug_session() {
        let debugger = ScriptDebugger::new();
        
        let session_id = debugger.start_debug_session("script1").unwrap();
        
        let session = debugger.get_debug_session(&session_id).unwrap();
        assert_eq!(session.script_id, "script1");
        assert!(matches!(session.state, DebugState::NotStarted));
        
        debugger.update_debug_state(&session_id, DebugState::Running).unwrap();
        let session = debugger.get_debug_session(&session_id).unwrap();
        assert!(matches!(session.state, DebugState::Running));
    }

    #[test]
    fn test_variable_management() {
        let debugger = ScriptDebugger::new();
        let session_id = debugger.start_debug_session("script1").unwrap();
        
        let var = VariableValue {
            name: "x".to_string(),
            value: "42".to_string(),
            data_type: "number".to_string(),
            scope: VariableScope::Local,
        };
        
        debugger.set_variable(&session_id, "x", var.clone()).unwrap();
        
        let retrieved = debugger.get_variable(&session_id, "x").unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().value, "42");
    }
}
