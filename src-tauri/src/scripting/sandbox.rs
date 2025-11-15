use crate::scripting::ExecutionContext;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Security sandbox for script execution
pub struct SecuritySandbox {
    limits: SandboxLimits,
    execution_stats: Arc<Mutex<ExecutionStats>>,
    blocked_apis: HashSet<String>,
}

/// Resource limits for script execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxLimits {
    /// Maximum execution time in milliseconds
    pub max_execution_time_ms: u64,
    /// Maximum memory usage in bytes
    pub max_memory_bytes: usize,
    /// Maximum stack depth
    pub max_stack_depth: usize,
    /// Maximum number of function calls
    pub max_function_calls: usize,
    /// Maximum number of loops iterations
    pub max_loop_iterations: usize,
    /// Allow network access
    pub allow_network: bool,
    /// Allow file system access
    pub allow_file_system: bool,
    /// Allowed API functions
    pub allowed_apis: Vec<String>,
}

impl Default for SandboxLimits {
    fn default() -> Self {
        SandboxLimits {
            max_execution_time_ms: 30000, // 30 seconds
            max_memory_bytes: 64 * 1024 * 1024, // 64 MB
            max_stack_depth: 1000,
            max_function_calls: 100000,
            max_loop_iterations: 1000000,
            allow_network: false,
            allow_file_system: false,
            allowed_apis: vec![
                // Core Nexus API functions
                "getCellValue".to_string(),
                "setCellValue".to_string(),
                "getCellFormula".to_string(),
                "setCellFormat".to_string(),
                "getRange".to_string(),
                "setRange".to_string(),
                "createSheet".to_string(),
                "deleteSheet".to_string(),
                "getSheets".to_string(),
                "showDialog".to_string(),
                "showInputDialog".to_string(),
                "registerFunction".to_string(),
                "log".to_string(),
                "sleep".to_string(),
                
                // Safe JavaScript functions
                "JSON.parse".to_string(),
                "JSON.stringify".to_string(),
                "Math.*".to_string(),
                "String.*".to_string(),
                "Array.*".to_string(),
                "Object.*".to_string(),
                "Date.*".to_string(),
                "console.log".to_string(),
                "console.error".to_string(),
            ],
        }
    }
}

/// Runtime execution statistics
#[derive(Debug, Default)]
struct ExecutionStats {
    start_time: Option<Instant>,
    memory_used: usize,
    function_calls: usize,
    loop_iterations: usize,
    stack_depth: usize,
    api_calls: usize,
}

impl SecuritySandbox {
    pub fn new(limits: SandboxLimits) -> Self {
        let blocked_apis = Self::generate_blocked_apis(&limits);
        
        SecuritySandbox {
            limits,
            execution_stats: Arc::new(Mutex::new(ExecutionStats::default())),
            blocked_apis,
        }
    }

    /// Generate list of blocked APIs based on limits
    fn generate_blocked_apis(limits: &SandboxLimits) -> HashSet<String> {
        let mut blocked = HashSet::new();
        
        // Always block dangerous functions
        let dangerous_functions = vec![
            "eval",
            "Function",
            "setTimeout",
            "setInterval",
            "clearTimeout",
            "clearInterval",
            "XMLHttpRequest",
            "fetch",
            "import",
            "require",
            "process",
            "__dirname",
            "__filename",
            "global",
            "globalThis",
            "window",
            "document",
            "navigator",
        ];
        
        for func in dangerous_functions {
            blocked.insert(func.to_string());
        }
        
        // Block network functions if not allowed
        if !limits.allow_network {
            blocked.insert("XMLHttpRequest".to_string());
            blocked.insert("fetch".to_string());
            blocked.insert("WebSocket".to_string());
        }
        
        // Block file system functions if not allowed
        if !limits.allow_file_system {
            blocked.insert("readFile".to_string());
            blocked.insert("writeFile".to_string());
            blocked.insert("fs".to_string());
        }
        
        blocked
    }

