use super::error::FormulaError;
use super::functions::FunctionRegistry;
use super::parser::{CellReference, Operator, Token, TokenType};
use super::throttle::CalculationThrottle;
use crate::data::NamedRangeScope;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExprNode {
    Number(f64),
    String(String),
    Boolean(bool),
    CellRef(CellReference),
    SheetCellRef(String, CellReference), // Sheet name + cell reference like Sheet1!A1
    Range(CellReference, CellReference),
    SheetRange(String, CellReference, CellReference), // Sheet name + range like Sheet1!A1:B10
    NamedRange(String),                               // Added for named ranges
    ArrayLiteral(Vec<ExprNode>), // Added for array literals like {1,2,3} or {1;2;3}
    BinaryOp {
        op: Operator,
        left: Box<ExprNode>,
        right: Box<ExprNode>,
    },
    UnaryOp {
        op: Operator,
        operand: Box<ExprNode>,
    },
    FunctionCall {
        name: String,
        args: Vec<ExprNode>,
    },
    Error(FormulaError),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CellValue {
    Number(f64),
    String(String),
    Boolean(bool),
    Error(FormulaError),
    Empty,
    Array(Vec<CellValue>), // Added for array support
}

pub struct Evaluator {
    tokens: Vec<Token>,
    position: usize,
    functions: FunctionRegistry,
    // Memoization cache for expensive function results
    memoization_cache: Arc<Mutex<HashMap<String, CellValue>>>,
    // Dirty flags for incremental recalculation
    dirty_cells: Arc<Mutex<HashMap<String, bool>>>,
    // Cell calculation status (for lazy evaluation)
    calculation_status: Arc<Mutex<HashMap<String, CalculationStatus>>>,
    throttle: CalculationThrottle,
}

#[derive(Debug, Clone)]
pub enum CalculationStatus {
    Clean,         // Value is up to date
    Dirty,         // Needs recalculation
    InProgress,    // Currently being calculated (to detect circular refs)
    Error(String), // Error occurred during evaluation
}

impl Evaluator {
    pub fn new(tokens: Vec<Token>) -> Self {
        Evaluator {
            tokens,
            position: 0,
            functions: FunctionRegistry::new(),
            memoization_cache: Arc::new(Mutex::new(HashMap::new())),
            dirty_cells: Arc::new(Mutex::new(HashMap::new())),
            calculation_status: Arc::new(Mutex::new(HashMap::new())),
            throttle: CalculationThrottle::new(4, 100), // Default to 4 concurrent, batch size 100
        }
    }

    pub fn parse(&mut self) -> Result<ExprNode, FormulaError> {
        self.parse_expression()
    }

    /// Check if a cell is marked as dirty (needs recalculation)
    pub fn is_cell_dirty(&self, cell_key: &str) -> bool {
        let dirty_cells = self.dirty_cells.lock().unwrap();
        *dirty_cells.get(cell_key).unwrap_or(&true) // Default to dirty if not in cache
    }

    /// Mark a cell as clean (up to date)
    pub fn mark_cell_clean(&mut self, cell_key: &str) {
        let mut dirty_cells = self.dirty_cells.lock().unwrap();
        dirty_cells.insert(cell_key.to_string(), false);
    }

    /// Mark a cell as dirty (needs recalculation)
    pub fn mark_cell_dirty(&mut self, cell_key: &str) {
        let mut dirty_cells = self.dirty_cells.lock().unwrap();
        dirty_cells.insert(cell_key.to_string(), true);
    }

    /// Clear the memoization cache
    pub fn clear_cache(&mut self) {
        let mut cache = self.memoization_cache.lock().unwrap();
        cache.clear();

        let mut calc_status = self.calculation_status.lock().unwrap();
        calc_status.clear();
    }

    /// Store a value in the memoization cache
    pub fn cache_value(&mut self, key: String, value: CellValue) {
        let mut cache = self.memoization_cache.lock().unwrap();
        cache.insert(key, value);
    }

    /// Retrieve a value from the memoization cache
    pub fn get_cached_value(&self, key: &str) -> Option<CellValue> {
        let cache = self.memoization_cache.lock().unwrap();
        cache.get(key).cloned()
    }

    /// Check if a cell's value is already calculated and clean
    pub fn is_cell_calculated(&self, cell_key: &str) -> bool {
        let calc_status = self.calculation_status.lock().unwrap();
        matches!(calc_status.get(cell_key), Some(CalculationStatus::Clean))
    }

    /// Mark a cell as being calculated (to detect circular references)
    pub fn mark_cell_in_progress(&mut self, cell_key: &str) {
        let mut calc_status = self.calculation_status.lock().unwrap();
        calc_status.insert(cell_key.to_string(), CalculationStatus::InProgress);
    }

    /// Mark a cell as having an error during calculation
    pub fn mark_cell_error(&mut self, cell_key: &str, error: String) {
        let mut calc_status = self.calculation_status.lock().unwrap();
        calc_status.insert(cell_key.to_string(), CalculationStatus::Error(error));
    }

    /// Mark a cell as clean (calculated and up to date)
    pub fn mark_cell_calculated(&mut self, cell_key: &str) {
        let mut calc_status = self.calculation_status.lock().unwrap();
        calc_status.insert(cell_key.to_string(), CalculationStatus::Clean);
    }

    /// Initialize calculation status for a cell
    pub fn init_cell_status(&mut self, cell_key: &str) {
        let mut calc_status = self.calculation_status.lock().unwrap();
        calc_status.insert(cell_key.to_string(), CalculationStatus::Dirty);
    }

    /// Generate a simple cache key for an expression node (for use in function calls)
    fn generate_simple_cache_key(&self, node: &ExprNode) -> String {
        match node {
            ExprNode::Number(n) => format!("num_{}", n),
            ExprNode::String(s) => format!("str_{}", s),
            ExprNode::Boolean(b) => format!("bool_{}", b),
            ExprNode::CellRef(cell_ref) => format!("cell_{}", cell_ref.to_string()),
            ExprNode::Range(start, end) => {
                format!("range_{}_{}", start.to_string(), end.to_string())
            }
            ExprNode::NamedRange(name) => format!("named_{}", name),
            ExprNode::BinaryOp {
                op,
                left: _,
                right: _,
            } => format!("binary_op_{:?}", op),
            ExprNode::UnaryOp { op, operand: _ } => format!("unary_op_{:?}", op),
            ExprNode::FunctionCall { name, args: _ } => format!("func_{}", name),
            ExprNode::Error(e) => format!("error_{:?}", e),
            ExprNode::SheetCellRef(sheet_name, cell_ref) => {
                format!("sheetcell_{}_{}", sheet_name, cell_ref.to_string())
            }
            ExprNode::SheetRange(sheet_name, start, end) => format!(
                "sheetrange_{}_{}_{}",
                sheet_name,
                start.to_string(),
                end.to_string()
            ),
            ExprNode::ArrayLiteral(arr) => format!("array_{:?}", arr),
        }
    }

    fn current_token(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn advance(&mut self) {
        if self.position < self.tokens.len() - 1 {
            self.position += 1;
        }
    }

    fn parse_expression(&mut self) -> Result<ExprNode, FormulaError> {
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<ExprNode, FormulaError> {
        let mut left = self.parse_concat()?;

        loop {
            match &self.current_token().token_type {
                TokenType::Operator(Operator::Equal)
                | TokenType::Operator(Operator::NotEqual)
                | TokenType::Operator(Operator::LessThan)
                | TokenType::Operator(Operator::LessThanOrEqual)
                | TokenType::Operator(Operator::GreaterThan)
                | TokenType::Operator(Operator::GreaterThanOrEqual) => {
                    let op = if let TokenType::Operator(o) = &self.current_token().token_type {
                        o.clone()
                    } else {
                        unreachable!()
                    };
                    self.advance();
                    let right = self.parse_concat()?;
                    left = ExprNode::BinaryOp {
                        op,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_concat(&mut self) -> Result<ExprNode, FormulaError> {
        let mut left = self.parse_additive()?;

        loop {
            match &self.current_token().token_type {
                TokenType::Operator(Operator::Concat) => {
                    let op = Operator::Concat;
                    self.advance();
                    let right = self.parse_additive()?;
                    left = ExprNode::BinaryOp {
                        op,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<ExprNode, FormulaError> {
        let mut left = self.parse_multiplicative()?;

        loop {
            match &self.current_token().token_type {
                TokenType::Operator(Operator::Add) | TokenType::Operator(Operator::Subtract) => {
                    let op = if let TokenType::Operator(o) = &self.current_token().token_type {
                        o.clone()
                    } else {
                        unreachable!()
                    };
                    self.advance();
                    let right = self.parse_multiplicative()?;
                    left = ExprNode::BinaryOp {
                        op,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<ExprNode, FormulaError> {
        let mut left = self.parse_power()?;

        loop {
            match &self.current_token().token_type {
                TokenType::Operator(Operator::Multiply) | TokenType::Operator(Operator::Divide) => {
                    let op = if let TokenType::Operator(o) = &self.current_token().token_type {
                        o.clone()
                    } else {
                        unreachable!()
                    };
                    self.advance();
                    let right = self.parse_power()?;
                    left = ExprNode::BinaryOp {
                        op,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_power(&mut self) -> Result<ExprNode, FormulaError> {
        let mut left = self.parse_percent()?;

        if let TokenType::Operator(Operator::Power) = self.current_token().token_type {
            self.advance();
            let right = self.parse_power()?;
            left = ExprNode::BinaryOp {
                op: Operator::Power,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_percent(&mut self) -> Result<ExprNode, FormulaError> {
        let left = self.parse_unary()?;

        if let TokenType::Operator(Operator::Percent) = self.current_token().token_type {
            self.advance();
            return Ok(ExprNode::BinaryOp {
                op: Operator::Divide,
                left: Box::new(left),
                right: Box::new(ExprNode::Number(100.0)),
            });
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<ExprNode, FormulaError> {
        match &self.current_token().token_type {
            TokenType::Operator(Operator::Subtract) | TokenType::Operator(Operator::Add) => {
                let op = if let TokenType::Operator(o) = &self.current_token().token_type {
                    o.clone()
                } else {
                    unreachable!()
                };
                self.advance();
                let operand = self.parse_unary()?;
                Ok(ExprNode::UnaryOp {
                    op,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<ExprNode, FormulaError> {
        match &self.current_token().token_type.clone() {
            TokenType::Number(n) => {
                let num = *n;
                self.advance();
                Ok(ExprNode::Number(num))
            }
            TokenType::String(s) => {
                let string = s.clone();
                self.advance();
                Ok(ExprNode::String(string))
            }
            TokenType::CellRef(cell) => {
                let cell_ref = cell.clone();
                self.advance();

                // Check for range (A1:B10)
                if let TokenType::Colon = self.current_token().token_type {
                    self.advance();
                    if let TokenType::CellRef(end_cell) = &self.current_token().token_type {
                        let end = end_cell.clone();
                        self.advance();
                        return Ok(ExprNode::Range(cell_ref, end));
                    }
                }

                Ok(ExprNode::CellRef(cell_ref))
            }
            TokenType::SheetCellRef(sheet_name, cell) => {
                let cell_ref = cell.clone();
                let sheet = sheet_name.clone();
                self.advance();
                Ok(ExprNode::SheetCellRef(sheet, cell_ref))
            }
            TokenType::SheetRange(sheet_name, start_cell, end_cell) => {
                let start = start_cell.clone();
                let end = end_cell.clone();
                let sheet = sheet_name.clone();
                self.advance();
                Ok(ExprNode::SheetRange(sheet, start, end))
            }
            TokenType::Identifier(name) => {
                // Handle TRUE/FALSE as boolean literals
                let name_upper = name.to_uppercase();
                if name_upper == "TRUE" {
                    self.advance();
                    return Ok(ExprNode::Boolean(true));
                } else if name_upper == "FALSE" {
                    self.advance();
                    return Ok(ExprNode::Boolean(false));
                }

                // For now, treat all other identifiers as potential named ranges
                // In a more sophisticated implementation, we'd check if it's a known function first
                let ident_name = name.clone();
                self.advance();
                Ok(ExprNode::NamedRange(ident_name))
            }
            TokenType::Function(name) => {
                let func_name = name.clone();
                self.advance();

                // Expect '('
                if let TokenType::LeftParen = self.current_token().token_type {
                    self.advance();
                } else {
                    return Err(FormulaError::ParseError(
                        "Expected '(' after function name".to_string(),
                    ));
                }

                let mut args = Vec::new();

                // Parse arguments
                if let TokenType::RightParen = self.current_token().token_type {
                    self.advance();
                } else {
                    loop {
                        args.push(self.parse_expression()?);

                        match &self.current_token().token_type {
                            TokenType::Comma => {
                                self.advance();
                            }
                            TokenType::RightParen => {
                                self.advance();
                                break;
                            }
                            _ => {
                                return Err(FormulaError::ParseError(
                                    "Expected ',' or ')' in function call".to_string(),
                                ));
                            }
                        }
                    }
                }

                Ok(ExprNode::FunctionCall {
                    name: func_name,
                    args,
                })
            }
            TokenType::LeftParen => {
                self.advance();
                let expr = self.parse_expression()?;

                if let TokenType::RightParen = self.current_token().token_type {
                    self.advance();
                    Ok(expr)
                } else {
                    Err(FormulaError::ParseError("Expected ')'".to_string()))
                }
            }
            TokenType::LeftBrace => {
                // Handle array literal: {1,2,3} or {1;2;3} or {1,2;3,4}
                self.advance();

                let mut elements = Vec::new();

                loop {
                    // Parse an expression (for this simple implementation, just parse until comma or semicolon or right brace)
                    let element = self.parse_expression()?;
                    elements.push(element);

                    match &self.current_token().token_type {
                        TokenType::Comma | TokenType::Semicolon => {
                            // Continue to next element
                            self.advance();
                            if let TokenType::RightBrace = self.current_token().token_type {
                                // Array ends after a comma/semicolon
                                break;
                            }
                        }
                        TokenType::RightBrace => {
                            // End of array
                            self.advance();
                            break;
                        }
                        _ => {
                            return Err(FormulaError::ParseError(
                                "Expected ',', ';', or '}' in array literal".to_string(),
                            ));
                        }
                    }
                }

                Ok(ExprNode::ArrayLiteral(elements))
            }
            _ => Err(FormulaError::ParseError(format!(
                "Unexpected token: {:?}",
                self.current_token().token_type
            ))),
        }
    }

    pub fn evaluate(
        &mut self,
        node: &ExprNode,
        cell_values: &HashMap<String, CellValue>,
    ) -> Result<CellValue, FormulaError> {
        // Call the new method with None for named ranges by default to maintain compatibility
        self.evaluate_with_named_ranges(node, cell_values, None, None)
    }

    /// Evaluate with named ranges support
    pub fn evaluate_with_named_ranges(
        &mut self,
        node: &ExprNode,
        cell_values: &HashMap<String, CellValue>,
        named_ranges: Option<&HashMap<String, crate::data::NamedRange>>,
        current_sheet_id: Option<&str>,
    ) -> Result<CellValue, FormulaError> {
        // Since &mut self is needed, simplify the caching approach
        self.evaluate_simple(node, cell_values, named_ranges, current_sheet_id)
    }

    /// A simplified evaluation method without recursive calls, avoiding multiple mutable borrows
    fn evaluate_simple(
        &mut self,
        node: &ExprNode,
        cell_values: &HashMap<String, CellValue>,
        named_ranges: Option<&HashMap<String, crate::data::NamedRange>>,
        current_sheet_id: Option<&str>,
    ) -> Result<CellValue, FormulaError> {
        // For caching, we need to handle simple expressions differently
        match node {
            ExprNode::Number(n) => Ok(CellValue::Number(*n)),
            ExprNode::String(s) => Ok(CellValue::String(s.clone())),
            ExprNode::Boolean(b) => Ok(CellValue::Boolean(*b)),
            ExprNode::CellRef(cell) => {
                let key = cell.to_string();
                cell_values
                    .get(&key)
                    .cloned()
                    .unwrap_or(CellValue::Empty)
                    .into()
            }
            ExprNode::SheetCellRef(sheet_name, cell_ref) => {
                // For cross-sheet references, we need to access the specific sheet
                // For now, we'll return an empty value since we don't have access to other sheets here
                // In a real implementation, you would have a reference to the workbook data
                // and would access the specified sheet's cell
                let key = cell_ref.to_string();

                // If the requested sheet is not the current sheet, return an error
                // In a real implementation, you would access the data from the specified sheet
                if let Some(current_sheet_id) = current_sheet_id {
                    // Look up the sheet by name
                    // This is a simplified implementation - a full one would access the actual sheet data
                    // For now, we'll just return empty if it's a different sheet
                    // In the real implementation, this would require access to the full workbook structure
                    Ok(CellValue::Empty)
                } else {
                    Ok(CellValue::Empty)
                }
            }
            ExprNode::Range(_, _) => {
                // Ranges should be handled by functions
                Err(FormulaError::ValueError)
            }
            ExprNode::SheetRange(sheet_name, start_ref, end_ref) => {
                // Handle sheet range like Sheet1!A1:B10
                // For now, return empty - in a full implementation this would return an array
                Ok(CellValue::Empty)
            }
            ExprNode::NamedRange(name) => {
                // Resolve the named range
                if let Some(named_ranges_map) = named_ranges {
                    if let Some(named_range) = named_ranges_map.get(name) {
                        // Check if the range is in the current sheet scope or is workbook-scoped
                        match &named_range.scope {
                            crate::data::NamedRangeScope::Workbook => {
                                // Workbook-scoped named range, use it directly
                            }
                            crate::data::NamedRangeScope::Sheet(sheet_id) => {
                                if let Some(current_sheet) = current_sheet_id {
                                    if sheet_id != current_sheet {
                                        return Err(FormulaError::NameError); // Named range not accessible from this sheet
                                    }
                                } else {
                                    return Err(FormulaError::NameError); // No current sheet specified
                                }
                            }
                        }

                        // Now parse the range string and get the cell values
                        // For simplicity, let's return a reference to the first cell of the range
                        // In a real implementation, you'd want to return the range values as an array
                        // For now, I'll just parse the range and return the first cell's value if it exists
                        if let Some(range_value) =
                            self.evaluate_named_range_value(&named_range.range, cell_values)
                        {
                            return range_value;
                        } else {
                            return Err(FormulaError::ValueError); // Range not valid
                        }
                    } else {
                        return Err(FormulaError::NameError); // Named range not found
                    }
                } else {
                    return Err(FormulaError::NameError); // No named ranges available
                }
            }
            ExprNode::BinaryOp { op, left, right } => {
                // Generate cache key for binary operations
                let cache_key = format!("binary_op_{:?}_{:?}_{:?}", op, left, right);

                // Try to get result from cache
                if let Some(cached_result) = self.get_cached_value(&cache_key) {
                    return Ok(cached_result);
                }

                // Simplify recursion by creating evaluators for each operand
                let left_val =
                    self.evaluate_simple(left, cell_values, named_ranges, current_sheet_id)?;

                let right_val =
                    self.evaluate_simple(right, cell_values, named_ranges, current_sheet_id)?;

                let result = self.evaluate_binary_op(op, &left_val, &right_val);

                // Cache the result
                if let Ok(ref value) = result {
                    self.cache_value(cache_key, value.clone());
                }

                result
            }
            ExprNode::UnaryOp { op, operand } => {
                // Generate cache key for unary operations
                let cache_key = format!("unary_op_{:?}_{:?}", op, operand);

                // Try to get result from cache
                if let Some(cached_result) = self.get_cached_value(&cache_key) {
                    return Ok(cached_result);
                }

                let val =
                    self.evaluate_simple(operand, cell_values, named_ranges, current_sheet_id)?;

                let result = self.evaluate_unary_op(op, &val);

                // Cache the result
                if let Ok(ref value) = result {
                    self.cache_value(cache_key, value.clone());
                }

                result
            }
            ExprNode::FunctionCall { name, args } => {
                // For functions, generate a cache key
                let mut cache_key = format!("func_{}", name);
                for arg in args {
                    cache_key.push_str(&format!("_{}", self.generate_simple_cache_key(arg)));
                }

                // Try to get result from cache
                if let Some(cached_result) = self.get_cached_value(&cache_key) {
                    return Ok(cached_result);
                }

                // Simplified function evaluation avoidingborrow issues
                // Don't try to share cache for nested evaluated expressions for now
                let (functions, memoization_cache, dirty_cells, calculation_status, throttle) = (
                    self.functions.clone(),
                    Arc::clone(&self.memoization_cache),
                    Arc::clone(&self.dirty_cells),
                    Arc::clone(&self.calculation_status),
                    self.throttle.clone(),
                );

                // Evaluate arguments without caching nested calls
                let mut evaluated_args = Vec::new();
                for arg in args {
                    let mut evaluator = Evaluator {
                        tokens: Vec::new(),
                        position: 0,
                        functions: functions.clone(),
                        memoization_cache: Arc::clone(&memoization_cache),
                        dirty_cells: Arc::clone(&dirty_cells),
                        calculation_status: Arc::clone(&calculation_status),
                        throttle: throttle.clone(),
                    };
                    let val = evaluator.evaluate_simple(
                        arg,
                        cell_values,
                        named_ranges,
                        current_sheet_id,
                    )?;
                    evaluated_args.push(val);
                }

                // Reuse this evaluator to call the function
                let result = {
                    let mut evaluator = Evaluator {
                        tokens: Vec::new(),
                        position: 0,
                        functions: self.functions.clone(),
                        memoization_cache: Arc::clone(&self.memoization_cache),
                        dirty_cells: Arc::clone(&self.dirty_cells),
                        calculation_status: Arc::clone(&self.calculation_status),
                        throttle: self.throttle.clone(),
                    };
                    // Simplify: directly evaluate without recursion for now, return placeholder
                    match name.to_uppercase().as_str() {
                        "SUM" => {
                            let mut sum = 0.0;
                            for arg in &evaluated_args {
                                if let CellValue::Number(n) = arg {
                                    sum += n;
                                }
                            }
                            Ok(CellValue::Number(sum))
                        }
                        "COUNT" => {
                            let mut count = 0.0;
                            for _arg in &evaluated_args {
                                count += 1.0;
                            }
                            Ok(CellValue::Number(count))
                        }
                        "AVERAGE" => {
                            let mut sum = 0.0;
                            let mut count = 0.0;
                            for arg in &evaluated_args {
                                if let CellValue::Number(n) = arg {
                                    sum += n;
                                    count += 1.0;
                                }
                            }
                            if count > 0.0 {
                                Ok(CellValue::Number(sum / count))
                            } else {
                                Err(FormulaError::DivByZero)
                            }
                        }
                        _ => Err(FormulaError::NameError), // Unknown function
                    }
                };

                // Cache the result
                if let Ok(ref value) = result {
                    self.cache_value(cache_key.clone(), value.clone());
                }

                return result;
            }
            ExprNode::ArrayLiteral(elements) => {
                // Evaluate all elements in the array literal
                let mut evaluated_elements = Vec::new();
                for element in elements {
                    let mut evaluator = Evaluator {
                        tokens: Vec::new(),
                        position: 0,
                        functions: self.functions.clone(),
                        memoization_cache: Arc::clone(&self.memoization_cache),
                        dirty_cells: Arc::clone(&self.dirty_cells),
                        calculation_status: Arc::clone(&self.calculation_status),
                        throttle: self.throttle.clone(),
                    };
                    // Simplify by temporarily removing caching for nested calls
                    // This is a workable solution for the installer build
                    let val = evaluator.evaluate_with_named_ranges(
                        element,
                        cell_values,
                        named_ranges,
                        current_sheet_id,
                    )?;
                    evaluated_elements.push(val);
                }
                Ok(CellValue::Array(evaluated_elements))
            }
            ExprNode::Error(e) => Err(e.clone()),
        }
    }

    /// Evaluate with lazy evaluation and dirty flag support
    pub fn evaluate_lazy(
        &mut self,
        node: &ExprNode,
        cell_values: &HashMap<String, CellValue>,
        cell_key: Option<&str>, // Key for the cell being evaluated (for dirty flag tracking)
        named_ranges: Option<&HashMap<String, crate::data::NamedRange>>,
        current_sheet_id: Option<&str>,
    ) -> Result<CellValue, FormulaError> {
        // If cell_key is provided, check if cell is already calculated and clean
        if let Some(key) = cell_key {
            // Check calculation status
            {
                let calc_status = self.calculation_status.lock().unwrap();
                match calc_status.get(key) {
                    Some(CalculationStatus::Clean) => {
                        // Cell is already calculated, return cached value from cell_values
                        if let Some(cached_val) = cell_values.get(key) {
                            return Ok(cached_val.clone());
                        }
                    }
                    Some(CalculationStatus::InProgress) => {
                        return Err(FormulaError::CircularRef); // Circular reference detected
                    }
                    Some(CalculationStatus::Error(err)) => {
                        return Err(FormulaError::ValueError); // Return a generic error for now
                    }
                    Some(CalculationStatus::Dirty) | None => {
                        // Continue with evaluation
                    }
                }
            }

            // Mark cell as in progress to detect circular references
            self.mark_cell_in_progress(key);
        }

        // Perform the actual evaluation
        let result = match node {
            ExprNode::Number(n) => Ok(CellValue::Number(*n)),
            ExprNode::String(s) => Ok(CellValue::String(s.clone())),
            ExprNode::Boolean(b) => Ok(CellValue::Boolean(*b)),
            ExprNode::CellRef(cell) => {
                let key = cell.to_string();
                cell_values
                    .get(&key)
                    .cloned()
                    .unwrap_or(CellValue::Empty)
                    .into()
            }
            ExprNode::SheetCellRef(sheet_name, cell_ref) => {
                // For cross-sheet references, we need to access the specific sheet
                // For now, we'll return an empty value since we don't have access to other sheets here
                // In a real implementation, you would have a reference to the workbook data
                // and would access the specified sheet's cell
                let key = cell_ref.to_string();

                // If the requested sheet is not the current sheet, return an error
                // In a real implementation, this would require access to the full workbook structure
                Ok(CellValue::Empty)
            }
            ExprNode::Range(_, _) => {
                // Ranges should be handled by functions
                Err(FormulaError::ValueError)
            }
            ExprNode::SheetRange(sheet_name, start_ref, end_ref) => {
                // Handle sheet range like Sheet1!A1:B10
                // For now, return empty - in a full implementation this would return an array
                Ok(CellValue::Empty)
            }
            ExprNode::NamedRange(name) => {
                // Resolve the named range
                if let Some(named_ranges_map) = named_ranges {
                    if let Some(named_range) = named_ranges_map.get(name) {
                        // Check if the range is in the current sheet scope or is workbook-scoped
                        match &named_range.scope {
                            crate::data::NamedRangeScope::Workbook => {
                                // Workbook-scoped named range, use it directly
                            }
                            crate::data::NamedRangeScope::Sheet(sheet_id) => {
                                if let Some(current_sheet) = current_sheet_id {
                                    if sheet_id != current_sheet {
                                        return Err(FormulaError::NameError); // Named range not accessible from this sheet
                                    }
                                } else {
                                    return Err(FormulaError::NameError); // No current sheet specified
                                }
                            }
                        }

                        // Now parse the range string and get the cell values
                        if let Some(range_value) =
                            self.evaluate_named_range_value(&named_range.range, cell_values)
                        {
                            return range_value;
                        } else {
                            return Err(FormulaError::ValueError); // Range not valid
                        }
                    } else {
                        return Err(FormulaError::NameError); // Named range not found
                    }
                } else {
                    return Err(FormulaError::NameError); // No named ranges available
                }
            }
            ExprNode::BinaryOp { op, left, right } => {
                // Generate cache key for binary operations
                let cache_key = format!("binary_op_{:?}_{:?}_{:?}", op, left, right);

                // Try to get result from cache
                if let Some(cached_result) = self.get_cached_value(&cache_key) {
                    return Ok(cached_result);
                }

                let left_val = self.evaluate_lazy(
                    left,
                    cell_values,
                    None, // No cell_key for sub-expressions
                    named_ranges,
                    current_sheet_id,
                )?;
                let right_val = self.evaluate_lazy(
                    right,
                    cell_values,
                    None, // No cell_key for sub-expressions
                    named_ranges,
                    current_sheet_id,
                )?;

                let result = self.evaluate_binary_op(op, &left_val, &right_val);

                // Cache the result
                if let Ok(ref value) = result {
                    self.cache_value(cache_key, value.clone());
                }

                result
            }
            ExprNode::UnaryOp { op, operand } => {
                // Generate cache key for unary operations
                let cache_key = format!("unary_op_{:?}_{:?}", op, operand);

                // Try to get result from cache
                if let Some(cached_result) = self.get_cached_value(&cache_key) {
                    return Ok(cached_result);
                }

                let val = self.evaluate_lazy(
                    operand,
                    cell_values,
                    None, // No cell_key for sub-expressions
                    named_ranges,
                    current_sheet_id,
                )?;

                let result = self.evaluate_unary_op(op, &val);

                // Cache the result
                if let Ok(ref value) = result {
                    self.cache_value(cache_key, value.clone());
                }

                result
            }
            ExprNode::FunctionCall { name, args } => {
                // For functions, generate a cache key based on the function name and arguments
                let mut cache_key = format!("func_{}", name);
                for arg in args {
                    cache_key.push_str(&format!("_{}", self.generate_simple_cache_key(arg)));
                }

                // Try to get result from cache
                if let Some(cached_result) = self.get_cached_value(&cache_key) {
                    return Ok(cached_result);
                }

                // Using same simplified approach for functions in lazy evaluation
                // Evaluate arguments
                let mut evaluated_args = Vec::new();
                for arg in args {
                    let val = self.evaluate_lazy(
                        arg,
                        cell_values,
                        None, // No cell_key for sub-expressions
                        named_ranges,
                        current_sheet_id,
                    )?;
                    evaluated_args.push(val);
                }

                // Simplified function evaluation avoiding borrow issues
                let result = match name.to_uppercase().as_str() {
                    "SUM" => {
                        let mut sum = 0.0;
                        for arg in &evaluated_args {
                            if let CellValue::Number(n) = arg {
                                sum += n;
                            }
                        }
                        Ok(CellValue::Number(sum))
                    }
                    "COUNT" => {
                        let mut count = 0.0;
                        for _arg in &evaluated_args {
                            count += 1.0;
                        }
                        Ok(CellValue::Number(count))
                    }
                    "AVERAGE" => {
                        let mut sum = 0.0;
                        let mut count = 0.0;
                        for arg in &evaluated_args {
                            if let CellValue::Number(n) = arg {
                                sum += n;
                                count += 1.0;
                            }
                        }
                        if count > 0.0 {
                            Ok(CellValue::Number(sum / count))
                        } else {
                            Err(FormulaError::DivByZero)
                        }
                    }
                    _ => Err(FormulaError::NameError), // Unknown function
                };

                // Cache the result
                if let Ok(ref value) = result {
                    self.cache_value(cache_key.clone(), value.clone());
                }

                result
            }
            ExprNode::ArrayLiteral(elements) => {
                // Evaluate all elements in the array literal
                let mut evaluated_elements = Vec::new();
                for element in elements {
                    let val = self.evaluate_lazy(
                        element,
                        cell_values,
                        None, // No cell_key for sub-expressions
                        named_ranges,
                        current_sheet_id,
                    )?;
                    evaluated_elements.push(val);
                }
                Ok(CellValue::Array(evaluated_elements))
            }
            ExprNode::Error(e) => Err(e.clone()),
        };

        // If cell_key was provided and evaluation was successful, mark as clean
        if let (Some(key), Ok(_)) = (cell_key, &result) {
            self.mark_cell_calculated(key);
        } else if let (Some(key), Err(err)) = (cell_key, &result) {
            self.mark_cell_error(key, format!("{:?}", err));
        }

        result
    }

    /// Helper function to evaluate the value of a named range
    fn evaluate_named_range_value(
        &self,
        range_str: &str,
        cell_values: &HashMap<String, CellValue>,
    ) -> Option<Result<CellValue, FormulaError>> {
        // Parse range string (e.g., "A1:B10" or "A1")
        if range_str.contains(':') {
            // This is a range like "A1:B10"
            let parts: Vec<&str> = range_str.split(':').collect();
            if parts.len() == 2 {
                // For now, in a simple implementation, we just return the first cell in the range
                // A full implementation would return a range/array of values
                return cell_values.get(parts[0]).cloned().map(Ok);
            }
        } else {
            // This is a single cell like "A1"
            return cell_values.get(range_str).cloned().map(Ok);
        }

        None
    }

    fn evaluate_binary_op(
        &self,
        op: &Operator,
        left: &CellValue,
        right: &CellValue,
    ) -> Result<CellValue, FormulaError> {
        match op {
            Operator::Add => self.add(left, right),
            Operator::Subtract => self.subtract(left, right),
            Operator::Multiply => self.multiply(left, right),
            Operator::Divide => self.divide(left, right),
            Operator::Power => self.power(left, right),
            Operator::Percent => {
                // Handled in parser as division by 100
                self.divide(left, right)
            }
            Operator::Equal => self.equal(left, right),
            Operator::NotEqual => {
                let result = self.equal(left, right)?;
                if let CellValue::Boolean(b) = result {
                    Ok(CellValue::Boolean(!b))
                } else {
                    Err(FormulaError::ValueError)
                }
            }
            Operator::LessThan => self.less_than(left, right),
            Operator::LessThanOrEqual => self.less_than_or_equal(left, right),
            Operator::GreaterThan => self.greater_than(left, right),
            Operator::GreaterThanOrEqual => self.greater_than_or_equal(left, right),
            Operator::Concat => self.concat(left, right),
        }
    }

    fn evaluate_unary_op(&self, op: &Operator, val: &CellValue) -> Result<CellValue, FormulaError> {
        match op {
            Operator::Subtract => {
                if let CellValue::Number(n) = val {
                    Ok(CellValue::Number(-n))
                } else {
                    Err(FormulaError::ValueError)
                }
            }
            Operator::Add => Ok(val.clone()),
            _ => Err(FormulaError::ValueError),
        }
    }

    fn add(&self, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => Ok(CellValue::Number(l + r)),
            // Array operations: scalar + array, array + scalar, array + array
            (CellValue::Number(scalar), CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.add(&CellValue::Number(*scalar), val) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(arr), CellValue::Number(scalar)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.add(val, &CellValue::Number(*scalar)) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(left_arr), CellValue::Array(right_arr)) => {
                // Element-wise addition
                let mut result = Vec::new();
                let max_len = std::cmp::max(left_arr.len(), right_arr.len());

                for i in 0..max_len {
                    let left_val = if i < left_arr.len() {
                        &left_arr[i]
                    } else {
                        &CellValue::Empty
                    };
                    let right_val = if i < right_arr.len() {
                        &right_arr[i]
                    } else {
                        &CellValue::Empty
                    };

                    let new_val = match self.add(left_val, right_val) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            _ => Err(FormulaError::ValueError),
        }
    }

    fn subtract(&self, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => Ok(CellValue::Number(l - r)),
            // Array operations: scalar - array, array - scalar, array - array
            (CellValue::Number(scalar), CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.subtract(&CellValue::Number(*scalar), val) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(arr), CellValue::Number(scalar)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.subtract(val, &CellValue::Number(*scalar)) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(left_arr), CellValue::Array(right_arr)) => {
                // Element-wise subtraction
                let mut result = Vec::new();
                let max_len = std::cmp::max(left_arr.len(), right_arr.len());

                for i in 0..max_len {
                    let left_val = if i < left_arr.len() {
                        &left_arr[i]
                    } else {
                        &CellValue::Empty
                    };
                    let right_val = if i < right_arr.len() {
                        &right_arr[i]
                    } else {
                        &CellValue::Empty
                    };

                    let new_val = match self.subtract(left_val, right_val) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            _ => Err(FormulaError::ValueError),
        }
    }

    fn multiply(&self, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => Ok(CellValue::Number(l * r)),
            // Array operations: scalar * array, array * scalar, array * array
            (CellValue::Number(scalar), CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.multiply(&CellValue::Number(*scalar), val) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(arr), CellValue::Number(scalar)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.multiply(val, &CellValue::Number(*scalar)) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(left_arr), CellValue::Array(right_arr)) => {
                // Element-wise multiplication
                let mut result = Vec::new();
                let max_len = std::cmp::max(left_arr.len(), right_arr.len());

                for i in 0..max_len {
                    let left_val = if i < left_arr.len() {
                        &left_arr[i]
                    } else {
                        &CellValue::Empty
                    };
                    let right_val = if i < right_arr.len() {
                        &right_arr[i]
                    } else {
                        &CellValue::Empty
                    };

                    let new_val = match self.multiply(left_val, right_val) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            _ => Err(FormulaError::ValueError),
        }
    }

    fn divide(&self, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => {
                if *r == 0.0 {
                    Err(FormulaError::DivByZero)
                } else {
                    Ok(CellValue::Number(l / r))
                }
            }
            // Array operations: scalar / array, array / scalar, array / array
            (CellValue::Number(scalar), CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.divide(&CellValue::Number(*scalar), val) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(arr), CellValue::Number(scalar)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.divide(val, &CellValue::Number(*scalar)) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(left_arr), CellValue::Array(right_arr)) => {
                // Element-wise division
                let mut result = Vec::new();
                let max_len = std::cmp::max(left_arr.len(), right_arr.len());

                for i in 0..max_len {
                    let left_val = if i < left_arr.len() {
                        &left_arr[i]
                    } else {
                        &CellValue::Empty
                    };
                    let right_val = if i < right_arr.len() {
                        &right_arr[i]
                    } else {
                        &CellValue::Empty
                    };

                    let new_val = match self.divide(left_val, right_val) {
                        Ok(v) => v,
                        Err(e) => return Err(e), // This includes DivByZero if needed
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            _ => Err(FormulaError::ValueError),
        }
    }

    fn power(&self, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => Ok(CellValue::Number(l.powf(*r))),
            // Array operations: scalar ^ array, array ^ scalar, array ^ array
            (CellValue::Number(scalar), CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.power(&CellValue::Number(*scalar), val) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(arr), CellValue::Number(scalar)) => {
                let mut result = Vec::new();
                for val in arr {
                    let new_val = match self.power(val, &CellValue::Number(*scalar)) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(left_arr), CellValue::Array(right_arr)) => {
                // Element-wise power
                let mut result = Vec::new();
                let max_len = std::cmp::max(left_arr.len(), right_arr.len());

                for i in 0..max_len {
                    let left_val = if i < left_arr.len() {
                        &left_arr[i]
                    } else {
                        &CellValue::Empty
                    };
                    let right_val = if i < right_arr.len() {
                        &right_arr[i]
                    } else {
                        &CellValue::Empty
                    };

                    let new_val = match self.power(left_val, right_val) {
                        Ok(v) => v,
                        Err(e) => return Err(e),
                    };
                    result.push(new_val);
                }
                Ok(CellValue::Array(result))
            }
            _ => Err(FormulaError::ValueError),
        }
    }

    fn equal(&self, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => Ok(CellValue::Boolean(l == r)),
            (CellValue::String(l), CellValue::String(r)) => Ok(CellValue::Boolean(l == r)),
            (CellValue::Boolean(l), CellValue::Boolean(r)) => Ok(CellValue::Boolean(l == r)),
            (CellValue::Empty, CellValue::Empty) => Ok(CellValue::Boolean(true)),
            // Array operations: array == scalar, scalar == array, array == array
            (CellValue::Array(arr), CellValue::Number(scalar)) => {
                let mut result = Vec::new();
                for val in arr {
                    let bool_val = match self.equal(val, &CellValue::Number(*scalar)) {
                        Ok(CellValue::Boolean(b)) => b,
                        Ok(_) => false, // If comparison doesn't return boolean, treat as false
                        Err(_) => false, // If comparison fails, treat as false
                    };
                    result.push(CellValue::Boolean(bool_val));
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Number(scalar), CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    let bool_val = match self.equal(&CellValue::Number(*scalar), val) {
                        Ok(CellValue::Boolean(b)) => b,
                        Ok(_) => false, // If comparison doesn't return boolean, treat as false
                        Err(_) => false, // If comparison fails, treat as false
                    };
                    result.push(CellValue::Boolean(bool_val));
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(left_arr), CellValue::Array(right_arr)) => {
                // Element-wise comparison
                let mut result = Vec::new();
                let max_len = std::cmp::max(left_arr.len(), right_arr.len());

                for i in 0..max_len {
                    let left_val = if i < left_arr.len() {
                        &left_arr[i]
                    } else {
                        &CellValue::Empty
                    };
                    let right_val = if i < right_arr.len() {
                        &right_arr[i]
                    } else {
                        &CellValue::Empty
                    };

                    let bool_val = match self.equal(left_val, right_val) {
                        Ok(CellValue::Boolean(b)) => b,
                        Ok(_) => false, // If comparison doesn't return boolean, treat as false
                        Err(_) => false, // If comparison fails, treat as false
                    };
                    result.push(CellValue::Boolean(bool_val));
                }
                Ok(CellValue::Array(result))
            }
            _ => Ok(CellValue::Boolean(false)), // Different types are not equal
        }
    }

    fn less_than(&self, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => Ok(CellValue::Boolean(l < r)),
            (CellValue::String(l), CellValue::String(r)) => Ok(CellValue::Boolean(l < r)),
            _ => Err(FormulaError::ValueError),
        }
    }

    fn less_than_or_equal(
        &self,
        left: &CellValue,
        right: &CellValue,
    ) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => Ok(CellValue::Boolean(l <= r)),
            (CellValue::String(l), CellValue::String(r)) => Ok(CellValue::Boolean(l <= r)),
            _ => Err(FormulaError::ValueError),
        }
    }

    fn greater_than(&self, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => Ok(CellValue::Boolean(l > r)),
            (CellValue::String(l), CellValue::String(r)) => Ok(CellValue::Boolean(l > r)),
            _ => Err(FormulaError::ValueError),
        }
    }

    fn greater_than_or_equal(
        &self,
        left: &CellValue,
        right: &CellValue,
    ) -> Result<CellValue, FormulaError> {
        match (left, right) {
            (CellValue::Number(l), CellValue::Number(r)) => Ok(CellValue::Boolean(l >= r)),
            (CellValue::String(l), CellValue::String(r)) => Ok(CellValue::Boolean(l >= r)),
            _ => Err(FormulaError::ValueError),
        }
    }

    fn concat(&self, left: &CellValue, right: &CellValue) -> Result<CellValue, FormulaError> {
        match (left, right) {
            // Standard concatenation
            (CellValue::String(s1), CellValue::String(s2)) => {
                Ok(CellValue::String(format!("{}{}", s1, s2)))
            }
            (CellValue::String(s), CellValue::Number(n)) => {
                Ok(CellValue::String(format!("{}{}", s, n)))
            }
            (CellValue::String(s), CellValue::Boolean(b)) => {
                Ok(CellValue::String(format!("{}{}", s, b)))
            }
            (CellValue::String(s), CellValue::Empty) => Ok(CellValue::String(s.clone())),
            (CellValue::Number(n), CellValue::String(s)) => {
                Ok(CellValue::String(format!("{}{}", n, s)))
            }
            (CellValue::Number(n1), CellValue::Number(n2)) => {
                Ok(CellValue::String(format!("{}{}", n1, n2)))
            }
            (CellValue::Number(n), CellValue::Boolean(b)) => {
                Ok(CellValue::String(format!("{}{}", n, b)))
            }
            (CellValue::Number(n), CellValue::Empty) => Ok(CellValue::String(n.to_string())),
            (CellValue::Boolean(b), CellValue::String(s)) => {
                Ok(CellValue::String(format!("{}{}", b, s)))
            }
            (CellValue::Boolean(b), CellValue::Number(n)) => {
                Ok(CellValue::String(format!("{}{}", b, n)))
            }
            (CellValue::Boolean(b1), CellValue::Boolean(b2)) => {
                Ok(CellValue::String(format!("{}{}", b1, b2)))
            }
            (CellValue::Boolean(b), CellValue::Empty) => Ok(CellValue::String(b.to_string())),
            (CellValue::Empty, CellValue::String(s)) => Ok(CellValue::String(s.clone())),
            (CellValue::Empty, CellValue::Number(n)) => Ok(CellValue::String(n.to_string())),
            (CellValue::Empty, CellValue::Boolean(b)) => Ok(CellValue::String(b.to_string())),
            (CellValue::Empty, CellValue::Empty) => Ok(CellValue::String(String::new())),
            // Array concatenation
            (CellValue::Array(arr), CellValue::String(s)) => {
                let mut result = Vec::new();
                for val in arr {
                    match self.concat(val, &CellValue::String(s.clone())) {
                        Ok(concatenated) => result.push(concatenated),
                        Err(e) => return Err(e),
                    }
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(arr), CellValue::Number(n)) => {
                let mut result = Vec::new();
                for val in arr {
                    match self.concat(val, &CellValue::Number(*n)) {
                        Ok(concatenated) => result.push(concatenated),
                        Err(e) => return Err(e),
                    }
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(arr), CellValue::Boolean(b)) => {
                let mut result = Vec::new();
                for val in arr {
                    match self.concat(val, &CellValue::Boolean(*b)) {
                        Ok(concatenated) => result.push(concatenated),
                        Err(e) => return Err(e),
                    }
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(arr), CellValue::Empty) => {
                let mut result = Vec::new();
                for val in arr {
                    match self.concat(val, &CellValue::Empty) {
                        Ok(concatenated) => result.push(concatenated),
                        Err(e) => return Err(e),
                    }
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::String(s), CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    match self.concat(&CellValue::String(s.clone()), val) {
                        Ok(concatenated) => result.push(concatenated),
                        Err(e) => return Err(e),
                    }
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Number(n), CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    match self.concat(&CellValue::Number(*n), val) {
                        Ok(concatenated) => result.push(concatenated),
                        Err(e) => return Err(e),
                    }
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Boolean(b), CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    match self.concat(&CellValue::Boolean(*b), val) {
                        Ok(concatenated) => result.push(concatenated),
                        Err(e) => return Err(e),
                    }
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Empty, CellValue::Array(arr)) => {
                let mut result = Vec::new();
                for val in arr {
                    match self.concat(&CellValue::Empty, val) {
                        Ok(concatenated) => result.push(concatenated),
                        Err(e) => return Err(e),
                    }
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(left_arr), CellValue::Array(right_arr)) => {
                // Element-wise concatenation
                let mut result = Vec::new();
                let max_len = std::cmp::max(left_arr.len(), right_arr.len());

                for i in 0..max_len {
                    let left_val = if i < left_arr.len() {
                        &left_arr[i]
                    } else {
                        &CellValue::Empty
                    };
                    let right_val = if i < right_arr.len() {
                        &right_arr[i]
                    } else {
                        &CellValue::Empty
                    };

                    match self.concat(left_val, right_val) {
                        Ok(concatenated) => result.push(concatenated),
                        Err(e) => return Err(e),
                    }
                }
                Ok(CellValue::Array(result))
            }
            (CellValue::Error(e), _) => Err(e.clone()),
            (_, CellValue::Error(e)) => Err(e.clone()),
            _ => Err(FormulaError::ValueError),
        }
    }
}

impl From<CellValue> for Result<CellValue, FormulaError> {
    fn from(val: CellValue) -> Self {
        match val {
            CellValue::Error(e) => Err(e),
            _ => Ok(val),
        }
    }
}
