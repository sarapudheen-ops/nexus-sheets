use crate::data_connectivity::data_source::{DataFrame, CellValue};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Transformation pipeline for data processing
pub struct TransformPipeline {
    steps: Vec<TransformStep>,
}

impl TransformPipeline {
    pub fn new(steps: Vec<TransformStep>) -> Self {
        TransformPipeline { steps }
    }

    /// Execute all transformation steps in sequence
    pub fn execute(&self, mut data: DataFrame) -> Result<DataFrame, String> {
        for (index, step) in self.steps.iter().enumerate() {
            data = step.apply(data).map_err(|e| {
                format!("Transform step {} failed: {}", index + 1, e)
            })?;
        }
        Ok(data)
    }

    pub fn add_step(&mut self, step: TransformStep) {
        self.steps.push(step);
    }

    pub fn get_steps(&self) -> &[TransformStep] {
        &self.steps
    }
}

/// Individual transformation step
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TransformStep {
    // Data Cleaning
    RemoveDuplicates {
        columns: Vec<String>,
    },
    FillMissing {
        strategy: FillStrategy,
        column: Option<String>,
    },
    ReplaceValues {
        from: String,
        to: String,
        column: Option<String>,
    },
    TrimWhitespace {
        columns: Vec<String>,
    },
    RemoveEmptyRows,
    
    // Data Shaping
    FilterRows {
        condition: FilterCondition,
    },
    SelectColumns {
        columns: Vec<String>,
    },
    RenameColumns {
        mapping: HashMap<String, String>,
    },
    ReorderColumns {
        order: Vec<String>,
    },
    SplitColumn {
        column: String,
        delimiter: String,
        new_columns: Vec<String>,
    },
    MergeColumns {
        columns: Vec<String>,
        separator: String,
        new_column: String,
    },
    
    // Data Transformation
    ConvertType {
        column: String,
        to_type: DataType,
    },
    ApplyFunction {
        column: String,
        function: String, // JavaScript function as string
        new_column: String,
    },
    
    // Data Aggregation
    GroupBy {
        columns: Vec<String>,
        aggregations: Vec<Aggregation>,
    },
    
    // Sorting
    Sort {
        column: String,
        ascending: bool,
    },
}

impl TransformStep {
    pub fn apply(&self, data: DataFrame) -> Result<DataFrame, String> {
        match self {
            TransformStep::RemoveDuplicates { columns } => {
                self.apply_remove_duplicates(data, columns)
            }
            TransformStep::FillMissing { strategy, column } => {
                self.apply_fill_missing(data, strategy, column.as_deref())
            }
            TransformStep::ReplaceValues { from, to, column } => {
                self.apply_replace_values(data, from, to, column.as_deref())
            }
            TransformStep::TrimWhitespace { columns } => {
                self.apply_trim_whitespace(data, columns)
            }
            TransformStep::RemoveEmptyRows => {
                self.apply_remove_empty_rows(data)
            }
            TransformStep::FilterRows { condition } => {
                self.apply_filter_rows(data, condition)
            }
            TransformStep::SelectColumns { columns } => {
                data.select(&columns.iter().map(|s| s.as_str()).collect::<Vec<_>>())
            }
            TransformStep::RenameColumns { mapping } => {
                self.apply_rename_columns(data, mapping)
            }
            TransformStep::Sort { column, ascending } => {
                let mut df = data;
                df.sort_by(column, *ascending)?;
                Ok(df)
            }
            _ => {
                // TODO: Implement remaining transformations
                Ok(data)
            }
        }
    }

    fn apply_remove_duplicates(&self, data: DataFrame, columns: &[String]) -> Result<DataFrame, String> {
        let mut seen = std::collections::HashSet::new();
        let mut unique_rows = Vec::new();

        // Get column indices
        let col_indices: Result<Vec<usize>, String> = columns.iter()
            .map(|col| {
                data.columns.iter()
                    .position(|c| c == col)
                    .ok_or_else(|| format!("Column '{}' not found", col))
            })
            .collect();
        let col_indices = col_indices?;

        for row in &data.rows {
            // Create key from specified columns
            let key: Vec<String> = col_indices.iter()
                .map(|&i| row[i].as_string())
                .collect();
            
            if seen.insert(key) {
                unique_rows.push(row.clone());
            }
        }

        Ok(DataFrame {
            columns: data.columns,
            rows: unique_rows,
            metadata: data.metadata,
        })
    }

