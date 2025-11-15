use super::{Connector, ConnectorMetadata, ConnectorType, ConnectorCapability};
use crate::data_connectivity::data_source::{ConnectionConfig, DataFrame, QueryDefinition, CellValue, ApiAuthentication, HttpMethod};
use async_trait::async_trait;
use reqwest::{Client, Method};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, CONTENT_TYPE};
use std::collections::HashMap;

/// REST API connector
pub struct RestAPIConnector {
    config: ConnectionConfig,
    base_url: String,
    auth: ApiAuthentication,
    headers: HashMap<String, String>,
    connected: bool,
}

impl RestAPIConnector {
    pub fn new(config: ConnectionConfig) -> Result<Self, String> {
        match &config {
            ConnectionConfig::RestAPI { base_url, auth, headers, .. } => {
                Ok(RestAPIConnector {
                    config: config.clone(),
                    base_url: base_url.clone(),
                    auth: auth.clone(),
                    headers: headers.clone(),
                    connected: false,
                })
            }
            _ => Err("Invalid configuration for REST API connector".to_string()),
        }
    }

    fn build_auth_headers(&self) -> HashMap<String, String> {
        let mut headers = self.headers.clone();
        
        match &self.auth {
            ApiAuthentication::None => {}
            ApiAuthentication::BasicAuth { username, password } => {
                let credentials = format!("{}:{}", username, password);
                let encoded = base64::encode(credentials.as_bytes());
                headers.insert("Authorization".to_string(), format!("Basic {}", encoded));
            }
            ApiAuthentication::BearerToken { token } => {
                headers.insert("Authorization".to_string(), format!("Bearer {}", token));
            }
            ApiAuthentication::ApiKey { key, header_name } => {
                headers.insert(header_name.clone(), key.clone());
            }
            ApiAuthentication::OAuth2 { .. } => {
                // TODO: Implement OAuth2 flow
                // For now, assume token is already obtained
            }
        }
        
        headers
    }

    async fn execute_request(
        &self,
        endpoint: &str,
        method: &HttpMethod,
        body: Option<&str>,
        query_params: &HashMap<String, String>,
    ) -> Result<String, String> {
        // Construct full URL
        let url = format!("{}{}", self.base_url, endpoint);

        // Map headers
        let mut header_map = HeaderMap::new();
        for (k, v) in self.build_auth_headers() {
            if let (Ok(name), Ok(value)) = (HeaderName::from_bytes(k.as_bytes()), HeaderValue::from_str(&v)) {
                header_map.insert(name, value);
            }
        }

        // Build client with optional timeout
        let client = if let ConnectionConfig::RestAPI { timeout_seconds, .. } = &self.config {
            if *timeout_seconds > 0 {
                Client::builder()
                    .default_headers(header_map)
                    .timeout(std::time::Duration::from_secs(*timeout_seconds as u64))
                    .build()
                    .map_err(|e| format!("Failed to build HTTP client: {}", e))?
            } else {
                Client::builder()
                    .default_headers(header_map)
                    .build()
                    .map_err(|e| format!("Failed to build HTTP client: {}", e))?
            }
        } else {
            Client::builder()
                .default_headers(header_map)
                .build()
                .map_err(|e| format!("Failed to build HTTP client: {}", e))?
        };

        // Map method
        let req_method = match method {
            HttpMethod::GET => Method::GET,
            HttpMethod::POST => Method::POST,
            HttpMethod::PUT => Method::PUT,
            HttpMethod::DELETE => Method::DELETE,
            HttpMethod::PATCH => Method::PATCH,
        };

        // Start request
        let mut req = client
            .request(req_method, &url)
            .query(&query_params.iter().map(|(k,v)| (k.as_str(), v.as_str())).collect::<Vec<_>>());

        if let Some(b) = body {
            // Try to send JSON; if invalid JSON, send as raw body
            if serde_json::from_str::<serde_json::Value>(b).is_ok() {
                req = req.header(CONTENT_TYPE, "application/json").body(b.to_string());
            } else {
                req = req.body(b.to_string());
            }
        }

        let resp = req.send().await.map_err(|e| format!("HTTP request failed: {}", e))?;
        let status = resp.status();
        let text = resp.text().await.map_err(|e| format!("Failed to read response: {}", e))?;
        if !status.is_success() {
            return Err(format!("HTTP {}: {}", status.as_u16(), text));
        }
        Ok(text)
    }

