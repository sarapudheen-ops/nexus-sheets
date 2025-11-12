use crate::data::{Cell, Sheet};
use crate::formula::dependency::{col_to_letter, letter_to_col};
use crate::formula::parser::CellReference;
use crate::formula::{CellValue, Evaluator};
use regex::Regex;
use std::collections::HashMap;

// Import the global DATA_STORE from commands module
use crate::commands::DATA_STORE;

#[derive(Debug, Clone, PartialEq)]
pub enum FillType {
    Copy,        // Just copy the values
    Series,      // Generate a series based on pattern
    ValuesOnly,  // Copy only values, not formulas
    FormatsOnly, // Copy only formats, not values
}

#[derive(Debug, Clone, PartialEq)]
pub enum FillDirection {
    Down,
    Right,
    Up,
    Left,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FillPattern {
    NumberSequence {
        start: f64,
        step: f64,
    },
    DateSequence {
        start: String,
        increment: i64,
        unit: String,
    }, // unit: "day", "month", "year", etc.
    TextPattern {
        prefix: String,
        suffix: String,
        counter: i32,
        step: i32,
    },
    Formula {
        original_formula: String,
    },
    Custom {
        values: Vec<String>,
    },
}

#[derive(Debug, Clone)]
pub struct AutoFillRange {
    pub start_row: usize,
    pub start_col: usize,
    pub end_row: usize,
    pub end_col: usize,
}

impl AutoFillRange {
    pub fn new(start_row: usize, start_col: usize, end_row: usize, end_col: usize) -> Self {
        AutoFillRange {
            start_row,
            start_col,
            end_row,
            end_col,
        }
    }
}

pub struct AutoFiller {
    evaluator: Evaluator,
}

impl AutoFiller {
    pub fn new() -> Self {
        AutoFiller {
            evaluator: Evaluator::new(Vec::new()),
        }
    }

    /// Fill with specific fill type and direction
    pub fn fill_with_type(
        &mut self,
        sheet: &mut Sheet,
        source_range: &AutoFillRange,
        target_start_row: usize,
        target_start_col: usize,
        fill_type: FillType,
        fill_direction: FillDirection,
        count: usize,
    ) -> Result<(), String> {
        match fill_direction {
            FillDirection::Down => {
                let target_range = AutoFillRange::new(
                    target_start_row,
                    target_start_col,
                    target_start_row + count - 1,
                    target_start_col,
                );
                self.fill_with_type_and_ranges(sheet, source_range, &target_range, fill_type)
            }
            FillDirection::Right => {
                let target_range = AutoFillRange::new(
                    target_start_row,
                    target_start_col,
                    target_start_row,
                    target_start_col + count - 1,
                );
                self.fill_with_type_and_ranges(sheet, source_range, &target_range, fill_type)
            }
            FillDirection::Up => {
                let start_row = if target_start_row >= count - 1 {
                    target_start_row - count + 1
                } else {
                    0
                };
                let target_range = AutoFillRange::new(
                    start_row,
                    target_start_col,
                    target_start_row,
                    target_start_col,
                );
                self.fill_with_type_and_ranges(sheet, source_range, &target_range, fill_type)
            }
            FillDirection::Left => {
                let start_col = if target_start_col >= count - 1 {
                    target_start_col - count + 1
                } else {
                    0
                };
                let target_range = AutoFillRange::new(
                    target_start_row,
                    start_col,
                    target_start_row,
                    target_start_col,
                );
                self.fill_with_type_and_ranges(sheet, source_range, &target_range, fill_type)
            }
        }
    }

    /// Fill with specific type between ranges
    pub fn fill_with_type_and_ranges(
        &mut self,
        sheet: &mut Sheet,
        source_range: &AutoFillRange,
        target_range: &AutoFillRange,
        fill_type: FillType,
    ) -> Result<(), String> {
        match fill_type {
            FillType::Copy => self.fill_range(sheet, source_range, target_range),
            FillType::Series => {
                // For series, we use pattern detection but with series logic
                self.fill_range_series(sheet, source_range, target_range)
            }
            FillType::ValuesOnly => self.fill_values_only(sheet, source_range, target_range),
            FillType::FormatsOnly => self.fill_formats_only(sheet, source_range, target_range),
        }
    }

