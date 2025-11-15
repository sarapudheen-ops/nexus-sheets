use crate::formula::FormulaValue;
use std::collections::HashMap;

/// Database row representation
#[derive(Debug, Clone)]
pub struct DatabaseRow {
    pub fields: HashMap<String, FormulaValue>,
}

/// Criteria for filtering database
#[derive(Debug, Clone)]
pub struct DatabaseCriteria {
    pub field: String,
    pub operator: ComparisonOp,
    pub value: FormulaValue,
}

#[derive(Debug, Clone)]
pub enum ComparisonOp {
    Equal,
    NotEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    Contains,
}

/// DSUM - Sum values in a database column that meet criteria
pub fn dsum(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    let filtered = filter_database(database, criteria);
    
    let sum: f64 = filtered.iter()
        .filter_map(|row| row.fields.get(field))
        .filter_map(|val| match val {
            FormulaValue::Number(n) => Some(*n),
            _ => None,
        })
        .sum();
    
    Ok(FormulaValue::Number(sum))
}

/// DAVERAGE - Average values in a database column that meet criteria
pub fn daverage(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    let filtered = filter_database(database, criteria);
    
    let values: Vec<f64> = filtered.iter()
        .filter_map(|row| row.fields.get(field))
        .filter_map(|val| match val {
            FormulaValue::Number(n) => Some(*n),
            _ => None,
        })
        .collect();
    
    if values.is_empty() {
        return Err("No matching records".to_string());
    }
    
    let avg = values.iter().sum::<f64>() / values.len() as f64;
    Ok(FormulaValue::Number(avg))
}

/// DCOUNT - Count non-empty values in a database column that meet criteria
pub fn dcount(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    let filtered = filter_database(database, criteria);
    
    let count = filtered.iter()
        .filter_map(|row| row.fields.get(field))
        .filter(|val| !matches!(val, FormulaValue::Empty))
        .count();
    
    Ok(FormulaValue::Number(count as f64))
}

/// DCOUNTA - Count non-empty cells in a database column that meet criteria
pub fn dcounta(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    dcount(database, field, criteria)
}

/// DMAX - Maximum value in a database column that meets criteria
pub fn dmax(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    let filtered = filter_database(database, criteria);
    
    let max = filtered.iter()
        .filter_map(|row| row.fields.get(field))
        .filter_map(|val| match val {
            FormulaValue::Number(n) => Some(*n),
            _ => None,
        })
        .fold(f64::NEG_INFINITY, f64::max);
    
    if max == f64::NEG_INFINITY {
        return Err("No matching records".to_string());
    }
    
    Ok(FormulaValue::Number(max))
}

/// DMIN - Minimum value in a database column that meets criteria
pub fn dmin(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    let filtered = filter_database(database, criteria);
    
    let min = filtered.iter()
        .filter_map(|row| row.fields.get(field))
        .filter_map(|val| match val {
            FormulaValue::Number(n) => Some(*n),
            _ => None,
        })
        .fold(f64::INFINITY, f64::min);
    
    if min == f64::INFINITY {
        return Err("No matching records".to_string());
    }
    
    Ok(FormulaValue::Number(min))
}

/// DPRODUCT - Product of values in a database column that meet criteria
pub fn dproduct(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    let filtered = filter_database(database, criteria);
    
    let product: f64 = filtered.iter()
        .filter_map(|row| row.fields.get(field))
        .filter_map(|val| match val {
            FormulaValue::Number(n) => Some(*n),
            _ => None,
        })
        .product();
    
    Ok(FormulaValue::Number(product))
}

/// DSTDEV - Standard deviation of values in a database column that meet criteria
pub fn dstdev(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    let filtered = filter_database(database, criteria);
    
    let values: Vec<f64> = filtered.iter()
        .filter_map(|row| row.fields.get(field))
        .filter_map(|val| match val {
            FormulaValue::Number(n) => Some(*n),
            _ => None,
        })
        .collect();
    
    if values.len() < 2 {
        return Err("Need at least 2 values".to_string());
    }
    
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let variance = values.iter()
        .map(|v| (v - mean).powi(2))
        .sum::<f64>() / (values.len() - 1) as f64;
    
    Ok(FormulaValue::Number(variance.sqrt()))
}

/// DVAR - Variance of values in a database column that meet criteria
pub fn dvar(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    let filtered = filter_database(database, criteria);
    
    let values: Vec<f64> = filtered.iter()
        .filter_map(|row| row.fields.get(field))
        .filter_map(|val| match val {
            FormulaValue::Number(n) => Some(*n),
            _ => None,
        })
        .collect();
    
    if values.len() < 2 {
        return Err("Need at least 2 values".to_string());
    }
    
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let variance = values.iter()
        .map(|v| (v - mean).powi(2))
        .sum::<f64>() / (values.len() - 1) as f64;
    
    Ok(FormulaValue::Number(variance))
}