    fn parse_json_response(&self, response: &str) -> Result<DataFrame, String> {
        // Parse JSON response
        let json: serde_json::Value = serde_json::from_str(response)
            .map_err(|e| format!("Failed to parse JSON: {}", e))?;

        // Extract data array
        let data_array = json.get("data")
            .or_else(|| json.as_array().map(|_| &json))
            .ok_or_else(|| "Response does not contain data array".to_string())?;

        let array = data_array.as_array()
            .ok_or_else(|| "Data is not an array".to_string())?;

        if array.is_empty() {
            return Ok(DataFrame::new(vec![]));
        }

        // Extract column names from first object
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
impl Connector for RestAPIConnector {
    async fn test_connection(&self) -> Result<bool, String> {
        // Try a simple GET request to base URL
        match self.execute_request("", &HttpMethod::GET, None, &HashMap::new()).await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    async fn connect(&mut self) -> Result<(), String> {
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn fetch_data(&self, query: &QueryDefinition) -> Result<DataFrame, String> {
        if !self.connected {
            return Err("Not connected to API".to_string());
        }

        match query {
            QueryDefinition::RestEndpoint { endpoint, method, body, query_params } => {
                let response = self.execute_request(
                    endpoint,
                    method,
                    body.as_deref(),
                    query_params,
                ).await?;

                self.parse_json_response(&response)
            }
            _ => Err("REST API only supports RestEndpoint queries".to_string()),
        }
    }

    fn get_metadata(&self) -> ConnectorMetadata {
        ConnectorMetadata {
            connector_type: ConnectorType::RestAPI,
            name: "REST API".to_string(),
            description: "REST API connector with OAuth support".to_string(),
            capabilities: vec![
                ConnectorCapability::Read,
                ConnectorCapability::Query,
            ],
        }
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

/// GraphQL connector
pub struct GraphQLConnector {
    config: ConnectionConfig,
    endpoint: String,
    auth: ApiAuthentication,
    headers: HashMap<String, String>,
    connected: bool,
}

impl GraphQLConnector {
    pub fn new(config: ConnectionConfig) -> Result<Self, String> {
        match &config {
            ConnectionConfig::GraphQL { endpoint, auth, headers } => {
                Ok(GraphQLConnector {
                    config: config.clone(),
                    endpoint: endpoint.clone(),
                    auth: auth.clone(),
                    headers: headers.clone(),
                    connected: false,
                })
            }
            _ => Err("Invalid configuration for GraphQL connector".to_string()),
        }
    }

    fn build_auth_headers(&self) -> HashMap<String, String> {
        let mut headers = self.headers.clone();
        headers.insert("Content-Type".to_string(), "application/json".to_string());
        
        match &self.auth {
            ApiAuthentication::None => {}
            ApiAuthentication::BearerToken { token } => {
                headers.insert("Authorization".to_string(), format!("Bearer {}", token));
            }
            ApiAuthentication::ApiKey { key, header_name } => {
                headers.insert(header_name.clone(), key.clone());
            }
            _ => {}
        }
        
        headers
    }

    async fn execute_graphql(
        &self,
        query: &str,
        variables: &HashMap<String, serde_json::Value>,
    ) -> Result<String, String> {
        // Build GraphQL request body
        let request_body = serde_json::json!({
            "query": query,
            "variables": variables,
        });

        // Headers
        let mut header_map = HeaderMap::new();
        header_map.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        for (k, v) in self.build_auth_headers() {
            if let (Ok(name), Ok(value)) = (HeaderName::from_bytes(k.as_bytes()), HeaderValue::from_str(&v)) {
                header_map.insert(name, value);
            }
        }

        let client = Client::builder()
            .default_headers(header_map)
            .build()
            .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

        let resp = client
            .post(&self.endpoint)
            .json(&request_body)
            .send()
            .await
            .map_err(|e| format!("GraphQL request failed: {}", e))?;

        let status = resp.status();
        let text = resp.text().await.map_err(|e| format!("Failed to read response: {}", e))?;
        if !status.is_success() {
            return Err(format!("HTTP {}: {}", status.as_u16(), text));
        }
        Ok(text)
    }

    fn parse_graphql_response(&self, response: &str) -> Result<DataFrame, String> {
        let json: serde_json::Value = serde_json::from_str(response)
            .map_err(|e| format!("Failed to parse JSON: {}", e))?;

        // Check for errors
        if let Some(errors) = json.get("errors") {
            return Err(format!("GraphQL errors: {}", errors));
        }

        // Extract data
        let data = json.get("data")
            .ok_or_else(|| "Response does not contain data field".to_string())?;

        // Find the first array in the response
        let array = self.find_first_array(data)
            .ok_or_else(|| "No array found in GraphQL response".to_string())?;

        if array.is_empty() {
            return Ok(DataFrame::new(vec![]));
        }

        // Extract columns and rows
        let first_obj = array[0].as_object()
            .ok_or_else(|| "Array elements are not objects".to_string())?;

        let columns: Vec<String> = first_obj.keys().cloned().collect();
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
impl Connector for GraphQLConnector {
    async fn test_connection(&self) -> Result<bool, String> {
        // Try a simple introspection query
        let query = "{ __schema { queryType { name } } }";
        match self.execute_graphql(query, &HashMap::new()).await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    async fn connect(&mut self) -> Result<(), String> {
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn fetch_data(&self, query: &QueryDefinition) -> Result<DataFrame, String> {
        if !self.connected {
            return Err("Not connected to GraphQL endpoint".to_string());
        }

        match query {
            QueryDefinition::GraphQLQuery { query, variables } => {
                let response = self.execute_graphql(query, variables).await?;
                self.parse_graphql_response(&response)
            }
            _ => Err("GraphQL connector only supports GraphQLQuery".to_string()),
        }
    }

    fn get_metadata(&self) -> ConnectorMetadata {
        ConnectorMetadata {
            connector_type: ConnectorType::GraphQL,
            name: "GraphQL".to_string(),
            description: "GraphQL API connector".to_string(),
            capabilities: vec![
                ConnectorCapability::Read,
                ConnectorCapability::Query,
                ConnectorCapability::Schema,
            ],
        }
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

// Helper module for base64 encoding (simplified)
mod base64 {
    pub fn encode(data: &[u8]) -> String {
        // Simplified base64 encoding
        // In production, use the base64 crate
        let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut result = String::new();
        
        for chunk in data.chunks(3) {
            let mut buf = [0u8; 3];
            for (i, &byte) in chunk.iter().enumerate() {
                buf[i] = byte;
            }
            
            result.push(alphabet[(buf[0] >> 2) as usize] as char);
            result.push(alphabet[(((buf[0] & 0x03) << 4) | (buf[1] >> 4)) as usize] as char);
            
            if chunk.len() > 1 {
                result.push(alphabet[(((buf[1] & 0x0f) << 2) | (buf[2] >> 6)) as usize] as char);
            } else {
                result.push('=');
            }
            
            if chunk.len() > 2 {
                result.push(alphabet[(buf[2] & 0x3f) as usize] as char);
            } else {
                result.push('=');
            }
        }
        
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_rest_api_connector() {
        let config = ConnectionConfig::RestAPI {
            base_url: "https://api.example.com".to_string(),
            auth: ApiAuthentication::None,
            headers: HashMap::new(),
            timeout_seconds: 30,
        };

        let mut connector = RestAPIConnector::new(config).unwrap();
        assert!(!connector.is_connected());
        
        connector.connect().await.unwrap();
        assert!(connector.is_connected());
    }

    #[test]
    fn test_json_parsing() {
        let config = ConnectionConfig::RestAPI {
            base_url: "https://api.example.com".to_string(),
            auth: ApiAuthentication::None,
            headers: HashMap::new(),
            timeout_seconds: 30,
        };

        let connector = RestAPIConnector::new(config).unwrap();
        let json = r#"{"data": [{"id": 1, "name": "Test", "value": 42.5}]}"#;
        
        let df = connector.parse_json_response(json).unwrap();
        assert_eq!(df.col_count(), 3);
        assert_eq!(df.row_count(), 1);
    }
}
