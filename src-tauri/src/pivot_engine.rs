use crate::data::*;
use std::collections::{HashMap, BTreeMap};
use serde::{Deserialize, Serialize};

/// Pivot table calculation engine
pub struct PivotEngine;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotCalculationResult {
    pub headers: Vec<String>,
    pub data: Vec<Vec<String>>,
    pub row_totals: Vec<String>,
    pub column_totals: Vec<String>,
    pub grand_total: String,
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
struct PivotData {
    rows: Vec<String>,
    columns: Vec<String>, 
    values: Vec<f64>,
    source_data: Vec<HashMap<String, String>>,
}

impl PivotEngine {
    /// Calculate pivot table from source data
    pub fn calculate_pivot_table(
        sheet: &Sheet,
        pivot_table: &PivotTable,
    ) -> Result<PivotCalculationResult, String> {
        // Parse source range and extract data
        let source_data = Self::extract_source_data(sheet, &pivot_table.source_range)?;
        
        if source_data.is_empty() {
            return Ok(PivotCalculationResult {
                headers: vec![],
                data: vec![],
                row_totals: vec![],
                column_totals: vec![],
                grand_total: "0".to_string(),
                success: true,
                error: None,
            });
        }

        // Build pivot data structure
        let pivot_data = Self::build_pivot_data(&source_data, pivot_table)?;
        
        // Calculate aggregations
        let result = Self::calculate_aggregations(&pivot_data, pivot_table)?;
        
        Ok(result)
    }
    
    /// Extract source data from sheet range
    fn extract_source_data(
        sheet: &Sheet,
        range: &str,
    ) -> Result<Vec<HashMap<String, String>>, String> {
        // Parse range (e.g., "A1:D100")
        let (start_row, start_col, end_row, end_col) = Self::parse_range(range)?;
        
        // Extract headers from first row
        let mut headers = Vec::new();
        for col in start_col..=end_col {
            let header = sheet.get_cell_display_value(start_row, col);
            headers.push(if header.is_empty() {
                format!("Column{}", col + 1)
            } else {
                header
            });
        }
        
        // Extract data rows
        let mut data = Vec::new();
        for row in (start_row + 1)..=end_row {
            let mut row_data = HashMap::new();
            let mut has_data = false;
            
            for (col_idx, col) in (start_col..=end_col).enumerate() {
                let value = sheet.get_cell_display_value(row, col);
                if !value.is_empty() {
                    has_data = true;
                }
                row_data.insert(headers[col_idx].clone(), value);
            }
            
            if has_data {
                data.push(row_data);
            }
        }
        
        Ok(data)
    }
    
    /// Parse range string into coordinates
    fn parse_range(range: &str) -> Result<(usize, usize, usize, usize), String> {
        // Remove sheet reference if present (e.g., "Sheet1!A1:D100" -> "A1:D100")
        let range = if let Some(pos) = range.find('!') {
            &range[pos + 1..]
        } else {
            range
        };
        
        let parts: Vec<&str> = range.split(':').collect();
        if parts.len() != 2 {
            return Err("Invalid range format".to_string());
        }
        
        let (start_col, start_row) = Self::parse_cell_ref(parts[0])?;
        let (end_col, end_row) = Self::parse_cell_ref(parts[1])?;
        
        Ok((start_row, start_col, end_row, end_col))
    }
    
    /// Parse cell reference (e.g., "A1" -> (0, 0))
    fn parse_cell_ref(cell_ref: &str) -> Result<(usize, usize), String> {
        let mut col = 0;
        let mut row_str = String::new();
        
        for ch in cell_ref.chars() {
            if ch.is_ascii_alphabetic() {
                col = col * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1);
            } else if ch.is_ascii_digit() {
                row_str.push(ch);
            } else {
                return Err(format!("Invalid cell reference: {}", cell_ref));
            }
        }
        
        if col == 0 || row_str.is_empty() {
            return Err(format!("Invalid cell reference: {}", cell_ref));
        }
        
        let row = row_str.parse::<usize>()
            .map_err(|_| format!("Invalid row number: {}", row_str))?;
        
        Ok((col - 1, row - 1)) // Convert to 0-based indexing
    }
    
