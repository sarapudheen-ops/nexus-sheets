use super::{APIModule, APIError, NativeFunction, native_fn};
use crate::scripting::ScriptEvent;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// API for event handling and script triggers
pub struct EventsAPI {
    event_handlers: Arc<Mutex<HashMap<String, Vec<String>>>>, // event_type -> handler_codes
}

impl EventsAPI {
    pub fn new() -> Self {
        EventsAPI {
            event_handlers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Register an event handler for a specific event type
    pub fn register_event_handler(&self, event_type: &str, handler_code: &str) -> Result<(), APIError> {
        if event_type.is_empty() {
            return Err(APIError::InvalidArguments("Event type cannot be empty".to_string()));
        }

        if handler_code.is_empty() {
            return Err(APIError::InvalidArguments("Handler code cannot be empty".to_string()));
        }

        let mut handlers = self.event_handlers.lock().map_err(|e| APIError::InternalError(e.to_string()))?;
        
        let event_handlers = handlers.entry(event_type.to_string()).or_insert_with(Vec::new);
        event_handlers.push(handler_code.to_string());

        Ok(())
    }

    /// Remove event handler
    pub fn remove_event_handler(&self, event_type: &str, handler_code: &str) -> Result<(), APIError> {
        let mut handlers = self.event_handlers.lock().map_err(|e| APIError::InternalError(e.to_string()))?;
        
        if let Some(event_handlers) = handlers.get_mut(event_type) {
            event_handlers.retain(|h| h != handler_code);
            if event_handlers.is_empty() {
                handlers.remove(event_type);
            }
        }

        Ok(())
    }

    /// Get all handlers for an event type
    pub fn get_event_handlers(&self, event_type: &str) -> Result<Vec<String>, APIError> {
        let handlers = self.event_handlers.lock().map_err(|e| APIError::InternalError(e.to_string()))?;
        
        Ok(handlers.get(event_type).cloned().unwrap_or_default())
    }

    /// Trigger an event (called by the system)
    pub fn trigger_event(&self, event: &ScriptEvent) -> Result<Vec<String>, APIError> {
        let handlers = self.get_event_handlers(&event.event_type)?;
        
        // TODO: Execute handlers with the event data
        // For now, just return the handler codes
        Ok(handlers)
    }

    /// Check if an event type has handlers
    pub fn has_handlers(&self, event_type: &str) -> bool {
        self.event_handlers
            .lock()
            .map(|handlers| handlers.contains_key(event_type))
            .unwrap_or(false)
    }

    /// Get all registered event types
    pub fn get_registered_events(&self) -> Result<Vec<String>, APIError> {
        let handlers = self.event_handlers.lock().map_err(|e| APIError::InternalError(e.to_string()))?;
        
        Ok(handlers.keys().cloned().collect())
    }

    /// Clear all event handlers
    pub fn clear_all_handlers(&self) -> Result<(), APIError> {
        let mut handlers = self.event_handlers.lock().map_err(|e| APIError::InternalError(e.to_string()))?;
        handlers.clear();
        Ok(())
    }

    /// Clear handlers for a specific event type
    pub fn clear_event_handlers(&self, event_type: &str) -> Result<(), APIError> {
        let mut handlers = self.event_handlers.lock().map_err(|e| APIError::InternalError(e.to_string()))?;
        handlers.remove(event_type);
        Ok(())
    }
}

impl Default for EventsAPI {
    fn default() -> Self {
        Self::new()
    }
}

impl APIModule for EventsAPI {
    fn get_native_functions(&self) -> HashMap<String, NativeFunction> {
        let mut functions = HashMap::new();

        // registerEventHandler(eventType, handlerCode)
        functions.insert(
            "__nexus_native_register_event_handler".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 2 {
                    return Err("registerEventHandler requires 2 arguments: eventType, handlerCode".to_string());
                }
                
                let event_type = &args[0];
                let handler_code = &args[1];
                
                let api = EventsAPI::new();
                match api.register_event_handler(event_type, handler_code) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // removeEventHandler(eventType, handlerCode)
        functions.insert(
            "__nexus_native_remove_event_handler".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 2 {
                    return Err("removeEventHandler requires 2 arguments: eventType, handlerCode".to_string());
                }
                
                let event_type = &args[0];
                let handler_code = &args[1];
                
                let api = EventsAPI::new();
                match api.remove_event_handler(event_type, handler_code) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // getEventHandlers(eventType)
        functions.insert(
            "__nexus_native_get_event_handlers".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 1 {
                    return Err("getEventHandlers requires 1 argument: eventType".to_string());
                }
                
                let event_type = &args[0];
                let api = EventsAPI::new();
                match api.get_event_handlers(event_type) {
                    Ok(handlers) => serde_json::to_string(&handlers).map_err(|e| e.to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // hasHandlers(eventType)
        functions.insert(
            "__nexus_native_has_handlers".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 1 {
                    return Err("hasHandlers requires 1 argument: eventType".to_string());
                }
                
                let event_type = &args[0];
                let api = EventsAPI::new();
                Ok(api.has_handlers(event_type).to_string())
            })
        );

        // getRegisteredEvents()
        functions.insert(
            "__nexus_native_get_registered_events".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if !args.is_empty() {
                    return Err("getRegisteredEvents takes no arguments".to_string());
                }
                
                let api = EventsAPI::new();
                match api.get_registered_events() {
                    Ok(events) => serde_json::to_string(&events).map_err(|e| e.to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // clearAllHandlers()
        functions.insert(
            "__nexus_native_clear_all_handlers".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if !args.is_empty() {
                    return Err("clearAllHandlers takes no arguments".to_string());
                }
                
                let api = EventsAPI::new();
                match api.clear_all_handlers() {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        functions
    }
}

/// Event listener configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventListener {
    pub id: String,
    pub event_type: String,
    pub handler_code: String,
    pub enabled: bool,
    pub once: bool, // Execute only once
}

/// Supported event types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SupportedEventType {
    // Workbook events
    WorkbookOpen,
    WorkbookClose,
    BeforeSave,
    AfterSave,
    
    // Sheet events
    SheetActivate,
    SheetAdd,
    SheetDelete,
    SheetRename,
    
    // Cell events
    CellChange,
    CellSelect,
    CellEdit,
    
    // Formula events
    FormulaError,
    CalculationStart,
    CalculationComplete,
    
    // UI events
    MenuClick,
    ButtonClick,
    KeyPress,
    
    // Custom events
    Custom(String),
}

impl SupportedEventType {
    pub fn as_str(&self) -> &str {
        match self {
            SupportedEventType::WorkbookOpen => "workbook_open",
            SupportedEventType::WorkbookClose => "workbook_close",
            SupportedEventType::BeforeSave => "before_save",
            SupportedEventType::AfterSave => "after_save",
            SupportedEventType::SheetActivate => "sheet_activate",
            SupportedEventType::SheetAdd => "sheet_add",
            SupportedEventType::SheetDelete => "sheet_delete",
            SupportedEventType::SheetRename => "sheet_rename",
            SupportedEventType::CellChange => "cell_change",
            SupportedEventType::CellSelect => "cell_select",
            SupportedEventType::CellEdit => "cell_edit",
            SupportedEventType::FormulaError => "formula_error",
            SupportedEventType::CalculationStart => "calculation_start",
            SupportedEventType::CalculationComplete => "calculation_complete",
            SupportedEventType::MenuClick => "menu_click",
            SupportedEventType::ButtonClick => "button_click",
            SupportedEventType::KeyPress => "key_press",
            SupportedEventType::Custom(name) => name,
        }
    }
    
    pub fn all_supported() -> Vec<&'static str> {
        vec![
            "workbook_open", "workbook_close", "before_save", "after_save",
            "sheet_activate", "sheet_add", "sheet_delete", "sheet_rename",
            "cell_change", "cell_select", "cell_edit",
            "formula_error", "calculation_start", "calculation_complete",
            "menu_click", "button_click", "key_press"
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_event_handler_registration() {
        let api = EventsAPI::new();
        
        let result = api.register_event_handler("cell_change", "console.log('cell changed')");
        assert!(result.is_ok());
        
        let handlers = api.get_event_handlers("cell_change").unwrap();
        assert_eq!(handlers.len(), 1);
        
        assert!(api.has_handlers("cell_change"));
        assert!(!api.has_handlers("nonexistent_event"));
    }

    #[test]
    fn test_event_handler_removal() {
        let api = EventsAPI::new();
        
        api.register_event_handler("test_event", "handler1").unwrap();
        api.register_event_handler("test_event", "handler2").unwrap();
        
        let handlers = api.get_event_handlers("test_event").unwrap();
        assert_eq!(handlers.len(), 2);
        
        api.remove_event_handler("test_event", "handler1").unwrap();
        let handlers = api.get_event_handlers("test_event").unwrap();
        assert_eq!(handlers.len(), 1);
    }

    #[test]
    fn test_event_types() {
        assert_eq!(SupportedEventType::CellChange.as_str(), "cell_change");
        assert_eq!(SupportedEventType::WorkbookOpen.as_str(), "workbook_open");
        
        let all_types = SupportedEventType::all_supported();
        assert!(all_types.contains(&"cell_change"));
        assert!(all_types.contains(&"workbook_open"));
    }

    #[test]
    fn test_event_trigger() {
        let api = EventsAPI::new();
        
        api.register_event_handler("cell_change", "console.log('test')").unwrap();
        
        let event = ScriptEvent {
            event_type: "cell_change".to_string(),
            sheet_id: Some("sheet1".to_string()),
            cell_address: Some("A1".to_string()),
            old_value: Some("old".to_string()),
            new_value: Some("new".to_string()),
            user_id: None,
            timestamp: Utc::now(),
        };
        
        let handlers = api.trigger_event(&event).unwrap();
        assert_eq!(handlers.len(), 1);
    }
}
