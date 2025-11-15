use super::{APIModule, APIError, NativeFunction, native_fn};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// API for user interface operations (dialogs, notifications, etc.)
pub struct UIAPI;

impl UIAPI {
    pub fn new() -> Self {
        UIAPI
    }

    /// Show a message dialog
    pub fn show_dialog(&self, title: &str, message: &str, buttons: &[String]) -> Result<String, APIError> {
        if title.is_empty() {
            return Err(APIError::InvalidArguments("Dialog title cannot be empty".to_string()));
        }

        if buttons.is_empty() {
            return Err(APIError::InvalidArguments("Dialog must have at least one button".to_string()));
        }

        // TODO: Implement actual dialog via Tauri API
        // For now, return the first button as clicked
        Ok(buttons[0].clone())
    }

    /// Show an input dialog
    pub fn show_input_dialog(&self, title: &str, prompt: &str, default_value: &str) -> Result<String, APIError> {
        if title.is_empty() {
            return Err(APIError::InvalidArguments("Dialog title cannot be empty".to_string()));
        }

        // TODO: Implement actual input dialog via Tauri API
        // For now, return the default value
        Ok(default_value.to_string())
    }

    /// Show a confirmation dialog
    pub fn show_confirmation(&self, title: &str, message: &str) -> Result<bool, APIError> {
        let result = self.show_dialog(title, message, &["Yes".to_string(), "No".to_string()])?;
        Ok(result == "Yes")
    }

    /// Show a toast notification
    pub fn show_toast(&self, message: &str, toast_type: ToastType, duration_ms: Option<u64>) -> Result<(), APIError> {
        if message.is_empty() {
            return Err(APIError::InvalidArguments("Toast message cannot be empty".to_string()));
        }

        // TODO: Implement actual toast notification
        // For now, just log to console
        println!("[{:?}] {}", toast_type, message);
        Ok(())
    }

    /// Show a progress dialog
    pub fn show_progress(&self, title: &str, message: &str) -> Result<String, APIError> {
        if title.is_empty() {
            return Err(APIError::InvalidArguments("Progress title cannot be empty".to_string()));
        }

        // TODO: Implement actual progress dialog
        // Return progress ID for updating
        Ok("progress_1".to_string())
    }

    /// Update progress dialog
    pub fn update_progress(&self, progress_id: &str, progress: f64, message: Option<&str>) -> Result<(), APIError> {
        if progress < 0.0 || progress > 1.0 {
            return Err(APIError::InvalidArguments("Progress must be between 0.0 and 1.0".to_string()));
        }

        // TODO: Implement progress update
        println!("Progress {}: {:.1}% - {}", progress_id, progress * 100.0, message.unwrap_or(""));
        Ok(())
    }

    /// Close progress dialog
    pub fn close_progress(&self, progress_id: &str) -> Result<(), APIError> {
        // TODO: Implement progress close
        println!("Closing progress: {}", progress_id);
        Ok(())
    }

    /// Show file picker dialog
    pub fn show_file_picker(&self, options: FilePickerOptions) -> Result<Option<String>, APIError> {
        // TODO: Implement file picker via Tauri API
        // For now, return None (cancelled)
        Ok(None)
    }

    /// Show save file dialog
    pub fn show_save_dialog(&self, options: SaveDialogOptions) -> Result<Option<String>, APIError> {
        // TODO: Implement save dialog via Tauri API
        // For now, return None (cancelled)
        Ok(None)
    }

    /// Show color picker dialog
    pub fn show_color_picker(&self, initial_color: Option<&str>) -> Result<Option<String>, APIError> {
        // TODO: Implement color picker
        // For now, return initial color or default
        Ok(Some(initial_color.unwrap_or("#000000").to_string()))
    }

    /// Set status bar message
    pub fn set_status_message(&self, message: &str) -> Result<(), APIError> {
        // TODO: Implement status bar update
        println!("Status: {}", message);
        Ok(())
    }

    /// Show context menu
    pub fn show_context_menu(&self, items: &[ContextMenuItem], x: i32, y: i32) -> Result<Option<String>, APIError> {
        if items.is_empty() {
            return Err(APIError::InvalidArguments("Context menu must have at least one item".to_string()));
        }

        // TODO: Implement context menu
        // For now, return None (no selection)
        Ok(None)
    }

    /// Create custom dialog
    pub fn create_custom_dialog(&self, config: CustomDialogConfig) -> Result<CustomDialogResult, APIError> {
        if config.title.is_empty() {
            return Err(APIError::InvalidArguments("Dialog title cannot be empty".to_string()));
        }

        // TODO: Implement custom dialog builder
        Ok(CustomDialogResult {
            button_clicked: "OK".to_string(),
            field_values: HashMap::new(),
        })
    }
}

impl Default for UIAPI {
    fn default() -> Self {
        Self::new()
    }
}

