use super::{Connector, ConnectorMetadata, ConnectorType, ConnectorCapability};
use crate::data_connectivity::data_source::{ConnectionConfig, DataFrame, QueryDefinition, CellValue, FileType};
use async_trait::async_trait;
use std::fs;
use std::path::Path;

/// CSV file connector
pub struct CSVConnector {
    config: ConnectionConfig,
    file_path: String,
    delimiter: char,
    has_header: bool,
    connected: bool,
}

impl CSVConnector {
    pub fn new(config: ConnectionConfig) -> Result<Self, String> {
        match &config {
            ConnectionConfig::File { path, file_type, .. } => {
                let (delimiter, has_header) = match file_type {
                    FileType::CSV { delimiter, has_header } => (*delimiter, *has_header),
                    _ => return Err("Invalid file type for CSV connector".to_string()),
                };

                Ok(CSVConnector {
                    config: config.clone(),
                    file_path: path.clone(),
                    delimiter,
                    has_header,
                    connected: false,
                })
            }
            _ => Err("Invalid configuration for CSV connector".to_string()),
        }
    }

    fn parse_csv(&self, content: &str, skip_rows: usize, limit_rows: Option<usize>) -> Result<DataFrame, String> {
        let lines: Vec<&str> = content.lines().skip(skip_rows).collect();
        
        if lines.is_empty() {
            return Ok(DataFrame::new(vec![]));
        }

        // Parse header
        let (columns, data_start) = if self.has_header {
            let header_line = lines[0];
            let columns: Vec<String> = header_line
                .split(self.delimiter)
                .map(|s| s.trim().to_string())
                .collect();
            (columns, 1)
        } else {
            // Generate column names
            let first_line = lines[0];
            let col_count = first_line.split(self.delimiter).count();
            let columns: Vec<String> = (0..col_count)
                .map(|i| format!("Column{}", i + 1))
                .collect();
            (columns, 0)
        };

        // Parse data rows
        let data_lines = if let Some(limit) = limit_rows {
            &lines[data_start..std::cmp::min(data_start + limit, lines.len())]
        } else {
            &lines[data_start..]
        };

        let mut rows = Vec::new();
        for line in data_lines {
            if line.trim().is_empty() {
                continue;
            }

            let values: Vec<&str> = line.split(self.delimiter).collect();
            let mut row = Vec::new();

            for (i, value) in values.iter().enumerate() {
                if i >= columns.len() {
                    break; // Skip extra columns
                }

                let trimmed = value.trim();
                let cell_value = self.parse_cell_value(trimmed);
                row.push(cell_value);
            }

            // Pad with nulls if row is short
            while row.len() < columns.len() {
                row.push(CellValue::Null);
            }

            rows.push(row);
        }

        Ok(DataFrame::with_rows(columns, rows))
    }

    fn parse_cell_value(&self, value: &str) -> CellValue {
        if value.is_empty() {
            return CellValue::Null;
        }

        // Try to parse as number
        if let Ok(i) = value.parse::<i64>() {
            return CellValue::Integer(i);
        }

        if let Ok(f) = value.parse::<f64>() {
            return CellValue::Float(f);
        }

        // Try to parse as boolean
        match value.to_lowercase().as_str() {
            "true" | "yes" | "1" => return CellValue::Boolean(true),
            "false" | "no" | "0" => return CellValue::Boolean(false),
            _ => {}
        }

        // Default to string
        CellValue::String(value.to_string())
    }
}

#[async_trait]
impl Connector for CSVConnector {
    async fn test_connection(&self) -> Result<bool, String> {
        Ok(Path::new(&self.file_path).exists())
    }

