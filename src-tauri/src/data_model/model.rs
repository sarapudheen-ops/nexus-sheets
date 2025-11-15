use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::data_model::{Relationship, Measure, Hierarchy};

/// Data model containing tables, relationships, and measures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataModel {
    pub tables: HashMap<String, ModelTable>,
    pub relationships: Vec<Relationship>,
    pub measures: HashMap<String, Measure>,
    pub hierarchies: Vec<Hierarchy>,
}

impl DataModel {
    pub fn new() -> Self {
        DataModel {
            tables: HashMap::new(),
            relationships: Vec::new(),
            measures: HashMap::new(),
            hierarchies: Vec::new(),
        }
    }

    pub fn add_table(&mut self, table: ModelTable) -> Result<(), String> {
        if self.tables.contains_key(&table.name) {
            return Err(format!("Table '{}' already exists", table.name));
        }
        self.tables.insert(table.name.clone(), table);
        Ok(())
    }

    pub fn get_table(&self, name: &str) -> Result<&ModelTable, String> {
        self.tables.get(name)
            .ok_or_else(|| format!("Table '{}' not found", name))
    }

    pub fn add_relationship(&mut self, relationship: Relationship) -> Result<(), String> {
        // Validate that tables exist
        self.get_table(&relationship.from_table)?;
        self.get_table(&relationship.to_table)?;
        
        self.relationships.push(relationship);
        Ok(())
    }

    pub fn add_measure(&mut self, measure: Measure) -> Result<(), String> {
        if self.measures.contains_key(&measure.name) {
            return Err(format!("Measure '{}' already exists", measure.name));
        }
        self.measures.insert(measure.name.clone(), measure);
        Ok(())
    }

    pub fn get_measure(&self, name: &str) -> Result<&Measure, String> {
        self.measures.get(name)
            .ok_or_else(|| format!("Measure '{}' not found", name))
    }

    pub fn get_relationships(&self) -> &[Relationship] {
        &self.relationships
    }

    pub fn table_count(&self) -> usize {
        self.tables.len()
    }

    pub fn relationship_count(&self) -> usize {
        self.relationships.len()
    }

    pub fn measure_count(&self) -> usize {
        self.measures.len()
    }

    pub fn total_row_count(&self) -> usize {
        self.tables.values().map(|t| t.row_count).sum()
    }

    /// Find relationships involving a table
    pub fn get_table_relationships(&self, table_name: &str) -> Vec<&Relationship> {
        self.relationships.iter()
            .filter(|r| r.from_table == table_name || r.to_table == table_name)
            .collect()
    }

    /// Get related table through relationship
    pub fn get_related_table(&self, from_table: &str, relationship_name: &str) -> Result<&ModelTable, String> {
        let rel = self.relationships.iter()
            .find(|r| r.from_table == from_table && r.id == relationship_name)
            .ok_or_else(|| format!("Relationship '{}' not found", relationship_name))?;
        
        self.get_table(&rel.to_table)
    }
}

impl Default for DataModel {
    fn default() -> Self {
        Self::new()
    }
}

/// Model table with column-store data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelTable {
    pub name: String,
    pub columns: Vec<ModelColumn>,
    pub row_count: usize,
    pub data: TableData,
    pub indexes: HashMap<String, TableIndex>,
}

impl ModelTable {
    pub fn new(name: String, columns: Vec<ModelColumn>) -> Self {
        ModelTable {
            name,
            columns,
            row_count: 0,
            data: TableData::new(),
            indexes: HashMap::new(),
        }
    }

    pub fn add_column(&mut self, column: ModelColumn) -> Result<(), String> {
        if self.columns.iter().any(|c| c.name == column.name) {
            return Err(format!("Column '{}' already exists", column.name));
        }
        self.columns.push(column);
        Ok(())
    }

    pub fn get_column(&self, name: &str) -> Result<&ModelColumn, String> {
        self.columns.iter()
            .find(|c| c.name == name)
            .ok_or_else(|| format!("Column '{}' not found", name))
    }

    pub fn create_index(&mut self, column_name: &str) -> Result<(), String> {
        let column = self.get_column(column_name)?;
        
        // Create index for the column
        let index = TableIndex {
            column_name: column_name.to_string(),
            index_type: IndexType::Hash,
            entries: HashMap::new(),
        };
        
        self.indexes.insert(column_name.to_string(), index);
        Ok(())
    }
}

/// Model column definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelColumn {
    pub name: String,
    pub data_type: ColumnDataType,
    pub is_key: bool,
    pub is_calculated: bool,
    pub expression: Option<String>, // For calculated columns
    pub format: Option<String>,
    pub description: Option<String>,
}

/// Column data types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ColumnDataType {
    Integer,
    Float,
    String,
    Boolean,
    DateTime,
    Currency,
    Percentage,
}

/// Table data storage (column-oriented)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableData {
    pub columns: HashMap<String, ColumnData>,
}

impl TableData {
    pub fn new() -> Self {
        TableData {
            columns: HashMap::new(),
        }
    }

    pub fn add_column(&mut self, name: String, data: ColumnData) {
        self.columns.insert(name, data);
    }

    pub fn get_column(&self, name: &str) -> Option<&ColumnData> {
        self.columns.get(name)
    }
}

impl Default for TableData {
    fn default() -> Self {
        Self::new()
    }
}

/// Column data storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ColumnData {
    Integer(Vec<Option<i64>>),
    Float(Vec<Option<f64>>),
    String(Vec<Option<String>>),
    Boolean(Vec<Option<bool>>),
}

impl ColumnData {
    pub fn len(&self) -> usize {
        match self {
            ColumnData::Integer(v) => v.len(),
            ColumnData::Float(v) => v.len(),
            ColumnData::String(v) => v.len(),
            ColumnData::Boolean(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_integer(&self, index: usize) -> Result<Option<i64>, String> {
        match self {
            ColumnData::Integer(v) => Ok(v.get(index).copied().flatten()),
            _ => Err("Column is not integer type".to_string()),
        }
    }

    pub fn get_float(&self, index: usize) -> Result<Option<f64>, String> {
        match self {
            ColumnData::Float(v) => Ok(v.get(index).copied().flatten()),
            _ => Err("Column is not float type".to_string()),
        }
    }
}

/// Table index for fast lookups
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableIndex {
    pub column_name: String,
    pub index_type: IndexType,
    pub entries: HashMap<String, Vec<usize>>, // value -> row indices
}

/// Index types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IndexType {
    Hash,
    BTree,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_model_creation() {
        let model = DataModel::new();
        assert_eq!(model.table_count(), 0);
    }

    #[test]
    fn test_add_table() {
        let mut model = DataModel::new();
        
        let table = ModelTable::new(
            "Sales".to_string(),
            vec![
                ModelColumn {
                    name: "Amount".to_string(),
                    data_type: ColumnDataType::Currency,
                    is_key: false,
                    is_calculated: false,
                    expression: None,
                    format: Some("$#,##0.00".to_string()),
                    description: None,
                },
            ],
        );
        
        model.add_table(table).unwrap();
        assert_eq!(model.table_count(), 1);
        assert!(model.get_table("Sales").is_ok());
    }

    #[test]
    fn test_column_data() {
        let data = ColumnData::Integer(vec![Some(1), Some(2), None, Some(4)]);
        assert_eq!(data.len(), 4);
        assert_eq!(data.get_integer(0).unwrap(), Some(1));
        assert_eq!(data.get_integer(2).unwrap(), None);
    }
}