    /// Prepare execution environment with security checks
    pub fn prepare_execution(&mut self, _context: &ExecutionContext) -> Result<(), String> {
        let mut stats = self.execution_stats.lock().map_err(|e| e.to_string())?;
        
        // Reset execution statistics
        *stats = ExecutionStats {
            start_time: Some(Instant::now()),
            ..Default::default()
        };
        
        Ok(())
    }

    /// Check if execution should continue (called periodically during execution)
    pub fn check_execution_limits(&self) -> Result<(), String> {
        let stats = self.execution_stats.lock().map_err(|e| e.to_string())?;
        
        // Check execution time
        if let Some(start_time) = stats.start_time {
            let elapsed = start_time.elapsed();
            if elapsed.as_millis() as u64 > self.limits.max_execution_time_ms {
                return Err(format!(
                    "Script execution timeout: {}ms exceeds limit of {}ms",
                    elapsed.as_millis(),
                    self.limits.max_execution_time_ms
                ));
            }
        }
        
        // Check memory usage
        if stats.memory_used > self.limits.max_memory_bytes {
            return Err(format!(
                "Script memory limit exceeded: {} bytes exceeds limit of {} bytes",
                stats.memory_used,
                self.limits.max_memory_bytes
            ));
        }
        
        // Check function call limit
        if stats.function_calls > self.limits.max_function_calls {
            return Err(format!(
                "Script function call limit exceeded: {} calls exceeds limit of {}",
                stats.function_calls,
                self.limits.max_function_calls
            ));
        }
        
        // Check loop iteration limit
        if stats.loop_iterations > self.limits.max_loop_iterations {
            return Err(format!(
                "Script loop iteration limit exceeded: {} iterations exceeds limit of {}",
                stats.loop_iterations,
                self.limits.max_loop_iterations
            ));
        }
        
        // Check stack depth
        if stats.stack_depth > self.limits.max_stack_depth {
            return Err(format!(
                "Script stack overflow: depth {} exceeds limit of {}",
                stats.stack_depth,
                self.limits.max_stack_depth
            ));
        }
        
        Ok(())
    }

    /// Check if API function is allowed
    pub fn is_api_allowed(&self, api_name: &str) -> bool {
        if self.blocked_apis.contains(api_name) {
            return false;
        }
        
        // Check if API is in allowed list
        for allowed in &self.limits.allowed_apis {
            if allowed.ends_with('*') {
                let prefix = &allowed[..allowed.len() - 1];
                if api_name.starts_with(prefix) {
                    return true;
                }
            } else if allowed == api_name {
                return true;
            }
        }
        
        false
    }

    /// Record function call (called by runtime)
    pub fn record_function_call(&self) -> Result<(), String> {
        let mut stats = self.execution_stats.lock().map_err(|e| e.to_string())?;
        stats.function_calls += 1;
        
        // Check limits immediately
        self.check_execution_limits()
    }

    /// Record loop iteration (called by runtime)
    pub fn record_loop_iteration(&self) -> Result<(), String> {
        let mut stats = self.execution_stats.lock().map_err(|e| e.to_string())?;
        stats.loop_iterations += 1;
        
        // Check limits every 1000 iterations to avoid overhead
        if stats.loop_iterations % 1000 == 0 {
            self.check_execution_limits()?;
        }
        
        Ok(())
    }

    /// Record stack depth change (called by runtime)
    pub fn record_stack_depth(&self, depth: usize) -> Result<(), String> {
        let mut stats = self.execution_stats.lock().map_err(|e| e.to_string())?;
        stats.stack_depth = depth;
        
        self.check_execution_limits()
    }

    /// Update memory usage (called by runtime)
    pub fn update_memory_usage(&self, bytes_used: usize) -> Result<(), String> {
        let mut stats = self.execution_stats.lock().map_err(|e| e.to_string())?;
        stats.memory_used = bytes_used;
        
        self.check_execution_limits()
    }

    /// Record API call (called by runtime)
    pub fn record_api_call(&self, api_name: &str) -> Result<(), String> {
        if !self.is_api_allowed(api_name) {
            return Err(format!("API function '{}' is not allowed", api_name));
        }
        
        let mut stats = self.execution_stats.lock().map_err(|e| e.to_string())?;
        stats.api_calls += 1;
        
        Ok(())
    }