    /// Fill with series logic (pattern detection and generation)
    fn fill_range_series(
        &mut self,
        sheet: &mut Sheet,
        source_range: &AutoFillRange,
        target_range: &AutoFillRange,
    ) -> Result<(), String> {
        // Use the existing fill_range implementation since it already handles patterns
        self.fill_range(sheet, source_range, target_range)
    }

    /// Fill values only (no formulas)
    fn fill_values_only(
        &mut self,
        sheet: &mut Sheet,
        source_range: &AutoFillRange,
        target_range: &AutoFillRange,
    ) -> Result<(), String> {
        let pattern = self.detect_pattern(sheet, source_range);
        let total_cells = if source_range.start_row == source_range.end_row {
            target_range.end_col - target_range.start_col + 1
        } else if source_range.start_col == source_range.end_col {
            target_range.end_row - target_range.start_row + 1
        } else {
            return Err(
                "Only single row or single column ranges are supported for autofill".to_string(),
            );
        };

        let values = self.generate_fill_values(&pattern, total_cells);

        if source_range.start_row == source_range.end_row {
            // Fill right with values only
            for (i, value) in values.iter().enumerate() {
                let col = target_range.start_col + i;

                // Get source cell to preserve metadata but with value only
                let mut new_cell = Cell::new_value(value.clone());
                if let Some(src_cell) =
                    sheet.get_cell(source_range.start_row, source_range.start_col)
                {
                    new_cell.metadata = src_cell.metadata.clone();
                }

                sheet.set_cell(target_range.start_row, col, new_cell);
            }
        } else if source_range.start_col == source_range.end_col {
            // Fill down with values only
            for (i, value) in values.iter().enumerate() {
                let row = target_range.start_row + i;

                // Get source cell to preserve metadata but with value only
                let mut new_cell = Cell::new_value(value.clone());
                if let Some(src_cell) =
                    sheet.get_cell(source_range.start_row, source_range.start_col)
                {
                    new_cell.metadata = src_cell.metadata.clone();
                }

                sheet.set_cell(row, target_range.start_col, new_cell);
            }
        }

        Ok(())
    }

    /// Fill formats only (no values)
    fn fill_formats_only(
        &mut self,
        sheet: &mut Sheet,
        source_range: &AutoFillRange,
        target_range: &AutoFillRange,
    ) -> Result<(), String> {
        // Only copy the format information, not the values

        // Get the source cell's format
        let source_format = if let Some(src_cell) =
            sheet.get_cell(source_range.start_row, source_range.start_col)
        {
            src_cell.metadata.format.clone()
        } else {
            None
        };

        if source_format.is_none() {
            return Ok(()); // No format to copy, nothing to do
        }

        let format_to_copy = source_format.unwrap();

        if source_range.start_row == source_range.end_row {
            // Fill right with formats only
            for i in 0..(target_range.end_col - target_range.start_col + 1) {
                let col = target_range.start_col + i;

                // Get existing cell or create a new one
                let mut cell = sheet
                    .get_cell(target_range.start_row, col)
                    .cloned()
                    .unwrap_or_else(|| Cell::new_value("".to_string()));

                // Update only the format
                if cell.metadata.format.is_none() {
                    cell.metadata.format = Some(format_to_copy.clone());
                } else if let Some(ref mut format) = cell.metadata.format {
                    *format = format_to_copy.clone();
                }

                sheet.set_cell(target_range.start_row, col, cell);
            }
        } else if source_range.start_col == source_range.end_col {
            // Fill down with formats only
            for i in 0..(target_range.end_row - target_range.start_row + 1) {
                let row = target_range.start_row + i;

                // Get existing cell or create a new one
                let mut cell = sheet
                    .get_cell(row, target_range.start_col)
                    .cloned()
                    .unwrap_or_else(|| Cell::new_value("".to_string()));

                // Update only the format
                if cell.metadata.format.is_none() {
                    cell.metadata.format = Some(format_to_copy.clone());
                } else if let Some(ref mut format) = cell.metadata.format {
                    *format = format_to_copy.clone();
                }

                sheet.set_cell(row, target_range.start_col, cell);
            }
        }

        Ok(())
    }