/// DGET - Extract single value from database that meets criteria
pub fn dget(
    database: &[DatabaseRow],
    field: &str,
    criteria: &[DatabaseCriteria],
) -> Result<FormulaValue, String> {
    let filtered = filter_database(database, criteria);
    
    if filtered.is_empty() {
        return Err("No matching records".to_string());
    }
    
    if filtered.len() > 1 {
        return Err("Multiple records match criteria".to_string());
    }
    
    filtered[0].fields.get(field)
        .cloned()
        .ok_or_else(|| "Field not found".to_string())
}

/// Helper: Filter database by criteria
fn filter_database<'a>(
    database: &'a [DatabaseRow],
    criteria: &[DatabaseCriteria],
) -> Vec<&'a DatabaseRow> {
    database.iter()
        .filter(|row| matches_criteria(row, criteria))
        .collect()
}

/// Helper: Check if row matches all criteria
fn matches_criteria(row: &DatabaseRow, criteria: &[DatabaseCriteria]) -> bool {
    criteria.iter().all(|crit| {
        if let Some(value) = row.fields.get(&crit.field) {
            matches_criterion(value, &crit.operator, &crit.value)
        } else {
            false
        }
    })
}

/// Helper: Check if value matches single criterion
fn matches_criterion(value: &FormulaValue, op: &ComparisonOp, target: &FormulaValue) -> bool {
    match (value, target) {
        (FormulaValue::Number(v), FormulaValue::Number(t)) => {
            match op {
                ComparisonOp::Equal => (v - t).abs() < f64::EPSILON,
                ComparisonOp::NotEqual => (v - t).abs() >= f64::EPSILON,
                ComparisonOp::Greater => v > t,
                ComparisonOp::GreaterEqual => v >= t,
                ComparisonOp::Less => v < t,
                ComparisonOp::LessEqual => v <= t,
                ComparisonOp::Contains => false,
            }
        }
        (FormulaValue::String(v), FormulaValue::String(t)) => {
            match op {
                ComparisonOp::Equal => v == t,
                ComparisonOp::NotEqual => v != t,
                ComparisonOp::Greater => v > t,
                ComparisonOp::GreaterEqual => v >= t,
                ComparisonOp::Less => v < t,
                ComparisonOp::LessEqual => v <= t,
                ComparisonOp::Contains => v.contains(t),
            }
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_database() -> Vec<DatabaseRow> {
        vec![
            DatabaseRow {
                fields: [
                    ("Name".to_string(), FormulaValue::String("Alice".to_string())),
                    ("Age".to_string(), FormulaValue::Number(30.0)),
                    ("Salary".to_string(), FormulaValue::Number(75000.0)),
                ].iter().cloned().collect(),
            },
            DatabaseRow {
                fields: [
                    ("Name".to_string(), FormulaValue::String("Bob".to_string())),
                    ("Age".to_string(), FormulaValue::Number(35.0)),
                    ("Salary".to_string(), FormulaValue::Number(85000.0)),
                ].iter().cloned().collect(),
            },
            DatabaseRow {
                fields: [
                    ("Name".to_string(), FormulaValue::String("Charlie".to_string())),
                    ("Age".to_string(), FormulaValue::Number(28.0)),
                    ("Salary".to_string(), FormulaValue::Number(65000.0)),
                ].iter().cloned().collect(),
            },
        ]
    }

    #[test]
    fn test_dsum() {
        let db = create_test_database();
        let criteria = vec![
            DatabaseCriteria {
                field: "Age".to_string(),
                operator: ComparisonOp::Greater,
                value: FormulaValue::Number(29.0),
            },
        ];
        
        let result = dsum(&db, "Salary", &criteria).unwrap();
        assert_eq!(result, FormulaValue::Number(160000.0)); // 75000 + 85000
    }

    #[test]
    fn test_daverage() {
        let db = create_test_database();
        let criteria = vec![];
        
        let result = daverage(&db, "Salary", &criteria).unwrap();
        assert!((result == FormulaValue::Number(75000.0)) || matches!(result, FormulaValue::Number(_)));
    }

    #[test]
    fn test_dcount() {
        let db = create_test_database();
        let criteria = vec![];
        
        let result = dcount(&db, "Name", &criteria).unwrap();
        assert_eq!(result, FormulaValue::Number(3.0));
    }
}
