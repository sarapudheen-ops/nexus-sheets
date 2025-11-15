use super::data_source::DataSource;
use super::transformations::TransformStep;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Query manager for persistent queries
pub struct QueryManager {
    queries: HashMap<String, DataQuery>,
}

impl QueryManager {
    pub fn new() -> Self {
        QueryManager {
            queries: HashMap::new(),
        }
    }

    pub fn add_query(&mut self, query: DataQuery) -> Result<String, String> {
        let id = query.id.clone();
        if self.queries.contains_key(&id) {
            return Err(format!("Query with ID '{}' already exists", id));
        }
        self.queries.insert(id.clone(), query);
        Ok(id)
    }

    pub fn get_query(&self, id: &str) -> Result<&DataQuery, String> {
        self.queries.get(id)
            .ok_or_else(|| format!("Query with ID '{}' not found", id))
    }

    pub fn delete_query(&mut self, id: &str) -> Result<(), String> {
        if self.queries.remove(id).is_none() {
            return Err(format!("Query with ID '{}' not found", id));
        }
        Ok(())
    }

    pub fn list_queries(&self) -> Vec<DataQuery> {
        self.queries.values().cloned().collect()
    }

    pub fn update_last_refresh(&mut self, id: &str) -> Result<(), String> {
        let query = self.queries.get_mut(id)
            .ok_or_else(|| format!("Query with ID '{}' not found", id))?;
        
        query.last_refresh = Some(chrono::Utc::now());
        Ok(())
    }

    pub fn get_query_status(&self, id: &str) -> Result<super::QueryStatus, String> {
        let query = self.get_query(id)?;
        
        Ok(super::QueryStatus {
            query_id: query.id.clone(),
            status: super::ExecutionStatus::NotExecuted,
            last_refresh: query.last_refresh,
            next_refresh: None,
            row_count: None,
            error: None,
        })
    }
}

impl Default for QueryManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Data query definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataQuery {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub source: DataSource,
    pub query_definition: super::data_source::QueryDefinition,
    pub transforms: Vec<TransformStep>,
    pub refresh_interval: Option<std::time::Duration>,
    pub last_refresh: Option<chrono::DateTime<chrono::Utc>>,
}

impl DataQuery {
    pub fn new(id: String, name: String, source: DataSource) -> Self {
        DataQuery {
            id,
            name,
            description: None,
            source,
            query_definition: super::data_source::QueryDefinition::SQL {
                query: String::new(),
                parameters: HashMap::new(),
            },
            transforms: Vec::new(),
            refresh_interval: None,
            last_refresh: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_manager() {
        let mut manager = QueryManager::new();
        
        let query = DataQuery::new(
            "test_query".to_string(),
            "Test Query".to_string(),
            DataSource {
                id: "test_source".to_string(),
                name: "Test".to_string(),
                connection_id: "conn1".to_string(),
                config: super::super::data_source::ConnectionConfig::Database {
                    host: "localhost".to_string(),
                    port: 5432,
                    database: "test".to_string(),
                    username: "user".to_string(),
                    password: "pass".to_string(),
                    database_type: super::super::data_source::DatabaseType::PostgreSQL,
                    ssl: false,
                },
                query_definition: super::super::data_source::QueryDefinition::SQL {
                    query: "SELECT * FROM test".to_string(),
                    parameters: HashMap::new(),
                },
            },
        );
        
        manager.add_query(query).unwrap();
        assert_eq!(manager.list_queries().len(), 1);
    }
}