    fn apply_fill_missing(&self, data: DataFrame, strategy: &FillStrategy, column: Option<&str>) -> Result<DataFrame, String> {
        let mut df = data;
        
        let columns_to_process: Vec<usize> = if let Some(col_name) = column {
            vec![df.columns.iter().position(|c| c == col_name)
                .ok_or_else(|| format!("Column '{}' not found", col_name))?]
        } else {
            (0..df.columns.len()).collect()
        };

        for col_idx in columns_to_process {
            match strategy {
                FillStrategy::Forward => {
                    let mut last_value = CellValue::Null;
                    for row in &mut df.rows {
                        if row[col_idx].is_null() {
                            row[col_idx] = last_value.clone();
                        } else {
                            last_value = row[col_idx].clone();
                        }
                    }
                }
                FillStrategy::Constant(value) => {
                    for row in &mut df.rows {
                        if row[col_idx].is_null() {
                            row[col_idx] = CellValue::String(value.clone());
                        }
                    }
                }
                FillStrategy::Mean => {
                    // Calculate mean for numeric columns
                    let values: Vec<f64> = df.rows.iter()
                        .filter_map(|row| row[col_idx].as_f64())
                        .collect();
                    
                    if !values.is_empty() {
                        let mean = values.iter().sum::<f64>() / values.len() as f64;
                        for row in &mut df.rows {
                            if row[col_idx].is_null() {
                                row[col_idx] = CellValue::Float(mean);
                            }
                        }
                    }
                }
                _ => {} // Other strategies not implemented yet
            }
        }

        Ok(df)
    }

    fn apply_replace_values(&self, data: DataFrame, from: &str, to: &str, column: Option<&str>) -> Result<DataFrame, String> {
        let mut df = data;
        
        let columns_to_process: Vec<usize> = if let Some(col_name) = column {
            vec![df.columns.iter().position(|c| c == col_name)
                .ok_or_else(|| format!("Column '{}' not found", col_name))?]
        } else {
            (0..df.columns.len()).collect()
        };

        for col_idx in columns_to_process {
            for row in &mut df.rows {
                if row[col_idx].as_string() == from {
                    row[col_idx] = CellValue::String(to.to_string());
                }
            }
        }

        Ok(df)
    }

    fn apply_trim_whitespace(&self, data: DataFrame, columns: &[String]) -> Result<DataFrame, String> {
        let mut df = data;
        
        let col_indices: Result<Vec<usize>, String> = columns.iter()
            .map(|col| {
                df.columns.iter()
                    .position(|c| c == col)
                    .ok_or_else(|| format!("Column '{}' not found", col))
            })
            .collect();
        let col_indices = col_indices?;

        for col_idx in col_indices {
            for row in &mut df.rows {
                if let CellValue::String(s) = &row[col_idx] {
                    row[col_idx] = CellValue::String(s.trim().to_string());
                }
            }
        }

        Ok(df)
    }

    fn apply_remove_empty_rows(&self, data: DataFrame) -> Result<DataFrame, String> {
        let non_empty_rows: Vec<Vec<CellValue>> = data.rows.iter()
            .filter(|row| !row.iter().all(|cell| cell.is_null() || cell.as_string().is_empty()))
            .cloned()
            .collect();

        Ok(DataFrame {
            columns: data.columns,
            rows: non_empty_rows,
            metadata: data.metadata,
        })
    }

