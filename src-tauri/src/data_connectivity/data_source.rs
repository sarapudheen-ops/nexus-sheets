use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Data source configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSource {
    pub id: String,
    pub name: String,
    pub connection_id: String,
    pub config: ConnectionConfig,
    pub query_definition: QueryDefinition,
}

/// Connection configuration for different data sources
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ConnectionConfig {
    Database {
        host: String,
        port: u16,
        database: String,
        username: String,
        password: String, // In production, use secure storage
        database_type: DatabaseType,
        ssl: bool,
    },
    RestAPI {
        base_url: String,
        auth: ApiAuthentication,
        headers: HashMap<String, String>,
        timeout_seconds: u64,
    },
    GraphQL {
        endpoint: String,
        auth: ApiAuthentication,
        headers: HashMap<String, String>,
    },
    File {
        path: String,
        file_type: FileType,
        encoding: String,
    },
    CloudStorage {
        provider: CloudProvider,
        bucket: String,
        path: String,
        credentials: HashMap<String, String>,
    },
}

/// Database types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DatabaseType {
    PostgreSQL,
    MySQL,
    SQLite,
    SQLServer,
    MongoDB,
}

/// API authentication methods
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApiAuthentication {
    None,
    BasicAuth { username: String, password: String },
    BearerToken { token: String },
    ApiKey { key: String, header_name: String },
    OAuth2 { client_id: String, client_secret: String, token_url: String },
}

/// File types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FileType {
    CSV { delimiter: char, has_header: bool },
    JSON { is_array: bool },
    XML { root_element: String },
    Excel { sheet_name: Option<String> },
    Parquet,
}

/// Cloud storage providers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CloudProvider {
    AwsS3,
    AzureBlob,
    GoogleCloudStorage,
}

/// Query definition for different sources
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum QueryDefinition {
    SQL {
        query: String,
        parameters: HashMap<String, String>,
    },
    RestEndpoint {
        endpoint: String,
        method: HttpMethod,
        body: Option<String>,
        query_params: HashMap<String, String>,
    },
    GraphQLQuery {
        query: String,
        variables: HashMap<String, serde_json::Value>,
    },
    FileRead {
        skip_rows: usize,
        limit_rows: Option<usize>,
    },
    MongoQuery {
        collection: String,
        filter: String,
        projection: Option<String>,
    },
}

/// HTTP methods
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
}

/// DataFrame - tabular data structure similar to pandas/polars
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataFrame {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<CellValue>>,
    pub metadata: DataFrameMetadata,
}

impl DataFrame {
    pub fn new(columns: Vec<String>) -> Self {
        DataFrame {
            columns,
            rows: Vec::new(),
            metadata: DataFrameMetadata::default(),
        }
    }

    pub fn with_rows(columns: Vec<String>, rows: Vec<Vec<CellValue>>) -> Self {
        DataFrame {
            columns,
            rows,
            metadata: DataFrameMetadata::default(),
        }
    }

    pub fn add_row(&mut self, row: Vec<CellValue>) -> Result<(), String> {
        if row.len() != self.columns.len() {
            return Err(format!(
                "Row has {} columns, expected {}",
                row.len(),
                self.columns.len()
            ));
        }
        self.rows.push(row);
        Ok(())
    }

    pub fn get_column(&self, col_name: &str) -> Result<Vec<&CellValue>, String> {
        let col_index = self.columns.iter()
            .position(|c| c == col_name)
            .ok_or_else(|| format!("Column '{}' not found", col_name))?;
        
        Ok(self.rows.iter().map(|row| &row[col_index]).collect())
    }