    /// Detect the pattern from a source range
    pub fn detect_pattern(&self, sheet: &Sheet, source_range: &AutoFillRange) -> FillPattern {
        // If range is a single cell, return the value
        if source_range.start_row == source_range.end_row
            && source_range.start_col == source_range.end_col
        {
            let cell = sheet.get_cell(source_range.start_row, source_range.start_col);
            if let Some(cell) = cell {
                if cell.is_formula {
                    return FillPattern::Formula {
                        original_formula: cell.raw_value.clone(),
                    };
                } else {
                    // Try to parse as number sequence
                    if let Ok(num) = cell.display_value.parse::<f64>() {
                        return FillPattern::NumberSequence {
                            start: num,
                            step: 1.0, // Default step for single number
                        };
                    }
                    // Try to parse as date
                    else if Self::is_date_format(&cell.display_value) {
                        return FillPattern::DateSequence {
                            start: cell.display_value.clone(),
                            increment: 1,
                            unit: "day".to_string(),
                        };
                    }
                    // Try to parse as text pattern with number suffix
                    else if let Some((prefix, suffix, counter, step)) =
                        Self::parse_text_pattern(&cell.display_value)
                    {
                        return FillPattern::TextPattern {
                            prefix,
                            suffix,
                            counter,
                            step,
                        };
                    }
                    // Otherwise, use as custom value
                    else {
                        return FillPattern::Custom {
                            values: vec![cell.display_value.clone()],
                        };
                    }
                }
            } else {
                // Empty cell
                return FillPattern::Custom {
                    values: vec!["".to_string()],
                };
            }
        }

        // For multiple cells, analyze the sequence
        let mut values: Vec<String> = Vec::new();

        if source_range.start_row == source_range.end_row {
            // Horizontal range (fill right)
            for col in source_range.start_col..=source_range.end_col {
                let cell_value = sheet.get_cell_display_value(source_range.start_row, col);
                values.push(cell_value);
            }
        } else if source_range.start_col == source_range.end_col {
            // Vertical range (fill down)
            for row in source_range.start_row..=source_range.end_row {
                let cell_value = sheet.get_cell_display_value(row, source_range.start_col);
                values.push(cell_value);
            }
        } else {
            // Complex range - for now, just fill with the first value
            let cell_value =
                sheet.get_cell_display_value(source_range.start_row, source_range.start_col);
            return FillPattern::Custom {
                values: vec![cell_value],
            };
        }

        // Analyze the sequence to determine the pattern
        if values.len() >= 2 {
            // Check for number sequence
            if let Some(step) = self.analyze_number_sequence(&values) {
                if let Ok(start) = values[0].parse::<f64>() {
                    return FillPattern::NumberSequence { start, step };
                }
            }

            // Check for date sequence
            if let Some(increment) = self.analyze_date_sequence(&values) {
                return FillPattern::DateSequence {
                    start: values[0].clone(),
                    increment,
                    unit: "day".to_string(), // Default unit
                };
            }

            // Check for text pattern
            if let Some((prefix, suffix, counter, step)) = self.analyze_text_pattern(&values) {
                return FillPattern::TextPattern {
                    prefix,
                    suffix,
                    counter,
                    step,
                };
            }
        }

        // Default to custom pattern
        FillPattern::Custom { values }
    }

