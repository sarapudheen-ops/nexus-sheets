pub mod connectors;
pub mod transformations;
pub mod query_manager;
pub mod data_source;
pub mod cache;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub use connectors::{Connector, ConnectorType};
pub use transformations::{TransformPipeline, TransformStep};
pub use query_manager::{DataQuery, QueryManager};
pub use data_source::{DataSource, DataFrame, ConnectionConfig};

/// Main data connectivity engine
pub struct DataConnectivityEngine {
    query_manager: QueryManager,
    active_connections: HashMap<String, Box<dyn Connector>>,
}

impl DataConnectivityEngine {
    pub fn new() -> Self {
        DataConnectivityEngine {
            query_manager: QueryManager::new(),
            active_connections: HashMap::new(),
        }
    }

    /// Execute a data query and return results
    pub async fn execute_query(&mut self, query_id: &str) -> Result<DataFrame, String> {
        // Clone the query data we need to avoid borrow issues
        let (source, query_def, transforms) = {
            let query = self.query_manager.get_query(query_id)?;
            (query.source.clone(), query.query_definition.clone(), query.transforms.clone())
        };
        
        // Get or create connection
        let connector = self.get_or_create_connector(&source)?;
        
        // Fetch data
        let mut data = connector.fetch_data(&query_def).await?;
        
        // Apply transformations
        let pipeline = TransformPipeline::new(transforms);
        data = pipeline.execute(data)?;
        
        // Update last refresh time
        self.query_manager.update_last_refresh(query_id)?;
        
        Ok(data)
    }

    /// Register a new data query
    pub fn register_query(&mut self, query: DataQuery) -> Result<String, String> {
        self.query_manager.add_query(query)
    }

    /// Refresh a query (re-execute and update data)
    pub async fn refresh_query(&mut self, query_id: &str) -> Result<DataFrame, String> {
        self.execute_query(query_id).await
    }

    /// Test a connection
    pub async fn test_connection(&mut self, config: &ConnectionConfig) -> Result<bool, String> {
        let connector = connectors::create_connector(config)?;
        connector.test_connection().await
    }

    /// Get or create a connector for a data source
    fn get_or_create_connector(&mut self, source: &DataSource) -> Result<&mut Box<dyn Connector>, String> {
        let connection_id = source.connection_id.clone();
        
        if !self.active_connections.contains_key(&connection_id) {
            let connector = connectors::create_connector(&source.config)?;
            self.active_connections.insert(connection_id.clone(), connector);
        }
        
        self.active_connections.get_mut(&connection_id)
            .ok_or_else(|| "Failed to get connector".to_string())
    }

    /// Close a connection
    pub async fn close_connection(&mut self, connection_id: &str) -> Result<(), String> {
        if let Some(mut connector) = self.active_connections.remove(connection_id) {
            connector.disconnect().await?;
        }
        Ok(())
    }

    /// List all registered queries
    pub fn list_queries(&self) -> Vec<DataQuery> {
        self.query_manager.list_queries()
    }

    /// Delete a query
    pub fn delete_query(&mut self, query_id: &str) -> Result<(), String> {
        self.query_manager.delete_query(query_id)
    }

    /// Get query status
    pub fn get_query_status(&self, query_id: &str) -> Result<QueryStatus, String> {
        self.query_manager.get_query_status(query_id)
    }
}

impl Default for DataConnectivityEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Query execution status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryStatus {
    pub query_id: String,
    pub status: ExecutionStatus,
    pub last_refresh: Option<chrono::DateTime<chrono::Utc>>,
    pub next_refresh: Option<chrono::DateTime<chrono::Utc>>,
    pub row_count: Option<usize>,
    pub error: Option<String>,
}

/// Execution status enum
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExecutionStatus {
    NotExecuted,
    Running,
    Success,
    Failed,
    Scheduled,
}

/// Connection metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionMetadata {
    pub id: String,
    pub name: String,
    pub connector_type: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_used: Option<chrono::DateTime<chrono::Utc>>,
    pub is_connected: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_engine_creation() {
        let engine = DataConnectivityEngine::new();
        assert_eq!(engine.list_queries().len(), 0);
    }
}
