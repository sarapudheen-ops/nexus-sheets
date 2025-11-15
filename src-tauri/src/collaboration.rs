use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast;

/// Collaboration operation types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CollaborationOperation {
    CellEdit {
        sheet_id: String,
        row: usize,
        col: usize,
        old_value: String,
        new_value: String,
        formula: Option<String>,
    },
    RangeEdit {
        sheet_id: String,
        start_row: usize,
        start_col: usize,
        end_row: usize,
        end_col: usize,
        operations: Vec<CellOperation>,
    },
    SheetCreate {
        sheet_id: String,
        sheet_name: String,
    },
    SheetDelete {
        sheet_id: String,
    },
    SheetRename {
        sheet_id: String,
        old_name: String,
        new_name: String,
    },
    FormatChange {
        sheet_id: String,
        row: usize,
        col: usize,
        format_type: String,
        format_value: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellOperation {
    pub row: usize,
    pub col: usize,
    pub old_value: String,
    pub new_value: String,
}

/// Collaboration event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationEvent {
    pub id: String,
    pub user_id: String,
    pub user_name: String,
    pub operation: CollaborationOperation,
    pub timestamp: u64,
    pub session_id: String,
}

/// User presence information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPresence {
    pub user_id: String,
    pub user_name: String,
    pub user_color: String,
    pub current_sheet: Option<String>,
    pub current_cell: Option<(usize, usize)>,
    pub selection_range: Option<SelectionRange>,
    pub last_seen: u64,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectionRange {
    pub start_row: usize,
    pub start_col: usize,
    pub end_row: usize,
    pub end_col: usize,
}

/// Collaboration session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationSession {
    pub session_id: String,
    pub workbook_id: String,
    pub created_at: u64,
    pub users: HashMap<String, UserPresence>,
    pub is_active: bool,
}

/// Conflict resolution strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictResolution {
    LastWriteWins,
    FirstWriteWins,
    UserPriority(String), // User ID with priority
    Manual, // Require manual resolution
}

/// Collaboration conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationConflict {
    pub id: String,
    pub sheet_id: String,
    pub row: usize,
    pub col: usize,
    pub conflicting_operations: Vec<CollaborationEvent>,
    pub resolution_strategy: ConflictResolution,
    pub resolved: bool,
    pub resolved_by: Option<String>,
    pub resolved_at: Option<u64>,
}

/// Collaboration manager
pub struct CollaborationManager {
    sessions: Arc<Mutex<HashMap<String, CollaborationSession>>>,
    events: Arc<Mutex<Vec<CollaborationEvent>>>,
    conflicts: Arc<Mutex<HashMap<String, CollaborationConflict>>>,
    event_sender: broadcast::Sender<CollaborationEvent>,
    presence_sender: broadcast::Sender<UserPresence>,
}