    /// Analyze if the sequence is a number sequence and determine the step
    fn analyze_number_sequence(&self, values: &[String]) -> Option<f64> {
        if values.len() < 2 {
            return None;
        }

        let mut steps = Vec::new();
        for i in 1..values.len() {
            if let (Ok(prev), Ok(curr)) = (values[i - 1].parse::<f64>(), values[i].parse::<f64>()) {
                let step = curr - prev;
                steps.push(step);
            } else {
                return None; // Not all values are numbers
            }
        }

        // Check if steps are consistent (with small tolerance for floating point errors)
        if !steps.is_empty() {
            let first_step = steps[0];
            let all_same = steps.iter().all(|&step| (step - first_step).abs() < 1e-9);
            if all_same {
                return Some(first_step);
            }
        }

        None
    }

    /// Analyze if the sequence is a date sequence and determine the increment
    fn analyze_date_sequence(&self, values: &[String]) -> Option<i64> {
        if values.len() < 2 {
            return None;
        }

        if !Self::is_date_format(&values[0]) || !Self::is_date_format(&values[1]) {
            return None;
        }

        // For simplicity, we'll assume ISO format for now (can be extended for other formats)
        // Format: YYYY-MM-DD
        let date1 = Self::parse_iso_date(&values[0])?;
        let date2 = Self::parse_iso_date(&values[1])?;

        // Calculate difference in days
        let diff = date2 - date1;
        Some(diff)
    }

    /// Check if a string appears to be a date format
    fn is_date_format(value: &str) -> bool {
        // Simple check for date formats like YYYY-MM-DD
        let date_regex = Regex::new(r"\d{4}-\d{2}-\d{2}").unwrap();
        date_regex.is_match(value)
    }

    /// Parse ISO date string (YYYY-MM-DD) and return day of year
    fn parse_iso_date(date_str: &str) -> Option<i64> {
        let parts: Vec<&str> = date_str.split('-').collect();
        if parts.len() != 3 {
            return None;
        }

        let year = parts[0].parse::<i32>().ok()?;
        let month = parts[1].parse::<u32>().ok()?;
        let day = parts[2].parse::<u32>().ok()?;

        // Simple calculation for days since year 0 (not accurate for all years, just for comparison)
        // In a real implementation, we'd use a proper date library
        let mut total_days = 0;
        for y in 0..year {
            if Self::is_leap_year(y) {
                total_days += 366;
            } else {
                total_days += 365;
            }
        }

        // Add days for months in current year
        let days_in_months = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for m in 0..(month as usize - 1) {
            total_days += days_in_months[m] as i64;
        }

        if Self::is_leap_year(year) && month > 2 {
            total_days += 1;
        }

        Some(total_days + day as i64)
    }

    /// Check if a year is a leap year
    fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// Parse text pattern like "Item1" or "ABC-001"
    fn parse_text_pattern(text: &str) -> Option<(String, String, i32, i32)> {
        let re = Regex::new(r"^(.*?)(\d+)(.*?)$").unwrap();
        if let Some(caps) = re.captures(text) {
            let prefix = caps.get(1).map_or("", |m| m.as_str()).to_string();
            let number_str = caps.get(2).map_or("", |m| m.as_str());
            let suffix = caps.get(3).map_or("", |m| m.as_str()).to_string();

            if let Ok(counter) = number_str.parse::<i32>() {
                return Some((prefix, suffix, counter, 1));
            }
        }
        None
    }

