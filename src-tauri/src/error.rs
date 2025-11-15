use serde::{Deserialize, Serialize};
use std::fmt;

/// Comprehensive error system for Nexus Sheets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NexusError {
    // Data-related errors
    DataError(DataError),
    
    // Formula-related errors
    FormulaError(FormulaError),
    
    // I/O and file system errors
    IoError(IoError),
    
    // Validation errors
    ValidationError(ValidationError),
    
    // System and resource errors
    SystemError(SystemError),
    
    // Network and external service errors
    NetworkError(NetworkError),
    
    // User interface errors
    UiError(UiError),
    
    // Security-related errors
    SecurityError(SecurityError),
    
    // Performance and resource errors
    PerformanceError(PerformanceError),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DataError {
    CellNotFound { row: usize, col: usize },
    SheetNotFound { sheet_id: String },
    WorkbookNotFound { workbook_id: String },
    InvalidCellReference { reference: String },
    InvalidRange { range: String },
    DataCorruption { details: String },
    ConcurrencyConflict { resource: String },
    StorageQuotaExceeded { current: usize, limit: usize },
    InvalidDataType { expected: String, actual: String },
    DuplicateKey { key: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FormulaError {
    SyntaxError { position: usize, message: String },
    UnknownFunction { function_name: String },
    InvalidArguments { function_name: String, expected: usize, actual: usize },
    CircularReference { cell_chain: Vec<String> },
    DivisionByZero { cell: String },
    NumericOverflow { operation: String },
    TypeMismatch { expected: String, actual: String },
    ReferenceError { reference: String },
    NameError { name: String },
    ValueOutOfRange { value: String, min: Option<f64>, max: Option<f64> },
    RecursionLimitExceeded { depth: usize, limit: usize },
    EvaluationTimeout { timeout_ms: u64 },
    MemoryLimitExceeded { used: usize, limit: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IoError {
    FileNotFound { path: String },
    PermissionDenied { path: String, operation: String },
    DiskSpaceExhausted { required: u64, available: u64 },
    FileCorrupted { path: String, details: String },
    UnsupportedFormat { format: String, supported: Vec<String> },
    ImportError { source: String, line: Option<usize>, details: String },
    ExportError { destination: String, details: String },
    NetworkTimeout { url: String, timeout_ms: u64 },
    InvalidPath { path: String },
    ReadOnlyFile { path: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationError {
    RequiredFieldMissing { field: String },
    InvalidFormat { field: String, expected_format: String },
    ValueTooLarge { field: String, value: String, max: String },
    ValueTooSmall { field: String, value: String, min: String },
    InvalidCharacters { field: String, invalid_chars: String },
    DuplicateValue { field: String, value: String },
    CrossFieldValidation { message: String, fields: Vec<String> },
    BusinessRuleViolation { rule: String, details: String },
    DataIntegrityError { table: String, constraint: String },
    SchemaValidationError { schema: String, errors: Vec<String> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SystemError {
    OutOfMemory { requested: usize, available: usize },
    ThreadPoolExhausted { active: usize, max: usize },
    ResourceLimitExceeded { resource: String, limit: usize },
    ServiceUnavailable { service: String, reason: String },
    ConfigurationError { parameter: String, issue: String },
    DatabaseConnectionFailed { details: String },
    CacheError { operation: String, details: String },
    LockTimeout { resource: String, timeout_ms: u64 },
    InternalError { component: String, details: String },
    VersionMismatch { expected: String, actual: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NetworkError {
    ConnectionFailed { host: String, port: u16 },
    Timeout { operation: String, timeout_ms: u64 },
    DnsResolutionFailed { hostname: String },
    SslError { details: String },
    HttpError { status_code: u16, message: String },
    ApiError { endpoint: String, error_code: String, message: String },
    RateLimitExceeded { limit: u32, reset_time: u64 },
    AuthenticationFailed { service: String },
    AuthorizationFailed { resource: String, required_permission: String },
    ServiceDown { service: String, estimated_recovery: Option<u64> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UiError {
    ComponentNotFound { component_id: String },
    InvalidUserInput { field: String, value: String, reason: String },
    NavigationError { from: String, to: String, reason: String },
    RenderError { component: String, details: String },
    EventHandlingError { event: String, handler: String, details: String },
    StateInconsistency { component: String, expected: String, actual: String },
    AccessibilityError { element: String, issue: String },
    ResponsiveLayoutError { breakpoint: String, issue: String },
    ThemeError { theme: String, property: String, issue: String },
    LocalizationError { locale: String, key: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SecurityError {
    Unauthorized { operation: String, required_role: String },
    Forbidden { resource: String, reason: String },
    InvalidToken { token_type: String },
    TokenExpired { token_type: String, expired_at: u64 },
    CryptographicError { operation: String, details: String },
    InputSanitizationFailed { input: String, threat_type: String },
    SqlInjectionAttempt { query: String, suspicious_pattern: String },
    XssAttempt { input: String, detected_payload: String },
    CsrfTokenMismatch { expected: String, received: String },
    RateLimitViolation { identifier: String, limit: u32, window_seconds: u32 },
    SuspiciousActivity { activity: String, risk_score: f64 },
    DataLeakPrevention { data_type: String, destination: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PerformanceError {
    OperationTimeout { operation: String, timeout_ms: u64, actual_ms: u64 },
    MemoryPressure { used_mb: usize, limit_mb: usize, component: String },
    CpuThrottling { cpu_usage: f64, threshold: f64, duration_ms: u64 },
    DiskIoBottleneck { operation: String, latency_ms: u64, threshold_ms: u64 },
    NetworkLatency { endpoint: String, latency_ms: u64, threshold_ms: u64 },
    CacheOverflow { cache_name: String, size: usize, limit: usize },
    QueueBacklog { queue_name: String, size: usize, capacity: usize },
    ResourceContention { resource: String, wait_time_ms: u64 },
    GarbageCollectionPressure { gc_time_ms: u64, threshold_ms: u64 },
    ThreadStarvation { pool_name: String, active: usize, queued: usize },
}

/// Error context for better debugging and user experience
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorContext {
    pub error_id: String,
    pub timestamp: u64,
    pub user_id: Option<String>,
    pub session_id: Option<String>,
    pub request_id: Option<String>,
    pub component: String,
    pub operation: String,
    pub stack_trace: Option<Vec<String>>,
    pub user_agent: Option<String>,
    pub additional_data: std::collections::HashMap<String, String>,
}

/// Recovery suggestions for different error types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoverySuggestion {
    pub suggestion_type: RecoveryType,
    pub message: String,
    pub action_label: Option<String>,
    pub action_data: Option<std::collections::HashMap<String, String>>,
    pub priority: RecoveryPriority,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecoveryType {
    Retry,
    Reload,
    Navigate,
    Contact,
    Ignore,
    Manual,
    Automatic,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecoveryPriority {
    Low,
    Medium,
    High,
    Critical,
}

/// Comprehensive error result with context and recovery options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NexusErrorResult {
    pub error: NexusError,
    pub context: ErrorContext,
    pub user_message: String,
    pub technical_message: String,
    pub recovery_suggestions: Vec<RecoverySuggestion>,
    pub should_report: bool,
    pub severity: ErrorSeverity,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ErrorSeverity {
    Info,
    Warning,
    Error,
    Critical,
    Fatal,
}

impl fmt::Display for NexusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NexusError::DataError(e) => write!(f, "Data Error: {}", e),
            NexusError::FormulaError(e) => write!(f, "Formula Error: {}", e),
            NexusError::IoError(e) => write!(f, "I/O Error: {}", e),
            NexusError::ValidationError(e) => write!(f, "Validation Error: {}", e),
            NexusError::SystemError(e) => write!(f, "System Error: {}", e),
            NexusError::NetworkError(e) => write!(f, "Network Error: {}", e),
            NexusError::UiError(e) => write!(f, "UI Error: {}", e),
            NexusError::SecurityError(e) => write!(f, "Security Error: {}", e),
            NexusError::PerformanceError(e) => write!(f, "Performance Error: {}", e),
        }
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DataError::CellNotFound { row, col } => write!(f, "Cell not found at row {}, column {}", row, col),
            DataError::SheetNotFound { sheet_id } => write!(f, "Sheet '{}' not found", sheet_id),
            DataError::WorkbookNotFound { workbook_id } => write!(f, "Workbook '{}' not found", workbook_id),
            DataError::InvalidCellReference { reference } => write!(f, "Invalid cell reference: {}", reference),
            DataError::InvalidRange { range } => write!(f, "Invalid range: {}", range),
            DataError::DataCorruption { details } => write!(f, "Data corruption detected: {}", details),
            DataError::ConcurrencyConflict { resource } => write!(f, "Concurrency conflict on resource: {}", resource),
            DataError::StorageQuotaExceeded { current, limit } => write!(f, "Storage quota exceeded: {} / {} bytes", current, limit),
            DataError::InvalidDataType { expected, actual } => write!(f, "Invalid data type: expected {}, got {}", expected, actual),
            DataError::DuplicateKey { key } => write!(f, "Duplicate key: {}", key),
        }
    }
}

impl fmt::Display for FormulaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormulaError::SyntaxError { position, message } => write!(f, "Syntax error at position {}: {}", position, message),
            FormulaError::UnknownFunction { function_name } => write!(f, "Unknown function: {}", function_name),
            FormulaError::InvalidArguments { function_name, expected, actual } => {
                write!(f, "Invalid arguments for {}: expected {}, got {}", function_name, expected, actual)
            }
            FormulaError::CircularReference { cell_chain } => write!(f, "Circular reference: {}", cell_chain.join(" -> ")),
            FormulaError::DivisionByZero { cell } => write!(f, "Division by zero in cell {}", cell),
            FormulaError::NumericOverflow { operation } => write!(f, "Numeric overflow in operation: {}", operation),
            FormulaError::TypeMismatch { expected, actual } => write!(f, "Type mismatch: expected {}, got {}", expected, actual),
            FormulaError::ReferenceError { reference } => write!(f, "Reference error: {}", reference),
            FormulaError::NameError { name } => write!(f, "Name error: {}", name),
            FormulaError::ValueOutOfRange { value, min, max } => {
                write!(f, "Value {} out of range", value)?;
                if let Some(min_val) = min {
                    write!(f, " (min: {})", min_val)?;
                }
                if let Some(max_val) = max {
                    write!(f, " (max: {})", max_val)?;
                }
                Ok(())
            }
            FormulaError::RecursionLimitExceeded { depth, limit } => {
                write!(f, "Recursion limit exceeded: depth {} > limit {}", depth, limit)
            }
            FormulaError::EvaluationTimeout { timeout_ms } => write!(f, "Formula evaluation timeout: {}ms", timeout_ms),
            FormulaError::MemoryLimitExceeded { used, limit } => {
                write!(f, "Memory limit exceeded during formula evaluation: {} > {}", used, limit)
            }
        }
    }
}

// Implement Display for other error types...
impl fmt::Display for IoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IoError::FileNotFound { path } => write!(f, "File not found: {}", path),
            IoError::PermissionDenied { path, operation } => write!(f, "Permission denied for {} on {}", operation, path),
            IoError::DiskSpaceExhausted { required, available } => {
                write!(f, "Disk space exhausted: required {} bytes, available {} bytes", required, available)
            }
            IoError::FileCorrupted { path, details } => write!(f, "File corrupted: {} ({})", path, details),
            IoError::UnsupportedFormat { format, supported } => {
                write!(f, "Unsupported format: {} (supported: {})", format, supported.join(", "))
            }
            IoError::ImportError { source, line, details } => {
                if let Some(line_num) = line {
                    write!(f, "Import error in {} at line {}: {}", source, line_num, details)
                } else {
                    write!(f, "Import error in {}: {}", source, details)
                }
            }
            IoError::ExportError { destination, details } => write!(f, "Export error to {}: {}", destination, details),
            IoError::NetworkTimeout { url, timeout_ms } => write!(f, "Network timeout for {} after {}ms", url, timeout_ms),
            IoError::InvalidPath { path } => write!(f, "Invalid path: {}", path),
            IoError::ReadOnlyFile { path } => write!(f, "File is read-only: {}", path),
        }
    }
}

impl std::error::Error for NexusError {}

/// Error handler trait for different components
pub trait ErrorHandler {
    fn handle_error(&self, error: NexusError) -> NexusErrorResult;
    fn can_recover(&self, error: &NexusError) -> bool;
    fn attempt_recovery(&self, error: &NexusError) -> Result<(), NexusError>;
}

/// Default error handler implementation
pub struct DefaultErrorHandler {
    pub component_name: String,
    pub enable_auto_recovery: bool,
    pub max_retry_attempts: u32,
}

impl DefaultErrorHandler {
    pub fn new(component_name: String) -> Self {
        Self {
            component_name,
            enable_auto_recovery: true,
            max_retry_attempts: 3,
        }
    }

    fn generate_error_id() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        format!("ERR_{}", timestamp)
    }

    fn determine_severity(error: &NexusError) -> ErrorSeverity {
        match error {
            NexusError::SystemError(SystemError::OutOfMemory { .. }) => ErrorSeverity::Fatal,
            NexusError::SecurityError(_) => ErrorSeverity::Critical,
            NexusError::DataError(DataError::DataCorruption { .. }) => ErrorSeverity::Critical,
            NexusError::FormulaError(FormulaError::CircularReference { .. }) => ErrorSeverity::Error,
            NexusError::ValidationError(_) => ErrorSeverity::Warning,
            NexusError::UiError(_) => ErrorSeverity::Warning,
            NexusError::PerformanceError(_) => ErrorSeverity::Warning,
            _ => ErrorSeverity::Error,
        }
    }

    fn generate_recovery_suggestions(error: &NexusError) -> Vec<RecoverySuggestion> {
        match error {
            NexusError::NetworkError(_) => vec![
                RecoverySuggestion {
                    suggestion_type: RecoveryType::Retry,
                    message: "Check your internet connection and try again".to_string(),
                    action_label: Some("Retry".to_string()),
                    action_data: None,
                    priority: RecoveryPriority::High,
                },
            ],
            NexusError::DataError(DataError::CellNotFound { .. }) => vec![
                RecoverySuggestion {
                    suggestion_type: RecoveryType::Reload,
                    message: "Reload the sheet to refresh data".to_string(),
                    action_label: Some("Reload Sheet".to_string()),
                    action_data: None,
                    priority: RecoveryPriority::Medium,
                },
            ],
            NexusError::FormulaError(_) => vec![
                RecoverySuggestion {
                    suggestion_type: RecoveryType::Manual,
                    message: "Check your formula syntax and cell references".to_string(),
                    action_label: Some("Edit Formula".to_string()),
                    action_data: None,
                    priority: RecoveryPriority::High,
                },
            ],
            _ => vec![
                RecoverySuggestion {
                    suggestion_type: RecoveryType::Contact,
                    message: "If this problem persists, please contact support".to_string(),
                    action_label: Some("Contact Support".to_string()),
                    action_data: None,
                    priority: RecoveryPriority::Low,
                },
            ],
        }
    }

    fn create_user_message(error: &NexusError) -> String {
        match error {
            NexusError::DataError(DataError::CellNotFound { row, col }) => {
                format!("The cell at row {}, column {} could not be found.", row + 1, col + 1)
            }
            NexusError::FormulaError(FormulaError::SyntaxError { message, .. }) => {
                format!("There's a syntax error in your formula: {}", message)
            }
            NexusError::NetworkError(_) => {
                "Unable to connect to the server. Please check your internet connection.".to_string()
            }
            NexusError::ValidationError(ValidationError::RequiredFieldMissing { field }) => {
                format!("The field '{}' is required.", field)
            }
            _ => "An unexpected error occurred. Please try again.".to_string(),
        }
    }
}

impl ErrorHandler for DefaultErrorHandler {
    fn handle_error(&self, error: NexusError) -> NexusErrorResult {
        let context = ErrorContext {
            error_id: Self::generate_error_id(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            user_id: None,
            session_id: None,
            request_id: None,
            component: self.component_name.clone(),
            operation: "unknown".to_string(),
            stack_trace: None,
            user_agent: None,
            additional_data: std::collections::HashMap::new(),
        };

        let severity = Self::determine_severity(&error);
        let user_message = Self::create_user_message(&error);
        let technical_message = error.to_string();
        let recovery_suggestions = Self::generate_recovery_suggestions(&error);
        let should_report = matches!(severity, ErrorSeverity::Error | ErrorSeverity::Critical | ErrorSeverity::Fatal);

        NexusErrorResult {
            error,
            context,
            user_message,
            technical_message,
            recovery_suggestions,
            should_report,
            severity,
        }
    }

    fn can_recover(&self, error: &NexusError) -> bool {
        match error {
            NexusError::NetworkError(_) => true,
            NexusError::DataError(DataError::CellNotFound { .. }) => true,
            NexusError::ValidationError(_) => true,
            NexusError::SystemError(SystemError::OutOfMemory { .. }) => false,
            NexusError::SecurityError(_) => false,
            _ => false,
        }
    }

    fn attempt_recovery(&self, _error: &NexusError) -> Result<(), NexusError> {
        // Implementation would depend on the specific error type
        // This is a placeholder for the recovery logic
        Err(NexusError::SystemError(SystemError::InternalError {
            component: "ErrorHandler".to_string(),
            details: "Recovery not implemented".to_string(),
        }))
    }
}

/// Convenience macros for error creation
#[macro_export]
macro_rules! data_error {
    ($variant:ident { $($field:ident: $value:expr),* }) => {
        NexusError::DataError(DataError::$variant { $($field: $value),* })
    };
}

#[macro_export]
macro_rules! formula_error {
    ($variant:ident { $($field:ident: $value:expr),* }) => {
        NexusError::FormulaError(FormulaError::$variant { $($field: $value),* })
    };
}

#[macro_export]
macro_rules! io_error {
    ($variant:ident { $($field:ident: $value:expr),* }) => {
        NexusError::IoError(IoError::$variant { $($field: $value),* })
    };
}

/// Result type alias for convenience
pub type NexusResult<T> = Result<T, NexusError>;