impl CollaborationManager {
    pub fn new() -> Self {
        let (event_sender, _) = broadcast::channel(1000);
        let (presence_sender, _) = broadcast::channel(1000);
        
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            events: Arc::new(Mutex::new(Vec::new())),
            conflicts: Arc::new(Mutex::new(HashMap::new())),
            event_sender,
            presence_sender,
        }
    }
    
    /// Create a new collaboration session
    pub fn create_session(&self, workbook_id: String) -> Result<String, String> {
        let session_id = format!("session_{}", self.generate_id());
        let session = CollaborationSession {
            session_id: session_id.clone(),
            workbook_id,
            created_at: self.current_timestamp(),
            users: HashMap::new(),
            is_active: true,
        };
        
        let mut sessions = self.sessions.lock().map_err(|e| format!("Lock error: {}", e))?;
        sessions.insert(session_id.clone(), session);
        
        Ok(session_id)
    }
    
    /// Join a collaboration session
    pub fn join_session(
        &self,
        session_id: &str,
        user_id: String,
        user_name: String,
    ) -> Result<UserPresence, String> {
        let mut sessions = self.sessions.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        let session = sessions.get_mut(session_id)
            .ok_or("Session not found")?;
        
        let user_color = self.generate_user_color(&user_id);
        let user_presence = UserPresence {
            user_id: user_id.clone(),
            user_name,
            user_color,
            current_sheet: None,
            current_cell: None,
            selection_range: None,
            last_seen: self.current_timestamp(),
            is_active: true,
        };
        
        session.users.insert(user_id, user_presence.clone());
        
        // Broadcast presence update
        let _ = self.presence_sender.send(user_presence.clone());
        
        Ok(user_presence)
    }
    
    /// Leave a collaboration session
    pub fn leave_session(&self, session_id: &str, user_id: &str) -> Result<(), String> {
        let mut sessions = self.sessions.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            if let Some(mut user_presence) = session.users.remove(user_id) {
                user_presence.is_active = false;
                let _ = self.presence_sender.send(user_presence);
            }
        }
        
        Ok(())
    }
    
    /// Update user presence
    pub fn update_presence(
        &self,
        session_id: &str,
        user_id: &str,
        current_sheet: Option<String>,
        current_cell: Option<(usize, usize)>,
        selection_range: Option<SelectionRange>,
    ) -> Result<(), String> {
        let mut sessions = self.sessions.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        if let Some(session) = sessions.get_mut(session_id) {
            if let Some(user_presence) = session.users.get_mut(user_id) {
                user_presence.current_sheet = current_sheet;
                user_presence.current_cell = current_cell;
                user_presence.selection_range = selection_range;
                user_presence.last_seen = self.current_timestamp();
                
                // Broadcast presence update
                let _ = self.presence_sender.send(user_presence.clone());
            }
        }
        
        Ok(())
    }
    
    /// Apply a collaboration operation
    pub fn apply_operation(
        &self,
        session_id: &str,
        user_id: &str,
        user_name: &str,
        operation: CollaborationOperation,
    ) -> Result<CollaborationEvent, String> {
        // Check for conflicts
        if let Some(conflict) = self.detect_conflict(&operation)? {
            self.handle_conflict(conflict)?;
        }
        
        let event = CollaborationEvent {
            id: self.generate_id(),
            user_id: user_id.to_string(),
            user_name: user_name.to_string(),
            operation,
            timestamp: self.current_timestamp(),
            session_id: session_id.to_string(),
        };
        
        // Store event
        let mut events = self.events.lock().map_err(|e| format!("Lock error: {}", e))?;
        events.push(event.clone());
        
        // Broadcast event
        let _ = self.event_sender.send(event.clone());
        
        Ok(event)
    }
    
    /// Get collaboration events for a session
    pub fn get_events(&self, session_id: &str, since: Option<u64>) -> Result<Vec<CollaborationEvent>, String> {
        let events = self.events.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        let filtered_events: Vec<CollaborationEvent> = events
            .iter()
            .filter(|event| {
                event.session_id == session_id &&
                since.map_or(true, |timestamp| event.timestamp > timestamp)
            })
            .cloned()
            .collect();
        
        Ok(filtered_events)
    }
    
    /// Get active users in a session
    pub fn get_active_users(&self, session_id: &str) -> Result<Vec<UserPresence>, String> {
        let sessions = self.sessions.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        if let Some(session) = sessions.get(session_id) {
            let active_users: Vec<UserPresence> = session.users
                .values()
                .filter(|user| user.is_active)
                .cloned()
                .collect();
            Ok(active_users)
        } else {
            Err("Session not found".to_string())
        }
    }
    
    /// Subscribe to collaboration events
    pub fn subscribe_to_events(&self) -> broadcast::Receiver<CollaborationEvent> {
        self.event_sender.subscribe()
    }
    
    /// Subscribe to presence updates
    pub fn subscribe_to_presence(&self) -> broadcast::Receiver<UserPresence> {
        self.presence_sender.subscribe()
    }
    
    /// Detect conflicts between operations
    fn detect_conflict(&self, operation: &CollaborationOperation) -> Result<Option<CollaborationConflict>, String> {
        let events = self.events.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        // Look for recent conflicting operations (within last 5 seconds)
        let current_time = self.current_timestamp();
        let conflict_window = 5000; // 5 seconds in milliseconds
        
        let conflicting_events: Vec<CollaborationEvent> = events
            .iter()
            .filter(|event| {
                current_time - event.timestamp < conflict_window &&
                self.operations_conflict(operation, &event.operation)
            })
            .cloned()
            .collect();
        
        if conflicting_events.is_empty() {
            Ok(None)
        } else {
            let conflict_id = self.generate_id();
            let (sheet_id, row, col) = self.extract_cell_coordinates(operation)?;
            
            let conflict = CollaborationConflict {
                id: conflict_id,
                sheet_id,
                row,
                col,
                conflicting_operations: conflicting_events,
                resolution_strategy: ConflictResolution::LastWriteWins, // Default strategy
                resolved: false,
                resolved_by: None,
                resolved_at: None,
            };
            
            Ok(Some(conflict))
        }
    }
    
    /// Check if two operations conflict
    fn operations_conflict(&self, op1: &CollaborationOperation, op2: &CollaborationOperation) -> bool {
        match (op1, op2) {
            (
                CollaborationOperation::CellEdit { sheet_id: s1, row: r1, col: c1, .. },
                CollaborationOperation::CellEdit { sheet_id: s2, row: r2, col: c2, .. }
            ) => s1 == s2 && r1 == r2 && c1 == c2,
            
            (
                CollaborationOperation::RangeEdit { sheet_id: s1, start_row: sr1, start_col: sc1, end_row: er1, end_col: ec1, .. },
                CollaborationOperation::CellEdit { sheet_id: s2, row: r2, col: c2, .. }
            ) => s1 == s2 && r2 >= sr1 && r2 <= er1 && c2 >= sc1 && c2 <= ec1,
            
            _ => false,
        }
    }
    
    /// Extract cell coordinates from operation
    fn extract_cell_coordinates(&self, operation: &CollaborationOperation) -> Result<(String, usize, usize), String> {
        match operation {
            CollaborationOperation::CellEdit { sheet_id, row, col, .. } => {
                Ok((sheet_id.clone(), *row, *col))
            }
            CollaborationOperation::RangeEdit { sheet_id, start_row, start_col, .. } => {
                Ok((sheet_id.clone(), *start_row, *start_col))
            }
            _ => Err("Operation does not have cell coordinates".to_string()),
        }
    }
    
    /// Handle collaboration conflict
    fn handle_conflict(&self, mut conflict: CollaborationConflict) -> Result<(), String> {
        match conflict.resolution_strategy {
            ConflictResolution::LastWriteWins => {
                // Automatically resolve - last write wins
                conflict.resolved = true;
                conflict.resolved_at = Some(self.current_timestamp());
            }
            ConflictResolution::FirstWriteWins => {
                // Reject the current operation
                return Err("Operation conflicts with earlier operation".to_string());
            }
            _ => {
                // Store conflict for manual resolution
                let mut conflicts = self.conflicts.lock().map_err(|e| format!("Lock error: {}", e))?;
                conflicts.insert(conflict.id.clone(), conflict);
            }
        }
        
        Ok(())
    }
    
    /// Generate unique ID
    fn generate_id(&self) -> String {
        format!("{}", self.current_timestamp())
    }
    
    /// Get current timestamp in milliseconds
    fn current_timestamp(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }
    
    /// Generate user color based on user ID
    fn generate_user_color(&self, user_id: &str) -> String {
        let colors = [
            "#FF6B6B", "#4ECDC4", "#45B7D1", "#96CEB4", "#FFEAA7",
            "#DDA0DD", "#98D8C8", "#F7DC6F", "#BB8FCE", "#85C1E9",
        ];
        
        let hash = user_id.chars().fold(0u32, |acc, c| acc.wrapping_add(c as u32));
        let index = (hash as usize) % colors.len();
        colors[index].to_string()
    }
    
    /// Clean up inactive sessions
    pub fn cleanup_inactive_sessions(&self) -> Result<(), String> {
        let mut sessions = self.sessions.lock().map_err(|e| format!("Lock error: {}", e))?;
        let current_time = self.current_timestamp();
        let inactive_threshold = 30 * 60 * 1000; // 30 minutes
        
        sessions.retain(|_, session| {
            let has_active_users = session.users.values()
                .any(|user| user.is_active && (current_time - user.last_seen) < inactive_threshold);
            
            if !has_active_users {
                session.is_active = false;
            }
            
            has_active_users
        });
        
        Ok(())
    }
}

impl Default for CollaborationManager {
    fn default() -> Self {
        Self::new()
    }
}