    /// Analyze text pattern across multiple values
    fn analyze_text_pattern(&self, values: &[String]) -> Option<(String, String, i32, i32)> {
        if values.is_empty() {
            return None;
        }

        if values.len() == 1 {
            return Self::parse_text_pattern(&values[0]);
        }

        // For multiple values, check if they follow the same pattern
        if let Some((prefix, suffix, first_counter, _)) = Self::parse_text_pattern(&values[0]) {
            if values.len() >= 2 {
                if let Some((_, _, second_counter, _)) = Self::parse_text_pattern(&values[1]) {
                    let step = second_counter - first_counter;

                    // Verify the pattern continues consistently
                    for i in 2..values.len() {
                        if let Some((p, s, counter, _)) = Self::parse_text_pattern(&values[i]) {
                            let expected_counter = first_counter + (i as i32) * step;
                            if p != prefix || s != suffix || counter != expected_counter {
                                return None; // Pattern doesn't continue
                            }
                        } else {
                            return None; // Not following same pattern
                        }
                    }

                    return Some((prefix, suffix, first_counter, step));
                }
            }
        }

        None
    }

    /// Generate values based on detected pattern
    pub fn generate_fill_values(&self, pattern: &FillPattern, count: usize) -> Vec<String> {
        match pattern {
            FillPattern::NumberSequence { start, step } => {
                let mut values = Vec::new();
                for i in 0..count {
                    let value = start + (*step * i as f64);
                    // Format as integer if it's a whole number
                    if value == value.floor() {
                        values.push((value as i32).to_string());
                    } else {
                        values.push(value.to_string());
                    }
                }
                values
            }
            FillPattern::DateSequence {
                start,
                increment,
                unit: _,
            } => {
                let mut values = Vec::new();
                if let Some(start_date) = Self::parse_iso_date(start) {
                    for i in 0..count {
                        let new_date = start_date + (increment * i as i64);
                        // Convert back to date string (simplified)
                        // In a real implementation, we'd convert back to proper date format
                        values.push(format!("Date{}", new_date)); // Placeholder
                    }
                } else {
                    // If date parsing failed, just repeat the start date
                    values = vec![start.clone(); count];
                }
                values
            }
            FillPattern::TextPattern {
                prefix,
                suffix,
                counter,
                step,
            } => {
                let mut values = Vec::new();
                for i in 0..count {
                    let new_counter = counter + (step * i as i32);
                    values.push(format!("{}{}{}", prefix, new_counter, suffix));
                }
                values
            }
            FillPattern::Formula { original_formula } => {
                // For formula-based fill, we'll need to adjust relative references
                // This will be handled separately in the fill function
                vec![original_formula.clone(); count]
            }
            FillPattern::Custom {
                values: source_values,
            } => {
                // Cycle through the source values if we need more than we have
                let mut result = Vec::new();
                for i in 0..count {
                    let idx = i % source_values.len();
                    result.push(source_values[idx].clone());
                }
                result
            }
        }
    }

    /// Fill a range based on the detected pattern, adjusting formulas as needed
    pub fn fill_range(
        &mut self,
        sheet: &mut Sheet,
        source_range: &AutoFillRange,
        target_range: &AutoFillRange,
    ) -> Result<(), String> {
        let pattern = self.detect_pattern(sheet, source_range);

        // Calculate how many values we need to generate
        let total_cells = if source_range.start_row == source_range.end_row {
            // Horizontal fill (fill right)
            target_range.end_col - target_range.start_col + 1
        } else if source_range.start_col == source_range.end_col {
            // Vertical fill (fill down)
            target_range.end_row - target_range.start_row + 1
        } else {
            return Err(
                "Only single row or single column ranges are supported for autofill".to_string(),
            );
        };

        let values = self.generate_fill_values(&pattern, total_cells);

        // Fill the target cells
        match &pattern {
            FillPattern::Formula {
                original_formula: _,
            } => {
                // Handle formula references with relative adjustments
                self.fill_formulas(sheet, source_range, target_range, &values)?;
            }
            _ => {
                // Fill with regular values
                if source_range.start_row == source_range.end_row {
                    // Fill right
                    for (i, value) in values.iter().enumerate() {
                        let col = target_range.start_col + i;
                        let mut cell = Cell::new_value(value.clone());

                        // Preserve formatting from the source cell if available
                        if source_range.start_row < sheet.row_count
                            && source_range.start_col < sheet.col_count
                        {
                            if let Some(src_cell) =
                                sheet.get_cell(source_range.start_row, source_range.start_col)
                            {
                                cell.metadata = src_cell.metadata.clone();
                            }
                        }

                        sheet.set_cell(target_range.start_row, col, cell);
                    }
                } else if source_range.start_col == source_range.end_col {
                    // Fill down
                    for (i, value) in values.iter().enumerate() {
                        let row = target_range.start_row + i;
                        let mut cell = Cell::new_value(value.clone());

                        // Preserve formatting from the source cell if available
                        if source_range.start_row < sheet.row_count
                            && source_range.start_col < sheet.col_count
                        {
                            if let Some(src_cell) =
                                sheet.get_cell(source_range.start_row, source_range.start_col)
                            {
                                cell.metadata = src_cell.metadata.clone();
                            }
                        }

                        sheet.set_cell(row, target_range.start_col, cell);
                    }
                }
            }
        }

        Ok(())
    }