impl APIModule for UIAPI {
    fn get_native_functions(&self) -> HashMap<String, NativeFunction> {
        let mut functions = HashMap::new();

        // showDialog(title, message, buttons_json)
        functions.insert(
            "__nexus_native_show_dialog".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 3 {
                    return Err("showDialog requires 3 arguments: title, message, buttons".to_string());
                }
                
                let title = &args[0];
                let message = &args[1];
                let buttons_json = &args[2];
                
                let buttons: Vec<String> = serde_json::from_str(buttons_json)
                    .map_err(|_| "Invalid buttons JSON")?;
                
                let api = UIAPI::new();
                match api.show_dialog(title, message, &buttons) {
                    Ok(result) => Ok(result),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // showInputDialog(title, prompt, defaultValue)
        functions.insert(
            "__nexus_native_show_input_dialog".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 3 {
                    return Err("showInputDialog requires 3 arguments: title, prompt, defaultValue".to_string());
                }
                
                let title = &args[0];
                let prompt = &args[1];
                let default_value = &args[2];
                
                let api = UIAPI::new();
                match api.show_input_dialog(title, prompt, default_value) {
                    Ok(result) => Ok(result),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // showToast(message, type, duration)
        functions.insert(
            "__nexus_native_show_toast".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() < 2 || args.len() > 3 {
                    return Err("showToast requires 2-3 arguments: message, type, duration (optional)".to_string());
                }
                
                let message = &args[0];
                let toast_type = match args[1].as_str() {
                    "info" => ToastType::Info,
                    "success" => ToastType::Success,
                    "warning" => ToastType::Warning,
                    "error" => ToastType::Error,
                    _ => return Err("Invalid toast type. Use: info, success, warning, error".to_string()),
                };
                
                let duration = if args.len() > 2 {
                    Some(args[2].parse().map_err(|_| "Invalid duration")?)
                } else {
                    None
                };
                
                let api = UIAPI::new();
                match api.show_toast(message, toast_type, duration) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // showProgress(title, message)
        functions.insert(
            "__nexus_native_show_progress".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 2 {
                    return Err("showProgress requires 2 arguments: title, message".to_string());
                }
                
                let title = &args[0];
                let message = &args[1];
                
                let api = UIAPI::new();
                match api.show_progress(title, message) {
                    Ok(progress_id) => Ok(progress_id),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // updateProgress(progressId, progress, message?)
        functions.insert(
            "__nexus_native_update_progress".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() < 2 || args.len() > 3 {
                    return Err("updateProgress requires 2-3 arguments: progressId, progress, message (optional)".to_string());
                }
                
                let progress_id = &args[0];
                let progress: f64 = args[1].parse().map_err(|_| "Invalid progress value")?;
                let message = args.get(2).map(|s| s.as_str());
                
                let api = UIAPI::new();
                match api.update_progress(progress_id, progress, message) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        // setStatusMessage(message)
        functions.insert(
            "__nexus_native_set_status_message".to_string(),
            native_fn(|args: &[String]| -> Result<String, String> {
                if args.len() != 1 {
                    return Err("setStatusMessage requires 1 argument: message".to_string());
                }
                
                let message = &args[0];
                let api = UIAPI::new();
                match api.set_status_message(message) {
                    Ok(_) => Ok("true".to_string()),
                    Err(e) => Err(e.message()),
                }
            })
        );

        functions
    }
}

/// Toast notification types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToastType {
    Info,
    Success,
    Warning,
    Error,
}

/// File picker options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePickerOptions {
    pub title: String,
    pub filters: Vec<FileFilter>,
    pub multiple: bool,
    pub directory: bool,
}

/// File filter for file picker
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// Save dialog options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveDialogOptions {
    pub title: String,
    pub default_name: Option<String>,
    pub filters: Vec<FileFilter>,
}

/// Context menu item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextMenuItem {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub separator_after: bool,
    pub icon: Option<String>,
}

/// Custom dialog configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomDialogConfig {
    pub title: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fields: Vec<DialogField>,
    pub buttons: Vec<String>,
}

/// Dialog field types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DialogField {
    Text { 
        id: String,
        label: String,
        default_value: String,
        required: bool,
    },
    Number {
        id: String,
        label: String,
        default_value: f64,
        min: Option<f64>,
        max: Option<f64>,
    },
    Checkbox {
        id: String,
        label: String,
        default_value: bool,
    },
    Select {
        id: String,
        label: String,
        options: Vec<String>,
        default_index: usize,
    },
    Range {
        id: String,
        label: String,
        default_value: String,
    },
}

/// Custom dialog result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomDialogResult {
    pub button_clicked: String,
    pub field_values: HashMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dialog_validation() {
        let api = UIAPI::new();
        
        let result = api.show_dialog("Test", "Message", &["OK".to_string()]);
        assert!(result.is_ok());
        
        let result = api.show_dialog("", "Message", &["OK".to_string()]);
        assert!(result.is_err());
        
        let result = api.show_dialog("Test", "Message", &[]);
        assert!(result.is_err());
    }

    #[test]
    fn test_toast_types() {
        let api = UIAPI::new();
        
        assert!(api.show_toast("Info", ToastType::Info, None).is_ok());
        assert!(api.show_toast("Success", ToastType::Success, Some(3000)).is_ok());
        assert!(api.show_toast("", ToastType::Error, None).is_err());
    }

    #[test]
    fn test_progress_validation() {
        let api = UIAPI::new();
        
        assert!(api.update_progress("test", 0.5, None).is_ok());
        assert!(api.update_progress("test", -0.1, None).is_err());
        assert!(api.update_progress("test", 1.1, None).is_err());
    }
}