    fn apply_filter_rows(&self, data: DataFrame, condition: &FilterCondition) -> Result<DataFrame, String> {
        let col_idx = data.columns.iter()
            .position(|c| c == &condition.column)
            .ok_or_else(|| format!("Column '{}' not found", condition.column))?;

        let filtered_rows: Vec<Vec<CellValue>> = data.rows.iter()
            .filter(|row| {
                let cell = &row[col_idx];
                match &condition.operator {
                    FilterOperator::Equals => cell.as_string() == condition.value,
                    FilterOperator::NotEquals => cell.as_string() != condition.value,
                    FilterOperator::Contains => cell.as_string().contains(&condition.value),
                    FilterOperator::GreaterThan => {
                        if let (Some(a), Ok(b)) = (cell.as_f64(), condition.value.parse::<f64>()) {
                            a > b
                        } else {
                            false
                        }
                    }
                    FilterOperator::LessThan => {
                        if let (Some(a), Ok(b)) = (cell.as_f64(), condition.value.parse::<f64>()) {
                            a < b
                        } else {
                            false
                        }
                    }
                }
            })
            .cloned()
            .collect();

        Ok(DataFrame {
            columns: data.columns,
            rows: filtered_rows,
            metadata: data.metadata,
        })
    }

    fn apply_rename_columns(&self, data: DataFrame, mapping: &HashMap<String, String>) -> Result<DataFrame, String> {
        let new_columns: Vec<String> = data.columns.iter()
            .map(|col| mapping.get(col).cloned().unwrap_or_else(|| col.clone()))
            .collect();

        Ok(DataFrame {
            columns: new_columns,
            rows: data.rows,
            metadata: data.metadata,
        })
    }
}

/// Fill strategy for missing values
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FillStrategy {
    Forward,              // Forward fill
    Backward,             // Backward fill
    Constant(String),     // Fill with constant value
    Mean,                 // Fill with mean (numeric only)
    Median,               // Fill with median (numeric only)
    Mode,                 // Fill with mode (most common value)
}

/// Filter condition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterCondition {
    pub column: String,
    pub operator: FilterOperator,
    pub value: String,
}

/// Filter operators
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FilterOperator {
    Equals,
    NotEquals,
    Contains,
    GreaterThan,
    LessThan,
}

/// Data types for conversion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DataType {
    String,
    Integer,
    Float,
    Boolean,
    DateTime,
}

/// Aggregation function
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aggregation {
    pub column: String,
    pub function: AggregateFunction,
    pub output_name: String,
}

/// Aggregate functions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AggregateFunction {
    Sum,
    Average,
    Count,
    Min,
    Max,
    First,
    Last,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_duplicates() {
        let df = DataFrame::with_rows(
            vec!["name".to_string(), "age".to_string()],
            vec![
                vec![CellValue::String("Alice".to_string()), CellValue::Integer(30)],
                vec![CellValue::String("Bob".to_string()), CellValue::Integer(25)],
                vec![CellValue::String("Alice".to_string()), CellValue::Integer(30)],
            ],
        );

        let step = TransformStep::RemoveDuplicates {
            columns: vec!["name".to_string(), "age".to_string()],
        };

        let result = step.apply(df).unwrap();
        assert_eq!(result.row_count(), 2);
    }

    #[test]
    fn test_filter_rows() {
        let df = DataFrame::with_rows(
            vec!["name".to_string(), "age".to_string()],
            vec![
                vec![CellValue::String("Alice".to_string()), CellValue::Integer(30)],
                vec![CellValue::String("Bob".to_string()), CellValue::Integer(25)],
                vec![CellValue::String("Charlie".to_string()), CellValue::Integer(35)],
            ],
        );

        let step = TransformStep::FilterRows {
            condition: FilterCondition {
                column: "age".to_string(),
                operator: FilterOperator::GreaterThan,
                value: "28".to_string(),
            },
        };

        let result = step.apply(df).unwrap();
        assert_eq!(result.row_count(), 2);
    }

    #[test]
    fn test_pipeline() {
        let df = DataFrame::with_rows(
            vec!["name".to_string(), "value".to_string()],
            vec![
                vec![CellValue::String("Alice".to_string()), CellValue::Integer(100)],
                vec![CellValue::String("Bob".to_string()), CellValue::Integer(50)],
            ],
        );

        let mut pipeline = TransformPipeline::new(vec![]);
        pipeline.add_step(TransformStep::Sort {
            column: "value".to_string(),
            ascending: false,
        });

        let result = pipeline.execute(df).unwrap();
        assert_eq!(result.row_count(), 2);
    }
}