    /// Fill formulas with adjusted relative references
    fn fill_formulas(
        &mut self,
        sheet: &mut Sheet,
        source_range: &AutoFillRange,
        target_range: &AutoFillRange,
        values: &[String],
    ) -> Result<(), String> {
        // Get the original formula from the source
        let original_cell_opt = sheet.get_cell(source_range.start_row, source_range.start_col);
        if original_cell_opt.is_none() {
            return Ok(());
        }

        let original_cell = original_cell_opt.unwrap();
        if !original_cell.is_formula {
            return Ok(()); // Not a formula, shouldn't be handled here
        }

        // Store the original cell data we need to avoid borrow checker issues
        let original_formula = original_cell.raw_value.clone();
        let original_metadata = original_cell.metadata.clone();

        // For each target cell, adjust the formula references based on relative position
        if source_range.start_row == source_range.end_row {
            // Fill right
            for (i, _value) in values.iter().enumerate() {
                let col = target_range.start_col + i;

                // Calculate offset from source
                let col_offset = col as i32 - source_range.start_col as i32;

                // Get the original formula and adjust references
                let adjusted_formula =
                    self.adjust_formula_references(&original_formula, 0, col_offset, sheet)?;

                // Parse and evaluate the formula
                let mut parser = crate::formula::parser::Parser::new(adjusted_formula.clone());
                let tokens = parser
                    .tokenize()
                    .map_err(|e| format!("Parse error: {:?}", e))?;

                let mut evaluator = Evaluator::new(tokens);
                let ast = evaluator
                    .parse()
                    .map_err(|e| format!("Parse error: {:?}", e))?;

                // Build cell values for evaluation
                let cell_values = self.build_cell_values_map(sheet);
                let data_store = DATA_STORE.lock().unwrap();
                let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
                let named_ranges = &workbook.named_ranges;

                // Evaluate the formula to get display value
                let result = evaluator
                    .evaluate_with_named_ranges(
                        &ast,
                        &cell_values,
                        Some(named_ranges),
                        Some(&sheet.id),
                    )
                    .unwrap_or(crate::formula::CellValue::Error(
                        crate::formula::error::FormulaError::ValueError,
                    ));
                let display_value = self.cell_value_to_string(&result);

                // Preserve original cell metadata
                let mut new_cell = Cell::new_formula(adjusted_formula, ast, display_value);
                new_cell.metadata = original_metadata.clone();

                sheet.set_cell(target_range.start_row, col, new_cell);
            }
        } else if source_range.start_col == source_range.end_col {
            // Fill down
            for (i, _value) in values.iter().enumerate() {
                let row = target_range.start_row + i;

                // Calculate offset from source
                let row_offset = row as i32 - source_range.start_row as i32;

                // Get the original formula and adjust references
                let adjusted_formula =
                    self.adjust_formula_references(&original_formula, row_offset, 0, sheet)?;

                // Parse and evaluate the formula
                let mut parser = crate::formula::parser::Parser::new(adjusted_formula.clone());
                let tokens = parser
                    .tokenize()
                    .map_err(|e| format!("Parse error: {:?}", e))?;

                let mut evaluator = Evaluator::new(tokens);
                let ast = evaluator
                    .parse()
                    .map_err(|e| format!("Parse error: {:?}", e))?;
                // Build cell values for evaluation
                let cell_values = self.build_cell_values_map(sheet);
                let data_store = DATA_STORE.lock().unwrap();
                let workbook = data_store.workbook.lock().map_err(|e| e.to_string())?;
                let named_ranges = &workbook.named_ranges;

                let result = evaluator
                    .evaluate_with_named_ranges(
                        &ast,
                        &cell_values,
                        Some(named_ranges),
                        Some(&sheet.id),
                    )
                    .unwrap_or(crate::formula::CellValue::Error(
                        crate::formula::error::FormulaError::ValueError,
                    ));

                let display_value = self.cell_value_to_string(&result);

                // Preserve original cell metadata
                let mut new_cell = Cell::new_formula(adjusted_formula, ast, display_value);
                new_cell.metadata = original_metadata.clone();

                sheet.set_cell(row, target_range.start_col, new_cell);
            }
        }

        Ok(())
    }

