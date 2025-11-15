pub mod model;
pub mod relationship;
pub mod measure;
pub mod hierarchy;
pub mod context;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub use model::{DataModel, ModelTable, ModelColumn};
pub use relationship::{Relationship, Cardinality, CrossFilterDirection};
pub use measure::{Measure, CalculatedColumn};
pub use hierarchy::Hierarchy;
pub use context::{FilterContext, RowContext, EvaluationContext};

/// Data modeling engine for Power Pivot-like functionality
pub struct DataModelEngine {
    model: DataModel,
    cache: CalculationCache,
}

impl DataModelEngine {
    pub fn new() -> Self {
        DataModelEngine {
            model: DataModel::new(),
            cache: CalculationCache::new(),
        }
    }

    /// Add a table to the model
    pub fn add_table(&mut self, table: ModelTable) -> Result<(), String> {
        self.model.add_table(table)
    }

    /// Create a relationship between two tables
    pub fn create_relationship(&mut self, relationship: Relationship) -> Result<(), String> {
        self.model.add_relationship(relationship)
    }

    /// Add a calculated measure
    pub fn add_measure(&mut self, measure: Measure) -> Result<(), String> {
        // Validate DAX expression
        self.validate_dax_expression(&measure.expression)?;
        self.model.add_measure(measure)
    }

    /// Evaluate a measure with given context
    pub fn evaluate_measure(
        &mut self,
        measure_name: &str,
        context: &EvaluationContext,
    ) -> Result<f64, String> {
        // Check cache first
        let cache_key = format!("{}:{:?}", measure_name, context);
        if let Some(cached_value) = self.cache.get(&cache_key) {
            return Ok(cached_value);
        }

        // Get measure
        let measure = self.model.get_measure(measure_name)?;
        
        // Parse and evaluate DAX expression
        let result = self.evaluate_dax(&measure.expression, context)?;
        
        // Cache result
        self.cache.insert(cache_key, result);
        
        Ok(result)
    }

    /// Validate DAX expression syntax
    fn validate_dax_expression(&self, expression: &str) -> Result<(), String> {
        if expression.is_empty() {
            return Err("DAX expression cannot be empty".to_string());
        }
        
        // Basic validation - check for balanced parentheses
        let mut depth = 0;
        for ch in expression.chars() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth < 0 {
                        return Err("Unbalanced parentheses in DAX expression".to_string());
                    }
                }
                _ => {}
            }
        }
        
        if depth != 0 {
            return Err("Unbalanced parentheses in DAX expression".to_string());
        }
        
        Ok(())
    }

    /// Evaluate DAX expression (simplified implementation)
    fn evaluate_dax(&self, expression: &str, context: &EvaluationContext) -> Result<f64, String> {
        // This is a simplified implementation
        // In production, this would use a full DAX parser and evaluator
        
        // Handle simple aggregation functions
        if expression.starts_with("SUM(") {
            self.evaluate_sum(expression, context)
        } else if expression.starts_with("AVERAGE(") {
            self.evaluate_average(expression, context)
        } else if expression.starts_with("COUNT(") {
            self.evaluate_count(expression, context)
        } else if expression.starts_with("CALCULATE(") {
            self.evaluate_calculate(expression, context)
        } else {
            // Try to parse as a number
            expression.trim().parse::<f64>()
                .map_err(|_| format!("Cannot evaluate DAX expression: {}", expression))
        }
    }

    fn evaluate_sum(&self, _expression: &str, context: &EvaluationContext) -> Result<f64, String> {
        // Simplified implementation
        // Would extract table and column name, then sum values
        Ok(0.0)
    }

    fn evaluate_average(&self, _expression: &str, context: &EvaluationContext) -> Result<f64, String> {
        Ok(0.0)
    }

    fn evaluate_count(&self, _expression: &str, context: &EvaluationContext) -> Result<f64, String> {
        Ok(0.0)
    }

    fn evaluate_calculate(&self, _expression: &str, context: &EvaluationContext) -> Result<f64, String> {
        // CALCULATE modifies the filter context
        Ok(0.0)
    }

    /// Get table by name
    pub fn get_table(&self, name: &str) -> Result<&ModelTable, String> {
        self.model.get_table(name)
    }

    /// Get all relationships
    pub fn get_relationships(&self) -> &[Relationship] {
        self.model.get_relationships()
    }

    /// Clear calculation cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Get model statistics
    pub fn get_statistics(&self) -> ModelStatistics {
        ModelStatistics {
            table_count: self.model.table_count(),
            relationship_count: self.model.relationship_count(),
            measure_count: self.model.measure_count(),
            total_rows: self.model.total_row_count(),
            cache_size: self.cache.size(),
        }
    }
}

impl Default for DataModelEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Calculation cache for performance
struct CalculationCache {
    cache: HashMap<String, f64>,
    max_size: usize,
}

impl CalculationCache {
    fn new() -> Self {
        CalculationCache {
            cache: HashMap::new(),
            max_size: 10000, // Cache up to 10k calculations
        }
    }

    fn get(&self, key: &str) -> Option<f64> {
        self.cache.get(key).copied()
    }

    fn insert(&mut self, key: String, value: f64) {
        if self.cache.len() >= self.max_size {
            // Simple cache eviction - clear half
            let keys_to_remove: Vec<String> = self.cache.keys()
                .take(self.max_size / 2)
                .cloned()
                .collect();
            for key in keys_to_remove {
                self.cache.remove(&key);
            }
        }
        self.cache.insert(key, value);
    }

    fn clear(&mut self) {
        self.cache.clear();
    }

    fn size(&self) -> usize {
        self.cache.len()
    }
}

/// Model statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelStatistics {
    pub table_count: usize,
    pub relationship_count: usize,
    pub measure_count: usize,
    pub total_rows: usize,
    pub cache_size: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = DataModelEngine::new();
        let stats = engine.get_statistics();
        assert_eq!(stats.table_count, 0);
    }

    #[test]
    fn test_dax_validation() {
        let engine = DataModelEngine::new();
        
        assert!(engine.validate_dax_expression("SUM(Sales[Amount])").is_ok());
        assert!(engine.validate_dax_expression("SUM(Sales[Amount)").is_err()); // Unbalanced
        assert!(engine.validate_dax_expression("").is_err()); // Empty
    }
}