    /// Build pivot data structure from source data
    fn build_pivot_data(
        source_data: &[HashMap<String, String>],
        pivot_table: &PivotTable,
    ) -> Result<PivotData, String> {
        let mut rows = Vec::new();
        let mut columns = Vec::new();
        let mut values = Vec::new();
        
        for row_data in source_data {
            // Build row key from row fields
            let row_key = pivot_table.row_fields.iter()
                .map(|field| row_data.get(&field.name).unwrap_or(&String::new()).clone())
                .collect::<Vec<_>>()
                .join(" | ");
            
            // Build column key from column fields
            let col_key = pivot_table.column_fields.iter()
                .map(|field| row_data.get(&field.name).unwrap_or(&String::new()).clone())
                .collect::<Vec<_>>()
                .join(" | ");
            
            // Extract values
            for value_field in &pivot_table.value_fields {
                if let Some(value_str) = row_data.get(&value_field.source_column) {
                    let value = value_str.parse::<f64>().unwrap_or(0.0);
                    
                    rows.push(row_key.clone());
                    columns.push(col_key.clone());
                    values.push(value);
                }
            }
        }
        
        Ok(PivotData {
            rows,
            columns,
            values,
            source_data: source_data.to_vec(),
        })
    }
    
    /// Calculate aggregations for pivot table
    fn calculate_aggregations(
        pivot_data: &PivotData,
        pivot_table: &PivotTable,
    ) -> Result<PivotCalculationResult, String> {
        // Group data by row and column keys
        let mut grouped_data: HashMap<(String, String), Vec<f64>> = HashMap::new();
        
        for ((row, col), value) in pivot_data.rows.iter()
            .zip(pivot_data.columns.iter())
            .zip(pivot_data.values.iter()) {
            grouped_data.entry((row.clone(), col.clone()))
                .or_insert_with(Vec::new)
                .push(*value);
        }
        
        // Get unique row and column keys
        let mut unique_rows: Vec<String> = pivot_data.rows.iter().cloned().collect();
        unique_rows.sort();
        unique_rows.dedup();
        
        let mut unique_cols: Vec<String> = pivot_data.columns.iter().cloned().collect();
        unique_cols.sort();
        unique_cols.dedup();
        
        // Build headers
        let mut headers = vec!["".to_string()]; // Top-left corner
        headers.extend(unique_cols.clone());
        headers.push("Total".to_string());
        
        // Build data matrix
        let mut data_matrix = Vec::new();
        let mut row_totals = Vec::new();
        
        for row_key in &unique_rows {
            let mut row_data = vec![row_key.clone()]; // Row label
            let mut row_total = 0.0;
            
            for col_key in &unique_cols {
                if let Some(values) = grouped_data.get(&(row_key.clone(), col_key.clone())) {
                    let aggregated = Self::aggregate_values(values, &pivot_table.value_fields[0].aggregation_type);
                    row_data.push(Self::format_number(aggregated));
                    row_total += aggregated;
                } else {
                    row_data.push("".to_string());
                }
            }
            
            row_data.push(Self::format_number(row_total));
            row_totals.push(Self::format_number(row_total));
            data_matrix.push(row_data);
        }
        
        // Calculate column totals
        let mut column_totals = vec!["Total".to_string()]; // Row label for totals
        let mut grand_total = 0.0;
        
        for col_key in &unique_cols {
            let mut col_total = 0.0;
            for row_key in &unique_rows {
                if let Some(values) = grouped_data.get(&(row_key.clone(), col_key.clone())) {
                    col_total += Self::aggregate_values(values, &pivot_table.value_fields[0].aggregation_type);
                }
            }
            column_totals.push(Self::format_number(col_total));
            grand_total += col_total;
        }
        column_totals.push(Self::format_number(grand_total));
        
        Ok(PivotCalculationResult {
            headers,
            data: data_matrix,
            row_totals,
            column_totals,
            grand_total: Self::format_number(grand_total),
            success: true,
            error: None,
        })
    }
    