    /// Adjust formula references based on row and column offsets
    fn adjust_formula_references(
        &self,
        formula: &str,
        row_offset: i32,
        col_offset: i32,
        _sheet: &Sheet,
    ) -> Result<String, String> {
        // Create a temporary parser to tokenize the formula and properly identify cell references
        let mut parser = crate::formula::parser::Parser::new(formula.to_string());
        let tokens = parser
            .tokenize()
            .map_err(|e| format!("Tokenize error: {:?}", e))?;

        let mut result = String::new();
        let mut pos = 0; // Position in the original formula string

        for token in &tokens {
            match &token.token_type {
                crate::formula::parser::TokenType::CellRef(cell_ref) => {
                    // Get the cell reference and adjust it based on offsets
                    let adjusted_ref =
                        self.adjust_cell_reference(cell_ref, row_offset, col_offset)?;
                    result.push_str(&adjusted_ref);
                }
                _ => {
                    // For other tokens, append the original text from the formula
                    // Note: We need to know the actual text of the token in the original formula
                    // For now, we'll recreate based on token type
                    match &token.token_type {
                        crate::formula::parser::TokenType::Number(n) => {
                            result.push_str(&n.to_string())
                        }
                        crate::formula::parser::TokenType::String(s) => {
                            result.push_str(&format!("\"{}\"", s))
                        }
                        crate::formula::parser::TokenType::Identifier(id) => result.push_str(id),
                        crate::formula::parser::TokenType::Function(func) => result.push_str(func),
                        crate::formula::parser::TokenType::Operator(op) => {
                            result.push_str(match op {
                                crate::formula::parser::Operator::Add => "+",
                                crate::formula::parser::Operator::Subtract => "-",
                                crate::formula::parser::Operator::Multiply => "*",
                                crate::formula::parser::Operator::Divide => "/",
                                crate::formula::parser::Operator::Power => "^",
                                crate::formula::parser::Operator::Percent => "%",
                                crate::formula::parser::Operator::Equal => "=",
                                crate::formula::parser::Operator::NotEqual => "<>",
                                crate::formula::parser::Operator::LessThan => "<",
                                crate::formula::parser::Operator::LessThanOrEqual => "<=",
                                crate::formula::parser::Operator::GreaterThan => ">",
                                crate::formula::parser::Operator::GreaterThanOrEqual => ">=",
                                crate::formula::parser::Operator::Concat => "&",
                            });
                        }
                        crate::formula::parser::TokenType::LeftParen => result.push('('),
                        crate::formula::parser::TokenType::RightParen => result.push(')'),
                        crate::formula::parser::TokenType::LeftBrace => result.push('{'),
                        crate::formula::parser::TokenType::RightBrace => result.push('}'),
                        crate::formula::parser::TokenType::Comma => result.push(','),
                        crate::formula::parser::TokenType::Semicolon => result.push(';'),
                        crate::formula::parser::TokenType::Colon => result.push(':'),
                        crate::formula::parser::TokenType::EOF => break, // Don't add EOF to result
                        _ => {}                                          // Skip other tokens if any
                    }
                }
            }
        }

        Ok(result)
    }

