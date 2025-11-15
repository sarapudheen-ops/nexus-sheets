use serde::{Deserialize, Serialize};

/// Calculated measure (DAX expression)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Measure {
    pub name: String,
    pub expression: String, // DAX expression
    pub format: Option<String>,
    pub description: Option<String>,
    pub folder: Option<String>, // Display folder for organization
    pub is_hidden: bool,
}

impl Measure {
    pub fn new(name: String, expression: String) -> Self {
        Measure {
            name,
            expression,
            format: None,
            description: None,
            folder: None,
            is_hidden: false,
        }
    }

    pub fn with_format(mut self, format: String) -> Self {
        self.format = Some(format);
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn with_folder(mut self, folder: String) -> Self {
        self.folder = Some(folder);
        self
    }
}

/// Calculated column (computed from other columns)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculatedColumn {
    pub name: String,
    pub table: String,
    pub expression: String,
    pub data_type: ColumnType,
    pub format: Option<String>,
}

impl CalculatedColumn {
    pub fn new(name: String, table: String, expression: String) -> Self {
        CalculatedColumn {
            name,
            table,
            expression,
            data_type: ColumnType::Auto,
            format: None,
        }
    }
}

/// Column type for calculated columns
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ColumnType {
    Auto,
    Integer,
    Float,
    String,
    Boolean,
    DateTime,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_measure_creation() {
        let measure = Measure::new(
            "Total Sales".to_string(),
            "SUM(Sales[Amount])".to_string(),
        )
        .with_format("$#,##0.00".to_string())
        .with_description("Sum of all sales amounts".to_string())
        .with_folder("Sales Metrics".to_string());
        
        assert_eq!(measure.name, "Total Sales");
        assert!(measure.format.is_some());
        assert!(measure.description.is_some());
    }
}