    pub fn get_cell(&self, row: usize, col: usize) -> Result<&CellValue, String> {
        self.rows.get(row)
            .and_then(|r| r.get(col))
            .ok_or_else(|| format!("Cell at ({}, {}) not found", row, col))
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn col_count(&self) -> usize {
        self.columns.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Convert to 2D string array for easy transfer
    pub fn to_string_array(&self) -> Vec<Vec<String>> {
        self.rows.iter()
            .map(|row| row.iter().map(|cell| cell.to_string()).collect())
            .collect()
    }

    /// Filter rows based on predicate
    pub fn filter<F>(&self, predicate: F) -> Self
    where
        F: Fn(&[CellValue]) -> bool,
    {
        let filtered_rows: Vec<Vec<CellValue>> = self.rows.iter()
            .filter(|row| predicate(row))
            .cloned()
            .collect();
        
        DataFrame {
            columns: self.columns.clone(),
            rows: filtered_rows,
            metadata: self.metadata.clone(),
        }
    }

    /// Select specific columns
    pub fn select(&self, column_names: &[&str]) -> Result<Self, String> {
        let indices: Result<Vec<usize>, String> = column_names.iter()
            .map(|name| {
                self.columns.iter()
                    .position(|c| c == name)
                    .ok_or_else(|| format!("Column '{}' not found", name))
            })
            .collect();
        
        let indices = indices?;
        
        let new_columns: Vec<String> = indices.iter()
            .map(|&i| self.columns[i].clone())
            .collect();
        
        let new_rows: Vec<Vec<CellValue>> = self.rows.iter()
            .map(|row| indices.iter().map(|&i| row[i].clone()).collect())
            .collect();
        
        Ok(DataFrame {
            columns: new_columns,
            rows: new_rows,
            metadata: self.metadata.clone(),
        })
    }

    /// Sort by column
    pub fn sort_by(&mut self, column_name: &str, ascending: bool) -> Result<(), String> {
        let col_index = self.columns.iter()
            .position(|c| c == column_name)
            .ok_or_else(|| format!("Column '{}' not found", column_name))?;
        
        self.rows.sort_by(|a, b| {
            let cmp = a[col_index].partial_cmp(&b[col_index]).unwrap_or(std::cmp::Ordering::Equal);
            if ascending { cmp } else { cmp.reverse() }
        });
        
        Ok(())
    }
}

/// Cell value types in DataFrame
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, PartialOrd)]
#[serde(untagged)]
pub enum CellValue {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
    DateTime(String), // ISO 8601 format
    Binary(Vec<u8>),
}

impl CellValue {
    pub fn as_string(&self) -> String {
        match self {
            CellValue::Null => String::new(),
            CellValue::Boolean(b) => b.to_string(),
            CellValue::Integer(i) => i.to_string(),
            CellValue::Float(f) => f.to_string(),
            CellValue::String(s) => s.clone(),
            CellValue::DateTime(dt) => dt.clone(),
            CellValue::Binary(_) => "[Binary Data]".to_string(),
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            CellValue::Integer(i) => Some(*i as f64),
            CellValue::Float(f) => Some(*f),
            CellValue::String(s) => s.parse().ok(),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, CellValue::Null)
    }
}

impl std::fmt::Display for CellValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_string())
    }
}

/// DataFrame metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataFrameMetadata {
    pub source_type: Option<String>,
    pub query_time_ms: Option<u64>,
    pub row_count: usize,
    pub column_count: usize,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Default for DataFrameMetadata {
    fn default() -> Self {
        DataFrameMetadata {
            source_type: None,
            query_time_ms: None,
            row_count: 0,
            column_count: 0,
            created_at: chrono::Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dataframe_creation() {
        let df = DataFrame::new(vec!["col1".to_string(), "col2".to_string()]);
        assert_eq!(df.col_count(), 2);
        assert_eq!(df.row_count(), 0);
    }

    #[test]
    fn test_dataframe_add_row() {
        let mut df = DataFrame::new(vec!["Name".to_string(), "Age".to_string()]);
        
        df.add_row(vec![
            CellValue::String("Alice".to_string()),
            CellValue::Integer(30),
        ]).unwrap();
        
        assert_eq!(df.row_count(), 1);
    }

    #[test]
    fn test_dataframe_filter() {
        let df = DataFrame::with_rows(
            vec!["Name".to_string(), "Age".to_string()],
            vec![
                vec![CellValue::String("Alice".to_string()), CellValue::Integer(30)],
                vec![CellValue::String("Bob".to_string()), CellValue::Integer(25)],
                vec![CellValue::String("Charlie".to_string()), CellValue::Integer(35)],
            ],
        );
        
        let filtered = df.filter(|row| {
            if let CellValue::Integer(age) = &row[1] {
                *age > 28
            } else {
                false
            }
        });
        
        assert_eq!(filtered.row_count(), 2);
    }

    #[test]
    fn test_dataframe_select() {
        let df = DataFrame::with_rows(
            vec!["Name".to_string(), "Age".to_string(), "City".to_string()],
            vec![
                vec![
                    CellValue::String("Alice".to_string()),
                    CellValue::Integer(30),
                    CellValue::String("NYC".to_string()),
                ],
            ],
        );
        
        let selected = df.select(&["Name", "City"]).unwrap();
        assert_eq!(selected.col_count(), 2);
        assert_eq!(selected.columns[0], "Name");
        assert_eq!(selected.columns[1], "City");
    }

    #[test]
    fn test_cell_value_conversion() {
        let val = CellValue::Integer(42);
        assert_eq!(val.as_string(), "42");
        assert_eq!(val.as_f64(), Some(42.0));
        
        let val = CellValue::Null;
        assert!(val.is_null());
    }
}