    /// Adjust a single cell reference based on offsets
    fn adjust_cell_reference(
        &self,
        cell_ref: &CellReference,
        row_offset: i32,
        col_offset: i32,
    ) -> Result<String, String> {
        // Extract row number from the string representation
        let row = cell_ref
            .row
            .parse::<usize>()
            .map_err(|_| "Invalid row number".to_string())?;
        // Convert column string to number
        let col = parse_col_letter(&cell_ref.col)?;

        // Adjust only non-absolute references
        let new_col = if cell_ref.col_absolute {
            col
        } else {
            (col as i32 + col_offset).max(0) as usize
        };
        let new_row = if cell_ref.row_absolute {
            row
        } else {
            (row as i32 + row_offset).max(1) as usize
        };

        // Format the result with absolute indicators preserved
        let col_str = col_to_letter(new_col);
        let abs_col_prefix = if cell_ref.col_absolute { "$" } else { "" };
        let abs_row_prefix = if cell_ref.row_absolute { "$" } else { "" };

        Ok(format!(
            "{}{}{}{}",
            abs_col_prefix, col_str, abs_row_prefix, new_row
        ))
    }

    /// Build cell values map for evaluation
    fn build_cell_values_map(&self, sheet: &Sheet) -> HashMap<String, CellValue> {
        let mut cell_values = HashMap::new();

        for ((row, col), cell) in &sheet.cells {
            let key = format!("{}{}", col_to_letter(*col), row + 1); // Convert to 1-indexed

            // Try to parse as number first
            if let Ok(num) = cell.display_value.parse::<f64>() {
                cell_values.insert(key, CellValue::Number(num));
            } else if cell.display_value.to_uppercase() == "TRUE" {
                cell_values.insert(key, CellValue::Boolean(true));
            } else if cell.display_value.to_uppercase() == "FALSE" {
                cell_values.insert(key, CellValue::Boolean(false));
            } else if !cell.display_value.is_empty() {
                cell_values.insert(key, CellValue::String(cell.display_value.clone()));
            } else {
                cell_values.insert(key, CellValue::Empty);
            }
        }

        cell_values
    }

    /// Convert FormulaCellValue to display string
    fn cell_value_to_string(&self, value: &CellValue) -> String {
        match value {
            CellValue::Number(n) => n.to_string(),
            CellValue::String(s) => s.clone(),
            CellValue::Boolean(b) => b.to_string(),
            CellValue::Empty => String::new(),
            CellValue::Error(e) => format!("{:?}", e),
            CellValue::Array(arr) => {
                if arr.is_empty() {
                    "{}".to_string()
                } else if arr.len() == 1 {
                    self.cell_value_to_string(&arr[0])
                } else {
                    let display_elements: Vec<String> = arr
                        .iter()
                        .take(5)
                        .map(|v| self.cell_value_to_string(v))
                        .collect();

                    if arr.len() <= 5 {
                        format!("{{{}:{}}}", display_elements.join(","), arr.len())
                    } else {
                        format!("{{{}...:{}}}", display_elements.join(","), arr.len())
                    }
                }
            }
        }
    }
}

/// Parse column letter to number (A=0, B=1, ..., Z=25, AA=26, etc.)
pub fn parse_col_letter(col_str: &str) -> Result<usize, String> {
    let mut result = 0;
    for c in col_str.chars() {
        if c.is_ascii_alphabetic() {
            result = result * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize);
        } else {
            return Err(format!("Invalid column letter: {}", col_str));
        }
    }
    Ok(result)
}