    async fn connect(&mut self) -> Result<(), String> {
        if !Path::new(&self.file_path).exists() {
            return Err(format!("File not found: {}", self.file_path));
        }
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn fetch_data(&self, query: &QueryDefinition) -> Result<DataFrame, String> {
        if !self.connected {
            return Err("Not connected to file".to_string());
        }

        let content = fs::read_to_string(&self.file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        match query {
            QueryDefinition::FileRead { skip_rows, limit_rows } => {
                self.parse_csv(&content, *skip_rows, *limit_rows)
            }
            _ => Err("CSV connector only supports FileRead queries".to_string()),
        }
    }

    fn get_metadata(&self) -> ConnectorMetadata {
        ConnectorMetadata {
            connector_type: ConnectorType::CSV,
            name: "CSV File".to_string(),
            description: "CSV file connector with delimiter support".to_string(),
            capabilities: vec![
                ConnectorCapability::Read,
            ],
        }
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

/// JSON file connector
pub struct JSONConnector {
    config: ConnectionConfig,
    file_path: String,
    is_array: bool,
    connected: bool,
}

impl JSONConnector {
    pub fn new(config: ConnectionConfig) -> Result<Self, String> {
        match &config {
            ConnectionConfig::File { path, file_type, .. } => {
                let is_array = match file_type {
                    FileType::JSON { is_array } => *is_array,
                    _ => return Err("Invalid file type for JSON connector".to_string()),
                };

                Ok(JSONConnector {
                    config: config.clone(),
                    file_path: path.clone(),
                    is_array,
                    connected: false,
                })
            }
            _ => Err("Invalid configuration for JSON connector".to_string()),
        }
    }

    fn parse_json(&self, content: &str) -> Result<DataFrame, String> {
        let json: serde_json::Value = serde_json::from_str(content)
            .map_err(|e| format!("Failed to parse JSON: {}", e))?;

        let array = if self.is_array {
            json.as_array()
                .ok_or_else(|| "JSON root is not an array".to_string())?
        } else {
            // Try to find an array in the object
            self.find_first_array(&json)
                .ok_or_else(|| "No array found in JSON".to_string())?
        };

        if array.is_empty() {
            return Ok(DataFrame::new(vec![]));
        }

        // Extract columns from first object
        let first_obj = array[0].as_object()
            .ok_or_else(|| "Array elements are not objects".to_string())?;

        let columns: Vec<String> = first_obj.keys().cloned().collect();

        // Extract rows
        let mut rows = Vec::new();
        for item in array {
            let obj = item.as_object()
                .ok_or_else(|| "Array element is not an object".to_string())?;

            let mut row = Vec::new();
            for col_name in &columns {
                let cell_value = match obj.get(col_name) {
                    None => CellValue::Null,
                    Some(val) => self.json_value_to_cell_value(val),
                };
                row.push(cell_value);
            }
            rows.push(row);
        }

        Ok(DataFrame::with_rows(columns, rows))
    }

    fn find_first_array<'a>(&self, value: &'a serde_json::Value) -> Option<&'a Vec<serde_json::Value>> {
        match value {
            serde_json::Value::Array(arr) => Some(arr),
            serde_json::Value::Object(obj) => {
                for (_key, val) in obj {
                    if let Some(arr) = self.find_first_array(val) {
                        return Some(arr);
                    }
                }
                None
            }
            _ => None,
        }
    }

    fn json_value_to_cell_value(&self, val: &serde_json::Value) -> CellValue {
        match val {
            serde_json::Value::Null => CellValue::Null,
            serde_json::Value::Bool(b) => CellValue::Boolean(*b),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    CellValue::Integer(i)
                } else if let Some(f) = n.as_f64() {
                    CellValue::Float(f)
                } else {
                    CellValue::Null
                }
            }
            serde_json::Value::String(s) => CellValue::String(s.clone()),
            serde_json::Value::Array(_) => CellValue::String(val.to_string()),
            serde_json::Value::Object(_) => CellValue::String(val.to_string()),
        }
    }
}

#[async_trait]
impl Connector for JSONConnector {
    async fn test_connection(&self) -> Result<bool, String> {
        Ok(Path::new(&self.file_path).exists())
    }

