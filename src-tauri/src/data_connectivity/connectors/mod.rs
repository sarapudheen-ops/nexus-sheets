pub mod database;
pub mod rest_api;
pub mod file;

use crate::data_connectivity::data_source::{ConnectionConfig, DataFrame, QueryDefinition};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Trait that all connectors must implement
#[async_trait]
pub trait Connector: Send + Sync {
    /// Test the connection
    async fn test_connection(&self) -> Result<bool, String>;
    
    /// Connect to the data source
    async fn connect(&mut self) -> Result<(), String>;
    
    /// Disconnect from the data source
    async fn disconnect(&mut self) -> Result<(), String>;
    
    /// Fetch data using the query definition
    async fn fetch_data(&self, query: &QueryDefinition) -> Result<DataFrame, String>;
    
    /// Get connection metadata
    fn get_metadata(&self) -> ConnectorMetadata;
    
    /// Check if connected
    fn is_connected(&self) -> bool;
}

/// Connector metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorMetadata {
    pub connector_type: ConnectorType,
    pub name: String,
    pub description: String,
    pub capabilities: Vec<ConnectorCapability>,
}

/// Types of connectors
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConnectorType {
    PostgreSQL,
    MySQL,
    SQLite,
    MongoDB,
    RestAPI,
    GraphQL,
    CSV,
    JSON,
    Excel,
    Parquet,
}

/// Connector capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConnectorCapability {
    Read,
    Write,
    Query,
    Schema,
    Batch,
    Streaming,
}

/// Create a connector based on configuration
pub fn create_connector(config: &ConnectionConfig) -> Result<Box<dyn Connector>, String> {
    match config {
        ConnectionConfig::Database { database_type, .. } => {
            match database_type {
                crate::data_connectivity::data_source::DatabaseType::PostgreSQL => {
                    Ok(Box::new(database::PostgreSQLConnector::new(config.clone())?))
                }
                crate::data_connectivity::data_source::DatabaseType::MySQL => {
                    Ok(Box::new(database::MySQLConnector::new(config.clone())?))
                }
                crate::data_connectivity::data_source::DatabaseType::SQLite => {
                    Ok(Box::new(database::SQLiteConnector::new(config.clone())?))
                }
                crate::data_connectivity::data_source::DatabaseType::MongoDB => {
                    Err("MongoDB connector not yet implemented".to_string())
                }
                crate::data_connectivity::data_source::DatabaseType::SQLServer => {
                    Err("SQL Server connector not yet implemented".to_string())
                }
            }
        }
        ConnectionConfig::RestAPI { .. } => {
            Ok(Box::new(rest_api::RestAPIConnector::new(config.clone())?))
        }
        ConnectionConfig::GraphQL { .. } => {
            Ok(Box::new(rest_api::GraphQLConnector::new(config.clone())?))
        }
        ConnectionConfig::File { file_type, .. } => {
            match file_type {
                crate::data_connectivity::data_source::FileType::CSV { .. } => {
                    Ok(Box::new(file::CSVConnector::new(config.clone())?))
                }
                crate::data_connectivity::data_source::FileType::JSON { .. } => {
                    Ok(Box::new(file::JSONConnector::new(config.clone())?))
                }
                crate::data_connectivity::data_source::FileType::Excel { .. } => {
                    Ok(Box::new(file::ExcelConnector::new(config.clone())?))
                }
                _ => Err("File type connector not yet implemented".to_string()),
            }
        }
        ConnectionConfig::CloudStorage { .. } => {
            Err("Cloud storage connector not yet implemented".to_string())
        }
    }
}

/// Connection pool manager for reusing connections
pub struct ConnectionPool {
    connections: std::collections::HashMap<String, Box<dyn Connector>>,
    max_connections: usize,
}

impl ConnectionPool {
    pub fn new(max_connections: usize) -> Self {
        ConnectionPool {
            connections: std::collections::HashMap::new(),
            max_connections,
        }
    }

    pub async fn get_or_create(
        &mut self,
        connection_id: &str,
        config: &ConnectionConfig,
    ) -> Result<&mut Box<dyn Connector>, String> {
        if !self.connections.contains_key(connection_id) {
            if self.connections.len() >= self.max_connections {
                return Err("Connection pool is full".to_string());
            }
            
            let mut connector = create_connector(config)?;
            connector.connect().await?;
            self.connections.insert(connection_id.to_string(), connector);
        }
        
        Ok(self.connections.get_mut(connection_id).unwrap())
    }

    pub async fn close(&mut self, connection_id: &str) -> Result<(), String> {
        if let Some(mut connector) = self.connections.remove(connection_id) {
            connector.disconnect().await?;
        }
        Ok(())
    }

    pub async fn close_all(&mut self) -> Result<(), String> {
        for (_, mut connector) in self.connections.drain() {
            connector.disconnect().await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connector_type() {
        let conn_type = ConnectorType::PostgreSQL;
        assert_eq!(conn_type, ConnectorType::PostgreSQL);
    }

    #[test]
    fn test_connection_pool_creation() {
        let pool = ConnectionPool::new(10);
        assert_eq!(pool.max_connections, 10);
    }
}