    /// Aggregate values based on aggregation type
    fn aggregate_values(values: &[f64], aggregation_type: &AggregationType) -> f64 {
        if values.is_empty() {
            return 0.0;
        }
        
        match aggregation_type {
            AggregationType::Sum => values.iter().sum(),
            AggregationType::Count => values.len() as f64,
            AggregationType::Average => values.iter().sum::<f64>() / values.len() as f64,
            AggregationType::Min => values.iter().fold(f64::INFINITY, |a, &b| a.min(b)),
            AggregationType::Max => values.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b)),
            AggregationType::StdDev => {
                let mean = values.iter().sum::<f64>() / values.len() as f64;
                let variance = values.iter()
                    .map(|x| (x - mean).powi(2))
                    .sum::<f64>() / values.len() as f64;
                variance.sqrt()
            }
            AggregationType::Var => {
                let mean = values.iter().sum::<f64>() / values.len() as f64;
                values.iter()
                    .map(|x| (x - mean).powi(2))
                    .sum::<f64>() / values.len() as f64
            }
            AggregationType::CountNumbers => {
                values.iter().filter(|&&x| !x.is_nan()).count() as f64
            }
            AggregationType::RunningTotal => values.iter().sum(), // Simplified
        }
    }
    
    /// Format number for display
    fn format_number(value: f64) -> String {
        if value.fract() == 0.0 && value.abs() < 1e15 {
            format!("{}", value as i64)
        } else {
            format!("{:.2}", value)
        }
    }
    
    /// Refresh pivot table calculations
    pub fn refresh_pivot_table(
        sheet: &Sheet,
        pivot_table: &mut PivotTable,
    ) -> Result<(), String> {
        let result = Self::calculate_pivot_table(sheet, pivot_table)?;
        
        // Update cached data
        pivot_table.calculated_data = result.data;
        
        Ok(())
    }
    
    /// Get pivot table summary statistics
    pub fn get_pivot_summary(
        sheet: &Sheet,
        pivot_table: &PivotTable,
    ) -> Result<HashMap<String, f64>, String> {
        let source_data = Self::extract_source_data(sheet, &pivot_table.source_range)?;
        let mut summary = HashMap::new();
        
        // Calculate basic statistics
        summary.insert("total_rows".to_string(), source_data.len() as f64);
        summary.insert("total_fields".to_string(), pivot_table.row_fields.len() as f64 + pivot_table.column_fields.len() as f64);
        summary.insert("value_fields".to_string(), pivot_table.value_fields.len() as f64);
        
        // Calculate data coverage
        let mut non_empty_cells = 0;
        let mut total_cells = 0;
        
        for row_data in &source_data {
            for value in row_data.values() {
                total_cells += 1;
                if !value.is_empty() {
                    non_empty_cells += 1;
                }
            }
        }
        
        if total_cells > 0 {
            summary.insert("data_coverage".to_string(), non_empty_cells as f64 / total_cells as f64);
        }
        
        Ok(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_cell_ref() {
        assert_eq!(PivotEngine::parse_cell_ref("A1").unwrap(), (0, 0));
        assert_eq!(PivotEngine::parse_cell_ref("B2").unwrap(), (1, 1));
        assert_eq!(PivotEngine::parse_cell_ref("Z26").unwrap(), (25, 25));
        assert_eq!(PivotEngine::parse_cell_ref("AA1").unwrap(), (26, 0));
    }
    
    #[test]
    fn test_parse_range() {
        assert_eq!(
            PivotEngine::parse_range("A1:B2").unwrap(),
            (0, 0, 1, 1)
        );
        assert_eq!(
            PivotEngine::parse_range("Sheet1!A1:D10").unwrap(),
            (0, 0, 9, 3)
        );
    }
    
    #[test]
    fn test_aggregate_values() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        
        assert_eq!(PivotEngine::aggregate_values(&values, &AggregationType::Sum), 15.0);
        assert_eq!(PivotEngine::aggregate_values(&values, &AggregationType::Count), 5.0);
        assert_eq!(PivotEngine::aggregate_values(&values, &AggregationType::Average), 3.0);
        assert_eq!(PivotEngine::aggregate_values(&values, &AggregationType::Min), 1.0);
        assert_eq!(PivotEngine::aggregate_values(&values, &AggregationType::Max), 5.0);
    }
}