    /// Get current memory usage
    pub fn get_memory_usage(&self) -> usize {
        self.execution_stats
            .lock()
            .map(|stats| stats.memory_used)
            .unwrap_or(0)
    }

    /// Get execution statistics
    pub fn get_execution_stats(&self) -> Result<ExecutionStatistics, String> {
        let stats = self.execution_stats.lock().map_err(|e| e.to_string())?;
        
        let execution_time_ms = stats.start_time
            .map(|start| start.elapsed().as_millis() as u64)
            .unwrap_or(0);
            
        Ok(ExecutionStatistics {
            execution_time_ms,
            memory_used: stats.memory_used,
            function_calls: stats.function_calls,
            loop_iterations: stats.loop_iterations,
            stack_depth: stats.stack_depth,
            api_calls: stats.api_calls,
        })
    }

    /// Validate script code for potential security issues
    pub fn validate_script_code(&self, code: &str) -> Result<(), String> {
        // Basic static analysis for dangerous patterns
        let dangerous_patterns = vec![
            "eval(",
            "Function(",
            "setTimeout(",
            "setInterval(",
            "__proto__",
            "constructor",
            "while(true)",
            "for(;;)",
        ];
        
        for pattern in dangerous_patterns {
            if code.contains(pattern) {
                return Err(format!(
                    "Script contains potentially dangerous pattern: '{}'",
                    pattern
                ));
            }
        }
        
        // Check for excessively long code (potential bomb)
        if code.len() > 1_000_000 {
            return Err("Script is too large (> 1MB)".to_string());
        }
        
        // Check for excessive nesting (potential stack overflow)
        let max_nesting = code.chars()
            .fold((0, 0), |(depth, max_depth), ch| {
                match ch {
                    '{' | '(' | '[' => (depth + 1, max_depth.max(depth + 1)),
                    '}' | ')' | ']' => (depth - 1, max_depth),
                    _ => (depth, max_depth),
                }
            }).1;
            
        if max_nesting > 100 {
            return Err(format!(
                "Script has excessive nesting ({}), potential stack overflow",
                max_nesting
            ));
        }
        
        Ok(())
    }

    /// Create a restricted sandbox for untrusted scripts
    pub fn create_restricted() -> Self {
        let limits = SandboxLimits {
            max_execution_time_ms: 5000,  // 5 seconds
            max_memory_bytes: 16 * 1024 * 1024, // 16 MB
            max_function_calls: 10000,
            max_loop_iterations: 100000,
            allow_network: false,
            allow_file_system: false,
            allowed_apis: vec![
                "getCellValue".to_string(),
                "getRange".to_string(),
                "log".to_string(),
                "Math.*".to_string(),
                "JSON.parse".to_string(),
                "JSON.stringify".to_string(),
            ],
            ..Default::default()
        };
        
        Self::new(limits)
    }
}

/// Execution statistics for monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionStatistics {
    pub execution_time_ms: u64,
    pub memory_used: usize,
    pub function_calls: usize,
    pub loop_iterations: usize,
    pub stack_depth: usize,
    pub api_calls: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_limits() {
        let sandbox = SecuritySandbox::new(SandboxLimits::default());
        
        assert!(sandbox.is_api_allowed("getCellValue"));
        assert!(sandbox.is_api_allowed("Math.floor"));
        assert!(!sandbox.is_api_allowed("eval"));
        assert!(!sandbox.is_api_allowed("XMLHttpRequest"));
    }

    #[test]
    fn test_code_validation() {
        let sandbox = SecuritySandbox::new(SandboxLimits::default());
        
        assert!(sandbox.validate_script_code("nexus.getCellValue('A', 1, 1)").is_ok());
        assert!(sandbox.validate_script_code("eval('malicious code')").is_err());
        assert!(sandbox.validate_script_code("while(true) {}").is_err());
    }

    #[test]
    fn test_restricted_sandbox() {
        let sandbox = SecuritySandbox::create_restricted();
        
        assert!(sandbox.is_api_allowed("getCellValue"));
        assert!(!sandbox.is_api_allowed("setCellValue"));
        assert!(!sandbox.is_api_allowed("createSheet"));
    }
}
