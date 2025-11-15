use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Evaluation context for DAX expressions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationContext {
    pub filter_context: FilterContext,
    pub row_context: Option<RowContext>,
}

impl EvaluationContext {
    pub fn new() -> Self {
        EvaluationContext {
            filter_context: FilterContext::new(),
            row_context: None,
        }
    }

    pub fn with_row_context(mut self, row_context: RowContext) -> Self {
        self.row_context = Some(row_context);
        self
    }

    pub fn add_filter(&mut self, table: String, column: String, values: Vec<String>) {
        self.filter_context.add_filter(table, column, values);
    }
}

impl Default for EvaluationContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Filter context for data model queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterContext {
    pub filters: HashMap<String, TableFilter>,
}

impl FilterContext {
    pub fn new() -> Self {
        FilterContext {
            filters: HashMap::new(),
        }
    }

    pub fn add_filter(&mut self, table: String, column: String, values: Vec<String>) {
        let table_filter = self.filters.entry(table).or_insert_with(TableFilter::new);
        table_filter.add_column_filter(column, values);
    }

    pub fn get_table_filter(&self, table: &str) -> Option<&TableFilter> {
        self.filters.get(table)
    }
}

impl Default for FilterContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Filter for a specific table
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableFilter {
    pub column_filters: HashMap<String, Vec<String>>,
}

impl TableFilter {
    pub fn new() -> Self {
        TableFilter {
            column_filters: HashMap::new(),
        }
    }

    pub fn add_column_filter(&mut self, column: String, values: Vec<String>) {
        self.column_filters.insert(column, values);
    }
}

impl Default for TableFilter {
    fn default() -> Self {
        Self::new()
    }
}

/// Row context for iterating over table rows
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowContext {
    pub table: String,
    pub row_index: usize,
}

impl RowContext {
    pub fn new(table: String, row_index: usize) -> Self {
        RowContext { table, row_index }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluation_context() {
        let mut context = EvaluationContext::new();
        context.add_filter(
            "Sales".to_string(),
            "Region".to_string(),
            vec!["North".to_string(), "South".to_string()],
        );

        let table_filter = context.filter_context.get_table_filter("Sales");
        assert!(table_filter.is_some());
    }

    #[test]
    fn test_row_context() {
        let row_context = RowContext::new("Sales".to_string(), 42);
        let context = EvaluationContext::new().with_row_context(row_context);

        assert!(context.row_context.is_some());
        assert_eq!(context.row_context.unwrap().row_index, 42);
    }
}