    async fn connect(&mut self) -> Result<(), String> {
        if !Path::new(&self.file_path).exists() {
            return Err(format!("File not found: {}", self.file_path));
        }
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn fetch_data(&self, query: &QueryDefinition) -> Result<DataFrame, String> {
        if !self.connected {
            return Err("Not connected to file".to_string());
        }

        let content = fs::read_to_string(&self.file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        match query {
            QueryDefinition::FileRead { .. } => {
                self.parse_json(&content)
            }
            _ => Err("JSON connector only supports FileRead queries".to_string()),
        }
    }

    fn get_metadata(&self) -> ConnectorMetadata {
        ConnectorMetadata {
            connector_type: ConnectorType::JSON,
            name: "JSON File".to_string(),
            description: "JSON file connector".to_string(),
            capabilities: vec![
                ConnectorCapability::Read,
            ],
        }
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

/// Excel file connector (uses existing import functionality)
pub struct ExcelConnector {
    config: ConnectionConfig,
    file_path: String,
    sheet_name: Option<String>,
    connected: bool,
}

impl ExcelConnector {
    pub fn new(config: ConnectionConfig) -> Result<Self, String> {
        match &config {
            ConnectionConfig::File { path, file_type, .. } => {
                let sheet_name = match file_type {
                    FileType::Excel { sheet_name } => sheet_name.clone(),
                    _ => return Err("Invalid file type for Excel connector".to_string()),
                };

                Ok(ExcelConnector {
                    config: config.clone(),
                    file_path: path.clone(),
                    sheet_name,
                    connected: false,
                })
            }
            _ => Err("Invalid configuration for Excel connector".to_string()),
        }
    }
}

#[async_trait]
impl Connector for ExcelConnector {
    async fn test_connection(&self) -> Result<bool, String> {
        Ok(Path::new(&self.file_path).exists())
    }

    async fn connect(&mut self) -> Result<(), String> {
        if !Path::new(&self.file_path).exists() {
            return Err(format!("File not found: {}", self.file_path));
        }
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn fetch_data(&self, _query: &QueryDefinition) -> Result<DataFrame, String> {
        if !self.connected {
            return Err("Not connected to file".to_string());
        }

        // TODO: Use existing Excel import functionality from import_export.rs
        // For now, return empty dataframe
        Err("Excel connector implementation pending - use import_excel command".to_string())
    }

    fn get_metadata(&self) -> ConnectorMetadata {
        ConnectorMetadata {
            connector_type: ConnectorType::Excel,
            name: "Excel File".to_string(),
            description: "Excel file connector (.xlsx, .xls)".to_string(),
            capabilities: vec![
                ConnectorCapability::Read,
                ConnectorCapability::Write,
            ],
        }
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csv_parsing() {
        let config = ConnectionConfig::File {
            path: "test.csv".to_string(),
            file_type: FileType::CSV {
                delimiter: ',',
                has_header: true,
            },
            encoding: "utf-8".to_string(),
        };

        let connector = CSVConnector::new(config).unwrap();
        
        let csv_content = "name,age,score\nAlice,30,95.5\nBob,25,87.3";
        let df = connector.parse_csv(csv_content, 0, None).unwrap();
        
        assert_eq!(df.col_count(), 3);
        assert_eq!(df.row_count(), 2);
        assert_eq!(df.columns[0], "name");
    }

    #[test]
    fn test_json_parsing() {
        let config = ConnectionConfig::File {
            path: "test.json".to_string(),
            file_type: FileType::JSON { is_array: true },
            encoding: "utf-8".to_string(),
        };

        let connector = JSONConnector::new(config).unwrap();
        
        let json_content = r#"[{"name": "Alice", "age": 30}, {"name": "Bob", "age": 25}]"#;
        let df = connector.parse_json(json_content).unwrap();
        
        assert_eq!(df.col_count(), 2);
        assert_eq!(df.row_count(), 2);
    }
}
