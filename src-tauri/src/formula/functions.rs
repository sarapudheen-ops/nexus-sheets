use super::dependency::parse_cell_ref;
use super::error::FormulaError;
use super::value::CellValue;
use super::evaluator::{Evaluator, ExprNode};
use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum FunctionCategory {
    Math,
    Statistical,
    Text,
    DateTime,
    Lookup,
    Logical,
    Financial,
    Database,
    Information,
}

pub type FunctionImpl = fn(
    &FunctionRegistry,
    &[ExprNode],
    &HashMap<String, CellValue>,
    &mut Evaluator,
) -> Result<CellValue, FormulaError>;

#[derive(Clone)]
pub struct FunctionMetadata {
    pub name: String,
    pub category: FunctionCategory,
    pub min_args: usize,
    pub max_args: Option<usize>, // None means unlimited
    #[allow(dead_code)]
    pub implementation: FunctionImpl,
}

// Serializable version of function metadata for UI/commands
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionInfo {
    pub name: String,
    pub category: FunctionCategory,
    pub min_args: usize,
    pub max_args: Option<usize>,
}

#[derive(Clone)]
pub struct FunctionRegistry {
    functions: HashMap<String, FunctionMetadata>,
}

impl FunctionRegistry {
    pub fn new() -> Self {
        let mut registry = FunctionRegistry {
            functions: HashMap::new(),
        };

        // Register all functions
        registry.register_math_functions();

        registry
    }

    pub fn register(
        &mut self,
        name: &str,
        category: FunctionCategory,
        min_args: usize,
        max_args: Option<usize>,
        implementation: FunctionImpl,
    ) {
        let metadata = FunctionMetadata {
            name: name.to_uppercase(),
            category,
            min_args,
            max_args,
            implementation,
        };
        self.functions.insert(name.to_uppercase(), metadata);
    }

    #[allow(dead_code)]
    pub fn call(
        &self,
        name: &str,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let name_upper = name.to_uppercase();

        match self.functions.get(&name_upper) {
            Some(metadata) => {
                // Validate argument count
                if args.len() < metadata.min_args {
                    return Err(FormulaError::ValueError);
                }
                if let Some(max) = metadata.max_args {
                    if args.len() > max {
                        return Err(FormulaError::ValueError);
                    }
                }

                // Call the function implementation
                (metadata.implementation)(self, args, cell_values, evaluator)
            }
            None => Err(FormulaError::NameError),
        }
    }

    pub fn get_function_metadata(&self, name: &str) -> Option<&FunctionMetadata> {
        self.functions.get(&name.to_uppercase())
    }

    #[allow(dead_code)]
    pub fn list_functions_by_category(&self, category: FunctionCategory) -> Vec<&str> {
        self.functions
            .values()
            .filter(|f| f.category == category)
            .map(|f| f.name.as_str())
            .collect()
    }

    fn register_math_functions(&mut self) {
        self.register("SUM", FunctionCategory::Math, 1, None, Self::sum);
        self.register("AVERAGE", FunctionCategory::Math, 1, None, Self::average);
        self.register("MIN", FunctionCategory::Math, 1, None, Self::min);
        self.register("MAX", FunctionCategory::Math, 1, None, Self::max);
        self.register("COUNT", FunctionCategory::Math, 1, None, Self::count);
        self.register("COUNTA", FunctionCategory::Math, 1, None, Self::counta);
        self.register(
            "COUNTBLANK",
            FunctionCategory::Math,
            1,
            None,
            Self::countblank,
        );

        // Rounding functions
        self.register("ROUND", FunctionCategory::Math, 2, Some(2), Self::round);
        self.register("ROUNDUP", FunctionCategory::Math, 2, Some(2), Self::roundup);
        self.register(
            "ROUNDDOWN",
            FunctionCategory::Math,
            2,
            Some(2),
            Self::rounddown,
        );
        self.register("CEILING", FunctionCategory::Math, 1, Some(2), Self::ceiling);
        self.register("FLOOR", FunctionCategory::Math, 1, Some(2), Self::floor);
        self.register("TRUNC", FunctionCategory::Math, 1, Some(2), Self::trunc);

        // Statistical functions
        self.register(
            "MEDIAN",
            FunctionCategory::Statistical,
            1,
            None,
            Self::median,
        );
        self.register("MODE", FunctionCategory::Statistical, 1, None, Self::mode);
        self.register("STDEV", FunctionCategory::Statistical, 1, None, Self::stdev);
        self.register("VAR", FunctionCategory::Statistical, 1, None, Self::var);
        self.register(
            "PERCENTILE",
            FunctionCategory::Statistical,
            2,
            Some(2),
            Self::percentile,
        );
        self.register(
            "QUARTILE",
            FunctionCategory::Statistical,
            2,
            Some(2),
            Self::quartile,
        );

        // Trigonometric functions
        self.register("SIN", FunctionCategory::Math, 1, Some(1), Self::sin);
        self.register("COS", FunctionCategory::Math, 1, Some(1), Self::cos);
        self.register("TAN", FunctionCategory::Math, 1, Some(1), Self::tan);
        self.register("ASIN", FunctionCategory::Math, 1, Some(1), Self::asin);
        self.register("ACOS", FunctionCategory::Math, 1, Some(1), Self::acos);
        self.register("ATAN", FunctionCategory::Math, 1, Some(1), Self::atan);
        self.register("ATAN2", FunctionCategory::Math, 2, Some(2), Self::atan2);

        // Logarithmic and exponential functions
        self.register("LOG", FunctionCategory::Math, 1, Some(2), Self::log);
        self.register("LOG10", FunctionCategory::Math, 1, Some(1), Self::log10);
        self.register("LN", FunctionCategory::Math, 1, Some(1), Self::ln);
        self.register("EXP", FunctionCategory::Math, 1, Some(1), Self::exp);
        self.register("POWER", FunctionCategory::Math, 2, Some(2), Self::power_fn);
        self.register("SQRT", FunctionCategory::Math, 1, Some(1), Self::sqrt);
        self.register("ABS", FunctionCategory::Math, 1, Some(1), Self::abs);
        self.register("SIGN", FunctionCategory::Math, 1, Some(1), Self::sign);

        // Random functions
        self.register("RAND", FunctionCategory::Math, 0, Some(0), Self::rand);
        self.register(
            "RANDBETWEEN",
            FunctionCategory::Math,
            2,
            Some(2),
            Self::randbetween,
        );

        // Register text functions
        self.register_text_functions();

        // Register date/time functions
        self.register_datetime_functions();

        // Register lookup and reference functions
        self.register_lookup_functions();

        // Register logical and conditional functions
        self.register_logical_functions();

        // Register financial functions
        self.register_financial_functions();

        // Register database functions
        self.register_database_functions();
        
        // Register array functions
        self.register_array_functions();
    }

    fn register_text_functions(&mut self) {
        // Text extraction functions
        self.register("LEFT", FunctionCategory::Text, 1, Some(2), Self::left);
        self.register("RIGHT", FunctionCategory::Text, 1, Some(2), Self::right);
        self.register("MID", FunctionCategory::Text, 3, Some(3), Self::mid);
        self.register("LEN", FunctionCategory::Text, 1, Some(1), Self::len);

        // Text search and transformation functions
        self.register("FIND", FunctionCategory::Text, 2, Some(3), Self::find);
        self.register("SEARCH", FunctionCategory::Text, 2, Some(3), Self::search);
        self.register("UPPER", FunctionCategory::Text, 1, Some(1), Self::upper);
        self.register("LOWER", FunctionCategory::Text, 1, Some(1), Self::lower);
        self.register("PROPER", FunctionCategory::Text, 1, Some(1), Self::proper);
        self.register("TRIM", FunctionCategory::Text, 1, Some(1), Self::trim);

        // Text combination and manipulation functions
        self.register(
            "CONCATENATE",
            FunctionCategory::Text,
            1,
            None,
            Self::concatenate,
        );
        self.register("CONCAT", FunctionCategory::Text, 1, None, Self::concat_fn);
        self.register("TEXTJOIN", FunctionCategory::Text, 3, None, Self::textjoin);
        self.register(
            "SUBSTITUTE",
            FunctionCategory::Text,
            3,
            Some(4),
            Self::substitute,
        );
        self.register("REPLACE", FunctionCategory::Text, 4, Some(4), Self::replace);
        self.register("TEXT", FunctionCategory::Text, 2, Some(2), Self::text);
        self.register("VALUE", FunctionCategory::Text, 1, Some(1), Self::value);
    }

    // Helper function to collect all numeric values from arguments
    fn collect_numbers(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<Vec<f64>, FormulaError> {
        let mut numbers = Vec::new();

        for arg in args {
            match arg {
                ExprNode::Range(start, end) => {
                    let values = self.expand_range(start, end, cell_values)?;
                    for val in values {
                        if let CellValue::Number(n) = val {
                            numbers.push(n);
                        }
                    }
                }
                _ => {
                    let val = evaluator.evaluate(arg, cell_values)?;
                    if let CellValue::Number(n) = val {
                        numbers.push(n);
                    }
                }
            }
        }

        Ok(numbers)
    }

    // Helper function to collect all values (for COUNTA)
    fn collect_all_values(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<Vec<CellValue>, FormulaError> {
        let mut values = Vec::new();

        for arg in args {
            match arg {
                ExprNode::Range(start, end) => {
                    let range_values = self.expand_range(start, end, cell_values)?;
                    values.extend(range_values);
                }
                _ => {
                    let val = evaluator.evaluate(arg, cell_values)?;
                    values.push(val);
                }
            }
        }

        Ok(values)
    }

    fn sum(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let numbers = self.collect_numbers(args, cell_values, evaluator)?;
        let total: f64 = numbers.iter().sum();
        Ok(CellValue::Number(total))
    }

    fn average(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let numbers = self.collect_numbers(args, cell_values, evaluator)?;

        if numbers.is_empty() {
            return Err(FormulaError::DivByZero);
        }

        let sum: f64 = numbers.iter().sum();
        let avg = sum / numbers.len() as f64;
        Ok(CellValue::Number(avg))
    }

    fn min(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let numbers = self.collect_numbers(args, cell_values, evaluator)?;

        if numbers.is_empty() {
            return Ok(CellValue::Number(0.0));
        }

        let min_val = numbers.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        Ok(CellValue::Number(min_val))
    }

    fn max(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let numbers = self.collect_numbers(args, cell_values, evaluator)?;

        if numbers.is_empty() {
            return Ok(CellValue::Number(0.0));
        }

        let max_val = numbers.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        Ok(CellValue::Number(max_val))
    }

    fn count(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let numbers = self.collect_numbers(args, cell_values, evaluator)?;
        Ok(CellValue::Number(numbers.len() as f64))
    }

    fn counta(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let values = self.collect_all_values(args, cell_values, evaluator)?;
        let count = values
            .iter()
            .filter(|v| !matches!(v, CellValue::Empty))
            .count();
        Ok(CellValue::Number(count as f64))
    }

    fn countblank(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let values = self.collect_all_values(args, cell_values, evaluator)?;
        let count = values
            .iter()
            .filter(|v| matches!(v, CellValue::Empty))
            .count();
        Ok(CellValue::Number(count as f64))
    }

    fn round(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let digits = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(d) => d as i32,
            _ => return Err(FormulaError::ValueError),
        };

        let multiplier = 10_f64.powi(digits);
        let rounded = (number * multiplier).round() / multiplier;
        Ok(CellValue::Number(rounded))
    }

    fn roundup(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let digits = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(d) => d as i32,
            _ => return Err(FormulaError::ValueError),
        };

        let multiplier = 10_f64.powi(digits);
        let rounded = (number * multiplier).ceil() / multiplier;
        Ok(CellValue::Number(rounded))
    }

    fn rounddown(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let digits = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(d) => d as i32,
            _ => return Err(FormulaError::ValueError),
        };

        let multiplier = 10_f64.powi(digits);
        let rounded = (number * multiplier).floor() / multiplier;
        Ok(CellValue::Number(rounded))
    }

    fn ceiling(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let significance = if args.len() > 1 {
            match evaluator.evaluate(&args[1], cell_values)? {
                CellValue::Number(s) => s,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1.0
        };

        if significance == 0.0 {
            return Err(FormulaError::DivByZero);
        }

        let result = (number / significance).ceil() * significance;
        Ok(CellValue::Number(result))
    }

    fn floor(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let significance = if args.len() > 1 {
            match evaluator.evaluate(&args[1], cell_values)? {
                CellValue::Number(s) => s,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1.0
        };

        if significance == 0.0 {
            return Err(FormulaError::DivByZero);
        }

        let result = (number / significance).floor() * significance;
        Ok(CellValue::Number(result))
    }

    fn trunc(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let digits = if args.len() > 1 {
            match evaluator.evaluate(&args[1], cell_values)? {
                CellValue::Number(d) => d as i32,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0
        };

        let multiplier = 10_f64.powi(digits);
        let truncated = (number * multiplier).trunc() / multiplier;
        Ok(CellValue::Number(truncated))
    }

    fn median(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let mut numbers = self.collect_numbers(args, cell_values, evaluator)?;

        if numbers.is_empty() {
            return Err(FormulaError::NumError);
        }

        numbers.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let len = numbers.len();
        let median = if len % 2 == 0 {
            (numbers[len / 2 - 1] + numbers[len / 2]) / 2.0
        } else {
            numbers[len / 2]
        };

        Ok(CellValue::Number(median))
    }

    fn mode(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let numbers = self.collect_numbers(args, cell_values, evaluator)?;

        if numbers.is_empty() {
            return Err(FormulaError::NumError);
        }

        let mut frequency_map: HashMap<String, (f64, usize)> = HashMap::new();

        for &num in &numbers {
            let key = format!("{:.10}", num); // Use string key to handle floating point comparison
            frequency_map
                .entry(key)
                .and_modify(|(_, count)| *count += 1)
                .or_insert((num, 1));
        }

        let mode = frequency_map
            .values()
            .max_by_key(|(_, count)| count)
            .map(|(val, _)| *val);

        match mode {
            Some(m) => Ok(CellValue::Number(m)),
            None => Err(FormulaError::NumError),
        }
    }

    fn stdev(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let numbers = self.collect_numbers(args, cell_values, evaluator)?;

        if numbers.len() < 2 {
            return Err(FormulaError::DivByZero);
        }

        let mean: f64 = numbers.iter().sum::<f64>() / numbers.len() as f64;
        let variance: f64 =
            numbers.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / (numbers.len() - 1) as f64;

        Ok(CellValue::Number(variance.sqrt()))
    }

    fn var(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let numbers = self.collect_numbers(args, cell_values, evaluator)?;

        if numbers.len() < 2 {
            return Err(FormulaError::DivByZero);
        }

        let mean: f64 = numbers.iter().sum::<f64>() / numbers.len() as f64;
        let variance: f64 =
            numbers.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / (numbers.len() - 1) as f64;

        Ok(CellValue::Number(variance))
    }

    fn percentile(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let mut numbers = self.collect_numbers(&args[0..1], cell_values, evaluator)?;

        if numbers.is_empty() {
            return Err(FormulaError::NumError);
        }

        let k = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        if k < 0.0 || k > 1.0 {
            return Err(FormulaError::NumError);
        }

        numbers.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let index = k * (numbers.len() - 1) as f64;
        let lower = index.floor() as usize;
        let upper = index.ceil() as usize;
        let fraction = index - lower as f64;

        let result = if lower == upper {
            numbers[lower]
        } else {
            numbers[lower] * (1.0 - fraction) + numbers[upper] * fraction
        };

        Ok(CellValue::Number(result))
    }

    fn quartile(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let quart = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n as i32,
            _ => return Err(FormulaError::ValueError),
        };

        if quart < 0 || quart > 4 {
            return Err(FormulaError::NumError);
        }

        let k = match quart {
            0 => 0.0,
            1 => 0.25,
            2 => 0.5,
            3 => 0.75,
            4 => 1.0,
            _ => return Err(FormulaError::NumError),
        };

        // Reuse percentile logic
        let percentile_args = vec![args[0].clone(), ExprNode::Number(k)];
        self.percentile(&percentile_args, cell_values, evaluator)
    }

    // Trigonometric functions
    fn sin(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };
        Ok(CellValue::Number(number.sin()))
    }

    fn cos(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };
        Ok(CellValue::Number(number.cos()))
    }

    fn tan(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };
        Ok(CellValue::Number(number.tan()))
    }

    fn asin(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        if number < -1.0 || number > 1.0 {
            return Err(FormulaError::NumError);
        }

        Ok(CellValue::Number(number.asin()))
    }

    fn acos(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        if number < -1.0 || number > 1.0 {
            return Err(FormulaError::NumError);
        }

        Ok(CellValue::Number(number.acos()))
    }

    fn atan(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };
        Ok(CellValue::Number(number.atan()))
    }

    fn atan2(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let x = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let y = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        Ok(CellValue::Number(y.atan2(x)))
    }

    // Logarithmic and exponential functions
    fn log(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        if number <= 0.0 {
            return Err(FormulaError::NumError);
        }

        let base = if args.len() > 1 {
            match evaluator.evaluate(&args[1], cell_values)? {
                CellValue::Number(b) => b,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            10.0
        };

        if base <= 0.0 || base == 1.0 {
            return Err(FormulaError::NumError);
        }

        Ok(CellValue::Number(number.log(base)))
    }

    fn log10(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        if number <= 0.0 {
            return Err(FormulaError::NumError);
        }

        Ok(CellValue::Number(number.log10()))
    }

    fn ln(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        if number <= 0.0 {
            return Err(FormulaError::NumError);
        }

        Ok(CellValue::Number(number.ln()))
    }

    fn exp(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };
        Ok(CellValue::Number(number.exp()))
    }

    fn power_fn(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let base = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let exponent = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let result = base.powf(exponent);

        if result.is_nan() || result.is_infinite() {
            return Err(FormulaError::NumError);
        }

        Ok(CellValue::Number(result))
    }

    fn sqrt(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        if number < 0.0 {
            return Err(FormulaError::NumError);
        }

        Ok(CellValue::Number(number.sqrt()))
    }

    fn abs(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };
        Ok(CellValue::Number(number.abs()))
    }

    fn sign(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let number = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let sign = if number > 0.0 {
            1.0
        } else if number < 0.0 {
            -1.0
        } else {
            0.0
        };

        Ok(CellValue::Number(sign))
    }

    fn rand(
        &self,
        _args: &[ExprNode],
        _cell_values: &HashMap<String, CellValue>,
        _evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hash, Hasher};

        // Simple pseudo-random number generator using system time
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let mut hasher = RandomState::new().build_hasher();
        now.hash(&mut hasher);
        let hash = hasher.finish();

        let random = (hash as f64) / (u64::MAX as f64);
        Ok(CellValue::Number(random))
    }

    fn randbetween(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let bottom = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n as i64,
            _ => return Err(FormulaError::ValueError),
        };

        let top = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n as i64,
            _ => return Err(FormulaError::ValueError),
        };

        if bottom > top {
            return Err(FormulaError::NumError);
        }

        // Generate random number using similar approach as RAND
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hash, Hasher};

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let mut hasher = RandomState::new().build_hasher();
        now.hash(&mut hasher);
        let hash = hasher.finish();

        let range = (top - bottom + 1) as u64;
        let random = bottom + ((hash % range) as i64);

        Ok(CellValue::Number(random as f64))
    }

    // Helper to convert CellValue to string
    fn to_string_value(&self, val: &CellValue) -> String {
        match val {
            CellValue::String(s) => s.clone(),
            CellValue::Number(n) => n.to_string(),
            CellValue::Boolean(b) => b.to_string(),
            CellValue::Empty => String::new(),
            CellValue::Error(_) => String::new(),
            CellValue::Array(arr) => format!("{:?}", arr), // Convert array to string representation
        }
    }

    // Text extraction functions
    fn left(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::String(s) => s,
            CellValue::Number(n) => n.to_string(),
            CellValue::Empty => String::new(),
            _ => return Err(FormulaError::ValueError),
        };

        let num_chars = if args.len() > 1 {
            match evaluator.evaluate(&args[1], cell_values)? {
                CellValue::Number(n) => {
                    if n < 0.0 {
                        return Err(FormulaError::ValueError);
                    }
                    n as usize
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1
        };

        // Handle UTF-8 characters properly
        let chars: Vec<char> = text.chars().collect();
        let result: String = chars.iter().take(num_chars).collect();

        Ok(CellValue::String(result))
    }

    fn right(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::String(s) => s,
            CellValue::Number(n) => n.to_string(),
            CellValue::Empty => String::new(),
            _ => return Err(FormulaError::ValueError),
        };

        let num_chars = if args.len() > 1 {
            match evaluator.evaluate(&args[1], cell_values)? {
                CellValue::Number(n) => {
                    if n < 0.0 {
                        return Err(FormulaError::ValueError);
                    }
                    n as usize
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1
        };

        // Handle UTF-8 characters properly
        let chars: Vec<char> = text.chars().collect();
        let start = if chars.len() > num_chars {
            chars.len() - num_chars
        } else {
            0
        };
        let result: String = chars.iter().skip(start).collect();

        Ok(CellValue::String(result))
    }

    fn mid(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::String(s) => s,
            CellValue::Number(n) => n.to_string(),
            CellValue::Empty => String::new(),
            _ => return Err(FormulaError::ValueError),
        };

        let start_pos = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => {
                if n < 1.0 {
                    return Err(FormulaError::ValueError);
                }
                (n as usize).saturating_sub(1) // Convert to 0-based index
            }
            _ => return Err(FormulaError::ValueError),
        };

        let num_chars = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => {
                if n < 0.0 {
                    return Err(FormulaError::ValueError);
                }
                n as usize
            }
            _ => return Err(FormulaError::ValueError),
        };

        // Handle UTF-8 characters properly
        let chars: Vec<char> = text.chars().collect();
        let result: String = chars.iter().skip(start_pos).take(num_chars).collect();

        Ok(CellValue::String(result))
    }

    fn len(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::String(s) => s,
            CellValue::Number(n) => n.to_string(),
            CellValue::Empty => String::new(),
            _ => return Err(FormulaError::ValueError),
        };

        // Count UTF-8 characters, not bytes
        let length = text.chars().count();
        Ok(CellValue::Number(length as f64))
    }

    // Text search and transformation functions
    fn find(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let find_text =
            self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);
        let within_text =
            self.to_string_value(&evaluator.evaluate(&args[1], cell_values)?);

        let start_pos = if args.len() > 2 {
            match evaluator.evaluate(&args[2], cell_values)? {
                CellValue::Number(n) => {
                    if n < 1.0 {
                        return Err(FormulaError::ValueError);
                    }
                    (n as usize).saturating_sub(1)
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0
        };

        // FIND is case-sensitive
        let chars: Vec<char> = within_text.chars().collect();
        let search_text: String = chars.iter().skip(start_pos).collect();

        match search_text.find(&find_text) {
            Some(pos) => {
                // Convert byte position to character position and add start_pos
                let char_pos = search_text[..pos].chars().count() + start_pos + 1; // 1-based
                Ok(CellValue::Number(char_pos as f64))
            }
            None => Err(FormulaError::ValueError),
        }
    }

    fn search(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let find_text =
            self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);
        let within_text =
            self.to_string_value(&evaluator.evaluate(&args[1], cell_values)?);

        let start_pos = if args.len() > 2 {
            match evaluator.evaluate(&args[2], cell_values)? {
                CellValue::Number(n) => {
                    if n < 1.0 {
                        return Err(FormulaError::ValueError);
                    }
                    (n as usize).saturating_sub(1)
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0
        };

        // SEARCH is case-insensitive
        let chars: Vec<char> = within_text.chars().collect();
        let search_text: String = chars.iter().skip(start_pos).collect();
        let search_lower = search_text.to_lowercase();
        let find_lower = find_text.to_lowercase();

        match search_lower.find(&find_lower) {
            Some(pos) => {
                let char_pos = search_text[..pos].chars().count() + start_pos + 1; // 1-based
                Ok(CellValue::Number(char_pos as f64))
            }
            None => Err(FormulaError::ValueError),
        }
    }

    fn upper(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);
        Ok(CellValue::String(text.to_uppercase()))
    }

    fn lower(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);
        Ok(CellValue::String(text.to_lowercase()))
    }

    fn proper(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);

        let mut result = String::new();
        let mut capitalize_next = true;

        for ch in text.chars() {
            if ch.is_alphabetic() {
                if capitalize_next {
                    result.push_str(&ch.to_uppercase().to_string());
                    capitalize_next = false;
                } else {
                    result.push_str(&ch.to_lowercase().to_string());
                }
            } else {
                result.push(ch);
                capitalize_next = true;
            }
        }

        Ok(CellValue::String(result))
    }

    fn trim(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);

        // Trim leading and trailing spaces, and reduce multiple spaces to single space
        let words: Vec<&str> = text.split_whitespace().collect();
        let result = words.join(" ");

        Ok(CellValue::String(result))
    }

    // Text combination and manipulation functions
    fn concatenate(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let mut result = String::new();

        for arg in args {
            let val = evaluator.evaluate(arg, cell_values)?;
            result.push_str(&self.to_string_value(&val));
        }

        Ok(CellValue::String(result))
    }

    fn concat_fn(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        // CONCAT is similar to CONCATENATE but can handle ranges
        let mut result = String::new();

        for arg in args {
            match arg {
                ExprNode::Range(start, end) => {
                    let values = self.expand_range(start, end, cell_values)?;
                    for val in values {
                        result.push_str(&self.to_string_value(&val));
                    }
                }
                _ => {
                    let val = evaluator.evaluate(arg, cell_values)?;
                    result.push_str(&self.to_string_value(&val));
                }
            }
        }

        Ok(CellValue::String(result))
    }

    fn textjoin(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.len() < 3 {
            return Err(FormulaError::ValueError);
        }

        let delimiter =
            self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);

        let ignore_empty = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Boolean(b) => b,
            CellValue::Number(n) => n != 0.0,
            _ => false,
        };

        let mut parts = Vec::new();

        for arg in &args[2..] {
            match arg {
                ExprNode::Range(start, end) => {
                    let values = self.expand_range(start, end, cell_values)?;
                    for val in values {
                        let text = self.to_string_value(&val);
                        if !ignore_empty || !text.is_empty() {
                            parts.push(text);
                        }
                    }
                }
                _ => {
                    let val = evaluator.evaluate(arg, cell_values)?;
                    let text = self.to_string_value(&val);
                    if !ignore_empty || !text.is_empty() {
                        parts.push(text);
                    }
                }
            }
        }

        Ok(CellValue::String(parts.join(&delimiter)))
    }

    fn substitute(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);
        let old_text =
            self.to_string_value(&evaluator.evaluate(&args[1], cell_values)?);
        let new_text =
            self.to_string_value(&evaluator.evaluate(&args[2], cell_values)?);

        let instance_num = if args.len() > 3 {
            match evaluator.evaluate(&args[3], cell_values)? {
                CellValue::Number(n) => {
                    if n < 1.0 {
                        return Err(FormulaError::ValueError);
                    }
                    Some(n as usize)
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            None
        };

        let result = if let Some(instance) = instance_num {
            // Replace only the specified instance
            let mut count = 0;
            let mut result = String::new();
            let mut remaining = text.as_str();

            while let Some(pos) = remaining.find(&old_text) {
                count += 1;
                result.push_str(&remaining[..pos]);

                if count == instance {
                    result.push_str(&new_text);
                } else {
                    result.push_str(&old_text);
                }

                remaining = &remaining[pos + old_text.len()..];
            }
            result.push_str(remaining);
            result
        } else {
            // Replace all instances
            text.replace(&old_text, &new_text)
        };

        Ok(CellValue::String(result))
    }

    fn replace(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let old_text =
            self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);

        let start_pos = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => {
                if n < 1.0 {
                    return Err(FormulaError::ValueError);
                }
                (n as usize).saturating_sub(1) // Convert to 0-based
            }
            _ => return Err(FormulaError::ValueError),
        };

        let num_chars = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => {
                if n < 0.0 {
                    return Err(FormulaError::ValueError);
                }
                n as usize
            }
            _ => return Err(FormulaError::ValueError),
        };

        let new_text =
            self.to_string_value(&evaluator.evaluate(&args[3], cell_values)?);

        // Handle UTF-8 characters properly
        let chars: Vec<char> = old_text.chars().collect();

        let mut result = String::new();
        result.extend(chars.iter().take(start_pos));
        result.push_str(&new_text);
        result.extend(chars.iter().skip(start_pos + num_chars));

        Ok(CellValue::String(result))
    }

    fn text(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let value = evaluator.evaluate(&args[0], cell_values)?;
        let format =
            self.to_string_value(&evaluator.evaluate(&args[1], cell_values)?);

        // Simple format implementation - just handle basic number formatting
        let result = match value {
            CellValue::Number(n) => {
                // Basic format patterns
                if format.contains("0.00") {
                    format!("{:.2}", n)
                } else if format.contains("0.0") {
                    format!("{:.1}", n)
                } else if format.contains("0") {
                    format!("{:.0}", n)
                } else {
                    n.to_string()
                }
            }
            _ => self.to_string_value(&value),
        };

        Ok(CellValue::String(result))
    }

    fn value(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let text = self.to_string_value(&evaluator.evaluate(&args[0], cell_values)?);

        // Try to parse as number
        match text.trim().parse::<f64>() {
            Ok(n) => Ok(CellValue::Number(n)),
            Err(_) => Err(FormulaError::ValueError),
        }
    }

    fn register_datetime_functions(&mut self) {
        // Date creation functions
        self.register("DATE", FunctionCategory::DateTime, 3, Some(3), Self::date);
        self.register("TODAY", FunctionCategory::DateTime, 0, Some(0), Self::today);
        self.register("NOW", FunctionCategory::DateTime, 0, Some(0), Self::now);

        // Date extraction functions
        self.register("YEAR", FunctionCategory::DateTime, 1, Some(1), Self::year);
        self.register("MONTH", FunctionCategory::DateTime, 1, Some(1), Self::month);
        self.register("DAY", FunctionCategory::DateTime, 1, Some(1), Self::day);
        self.register(
            "WEEKDAY",
            FunctionCategory::DateTime,
            1,
            Some(2),
            Self::weekday,
        );

        // Time functions
        self.register("TIME", FunctionCategory::DateTime, 3, Some(3), Self::time);
        self.register("HOUR", FunctionCategory::DateTime, 1, Some(1), Self::hour);
        self.register(
            "MINUTE",
            FunctionCategory::DateTime,
            1,
            Some(1),
            Self::minute,
        );
        self.register(
            "SECOND",
            FunctionCategory::DateTime,
            1,
            Some(1),
            Self::second,
        );

        // Date arithmetic functions
        self.register("DAYS", FunctionCategory::DateTime, 2, Some(2), Self::days);
        self.register(
            "DATEDIF",
            FunctionCategory::DateTime,
            3,
            Some(3),
            Self::datedif,
        );
        self.register(
            "NETWORKDAYS",
            FunctionCategory::DateTime,
            2,
            Some(3),
            Self::networkdays,
        );
    }

    // Helper: Convert Excel serial date to NaiveDate
    // Excel dates are stored as days since 1900-01-01 (with 1900 incorrectly treated as leap year)
    fn serial_to_date(&self, serial: f64) -> Result<NaiveDate, FormulaError> {
        if serial < 0.0 {
            return Err(FormulaError::NumError);
        }

        // Excel epoch is 1900-01-01, but Excel incorrectly treats 1900 as a leap year
        // Serial 1 = 1900-01-01, Serial 60 = 1900-02-29 (non-existent), Serial 61 = 1900-03-01
        let days = if serial >= 60.0 {
            serial as i64 - 1 // Adjust for Excel's leap year bug
        } else {
            serial as i64
        };

        NaiveDate::from_ymd_opt(1899, 12, 31)
            .and_then(|base| base.checked_add_signed(chrono::Duration::days(days)))
            .ok_or(FormulaError::NumError)
    }

    // Helper: Convert NaiveDate to Excel serial date
    fn date_to_serial(&self, date: NaiveDate) -> f64 {
        let base = NaiveDate::from_ymd_opt(1899, 12, 31).unwrap();
        let days = date.signed_duration_since(base).num_days();

        // Adjust for Excel's leap year bug
        if days >= 60 {
            (days + 1) as f64
        } else {
            days as f64
        }
    }

    // Helper: Convert Excel serial datetime to NaiveDateTime
    fn serial_to_datetime(&self, serial: f64) -> Result<NaiveDateTime, FormulaError> {
        let date_part = serial.floor();
        let time_part = serial - date_part;

        let date = self.serial_to_date(date_part)?;
        let seconds = (time_part * 86400.0).round() as i64;

        date.and_hms_opt(0, 0, 0)
            .and_then(|dt| dt.checked_add_signed(chrono::Duration::seconds(seconds)))
            .ok_or(FormulaError::NumError)
    }

    // Helper: Convert NaiveDateTime to Excel serial
    fn datetime_to_serial(&self, datetime: NaiveDateTime) -> f64 {
        let date_serial = self.date_to_serial(datetime.date());
        let time_fraction = (datetime.hour() as f64 * 3600.0
            + datetime.minute() as f64 * 60.0
            + datetime.second() as f64)
            / 86400.0;
        date_serial + time_fraction
    }

    // DATE(year, month, day) - Creates a date value
    fn date(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let year = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n as i32,
            _ => return Err(FormulaError::ValueError),
        };

        let month = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n as u32,
            _ => return Err(FormulaError::ValueError),
        };

        let day = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n as u32,
            _ => return Err(FormulaError::ValueError),
        };

        // Handle year values 0-1899 (Excel compatibility)
        let actual_year = if year < 1900 { 1900 + year } else { year };

        match NaiveDate::from_ymd_opt(actual_year, month, day) {
            Some(date) => Ok(CellValue::Number(self.date_to_serial(date))),
            None => Err(FormulaError::NumError),
        }
    }

    // TODAY() - Returns current date
    fn today(
        &self,
        _args: &[ExprNode],
        _cell_values: &HashMap<String, CellValue>,
        _evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let today = Local::now().date_naive();
        Ok(CellValue::Number(self.date_to_serial(today)))
    }

    // NOW() - Returns current date and time
    fn now(
        &self,
        _args: &[ExprNode],
        _cell_values: &HashMap<String, CellValue>,
        _evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let now = Local::now().naive_local();
        Ok(CellValue::Number(self.datetime_to_serial(now)))
    }

    // YEAR(date) - Extracts year from date
    fn year(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let date = self.serial_to_date(serial)?;
        Ok(CellValue::Number(date.year() as f64))
    }

    // MONTH(date) - Extracts month from date
    fn month(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let date = self.serial_to_date(serial)?;
        Ok(CellValue::Number(date.month() as f64))
    }

    // DAY(date) - Extracts day from date
    fn day(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let date = self.serial_to_date(serial)?;
        Ok(CellValue::Number(date.day() as f64))
    }

    // WEEKDAY(date, [return_type]) - Returns day of week (1=Sunday by default)
    fn weekday(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let return_type = if args.len() > 1 {
            match evaluator.evaluate(&args[1], cell_values)? {
                CellValue::Number(n) => n as i32,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1 // Default: 1=Sunday, 7=Saturday
        };

        let date = self.serial_to_date(serial)?;
        let weekday = date.weekday();

        let result = match return_type {
            1 => {
                // 1=Sunday, 2=Monday, ..., 7=Saturday
                match weekday {
                    Weekday::Sun => 1,
                    Weekday::Mon => 2,
                    Weekday::Tue => 3,
                    Weekday::Wed => 4,
                    Weekday::Thu => 5,
                    Weekday::Fri => 6,
                    Weekday::Sat => 7,
                }
            }
            2 => {
                // 1=Monday, 2=Tuesday, ..., 7=Sunday
                match weekday {
                    Weekday::Mon => 1,
                    Weekday::Tue => 2,
                    Weekday::Wed => 3,
                    Weekday::Thu => 4,
                    Weekday::Fri => 5,
                    Weekday::Sat => 6,
                    Weekday::Sun => 7,
                }
            }
            3 => {
                // 0=Monday, 1=Tuesday, ..., 6=Sunday
                match weekday {
                    Weekday::Mon => 0,
                    Weekday::Tue => 1,
                    Weekday::Wed => 2,
                    Weekday::Thu => 3,
                    Weekday::Fri => 4,
                    Weekday::Sat => 5,
                    Weekday::Sun => 6,
                }
            }
            _ => return Err(FormulaError::NumError),
        };

        Ok(CellValue::Number(result as f64))
    }

    // TIME(hour, minute, second) - Creates a time value
    fn time(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let hour = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => {
                if n < 0.0 || n >= 24.0 {
                    return Err(FormulaError::NumError);
                }
                n as u32
            }
            _ => return Err(FormulaError::ValueError),
        };

        let minute = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => {
                if n < 0.0 || n >= 60.0 {
                    return Err(FormulaError::NumError);
                }
                n as u32
            }
            _ => return Err(FormulaError::ValueError),
        };

        let second = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => {
                if n < 0.0 || n >= 60.0 {
                    return Err(FormulaError::NumError);
                }
                n as u32
            }
            _ => return Err(FormulaError::ValueError),
        };

        match NaiveTime::from_hms_opt(hour, minute, second) {
            Some(time) => {
                let fraction = (time.num_seconds_from_midnight() as f64) / 86400.0;
                Ok(CellValue::Number(fraction))
            }
            None => Err(FormulaError::NumError),
        }
    }

    // HOUR(time) - Extracts hour from time
    fn hour(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let datetime = self.serial_to_datetime(serial)?;
        Ok(CellValue::Number(datetime.hour() as f64))
    }

    // MINUTE(time) - Extracts minute from time
    fn minute(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let datetime = self.serial_to_datetime(serial)?;
        Ok(CellValue::Number(datetime.minute() as f64))
    }

    // SECOND(time) - Extracts second from time
    fn second(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let datetime = self.serial_to_datetime(serial)?;
        Ok(CellValue::Number(datetime.second() as f64))
    }

    // DAYS(end_date, start_date) - Returns number of days between two dates
    fn days(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let end_serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let start_serial = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let end_date = self.serial_to_date(end_serial)?;
        let start_date = self.serial_to_date(start_serial)?;

        let days = end_date.signed_duration_since(start_date).num_days();
        Ok(CellValue::Number(days as f64))
    }

    // DATEDIF(start_date, end_date, unit) - Returns difference between dates in specified unit
    fn datedif(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let start_serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let end_serial = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let unit = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::String(s) => s.to_uppercase(),
            _ => return Err(FormulaError::ValueError),
        };

        let start_date = self.serial_to_date(start_serial)?;
        let end_date = self.serial_to_date(end_serial)?;

        if end_date < start_date {
            return Err(FormulaError::NumError);
        }

        let result = match unit.as_str() {
            "D" => {
                // Days
                end_date.signed_duration_since(start_date).num_days() as f64
            }
            "M" => {
                // Complete months
                let years = end_date.year() - start_date.year();
                let months = end_date.month() as i32 - start_date.month() as i32;
                let total_months = years * 12 + months;

                // Adjust if end day is before start day
                if end_date.day() < start_date.day() {
                    (total_months - 1) as f64
                } else {
                    total_months as f64
                }
            }
            "Y" => {
                // Complete years
                let mut years = end_date.year() - start_date.year();

                // Adjust if end month/day is before start month/day
                if end_date.month() < start_date.month()
                    || (end_date.month() == start_date.month() && end_date.day() < start_date.day())
                {
                    years -= 1;
                }

                years as f64
            }
            "MD" => {
                // Days ignoring months and years
                if end_date.day() >= start_date.day() {
                    (end_date.day() - start_date.day()) as f64
                } else {
                    // Get days in previous month
                    let prev_month = if end_date.month() == 1 {
                        NaiveDate::from_ymd_opt(end_date.year() - 1, 12, 1)
                    } else {
                        NaiveDate::from_ymd_opt(end_date.year(), end_date.month() - 1, 1)
                    };

                    if let Some(pm) = prev_month {
                        let days_in_prev = if end_date.month() == 1 {
                            31
                        } else {
                            NaiveDate::from_ymd_opt(end_date.year(), end_date.month(), 1)
                                .and_then(|d| d.pred_opt())
                                .map(|d| d.day())
                                .unwrap_or(30)
                        };
                        (days_in_prev - start_date.day() + end_date.day()) as f64
                    } else {
                        return Err(FormulaError::NumError);
                    }
                }
            }
            "YM" => {
                // Months ignoring years
                let months = if end_date.month() >= start_date.month() {
                    end_date.month() - start_date.month()
                } else {
                    12 + end_date.month() - start_date.month()
                };

                // Adjust if end day is before start day
                if end_date.day() < start_date.day() {
                    if months == 0 {
                        11.0
                    } else {
                        (months - 1) as f64
                    }
                } else {
                    months as f64
                }
            }
            "YD" => {
                // Days ignoring years
                let start_this_year =
                    NaiveDate::from_ymd_opt(end_date.year(), start_date.month(), start_date.day());

                if let Some(sty) = start_this_year {
                    if end_date >= sty {
                        end_date.signed_duration_since(sty).num_days() as f64
                    } else {
                        // Start date hasn't occurred yet this year
                        let start_last_year = NaiveDate::from_ymd_opt(
                            end_date.year() - 1,
                            start_date.month(),
                            start_date.day(),
                        )
                        .ok_or(FormulaError::NumError)?;
                        end_date.signed_duration_since(start_last_year).num_days() as f64
                    }
                } else {
                    return Err(FormulaError::NumError);
                }
            }
            _ => return Err(FormulaError::ValueError),
        };

        Ok(CellValue::Number(result))
    }

    // NETWORKDAYS(start_date, end_date, [holidays]) - Returns number of working days
    fn networkdays(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let start_serial = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let end_serial = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let start_date = self.serial_to_date(start_serial)?;
        let end_date = self.serial_to_date(end_serial)?;

        // Parse holidays if provided
        let mut holidays = std::collections::HashSet::new();
        if args.len() > 2 {
            match &args[2] {
                ExprNode::Range(start, end) => {
                    let holiday_values = self.expand_range(start, end, cell_values)?;
                    for val in holiday_values {
                        if let CellValue::Number(n) = val {
                            if let Ok(date) = self.serial_to_date(n) {
                                holidays.insert(date);
                            }
                        }
                    }
                }
                _ => {
                    let val = evaluator.evaluate(&args[2], cell_values)?;
                    if let CellValue::Number(n) = val {
                        if let Ok(date) = self.serial_to_date(n) {
                            holidays.insert(date);
                        }
                    }
                }
            }
        }

        // Count working days (Monday-Friday, excluding holidays)
        let mut count = 0;
        let mut current = start_date;
        let step = if end_date >= start_date { 1 } else { -1 };

        loop {
            let weekday = current.weekday();
            let is_weekend = weekday == Weekday::Sat || weekday == Weekday::Sun;
            let is_holiday = holidays.contains(&current);

            if !is_weekend && !is_holiday {
                count += 1;
            }

            if current == end_date {
                break;
            }

            current = if step > 0 {
                current.succ_opt().ok_or(FormulaError::NumError)?
            } else {
                current.pred_opt().ok_or(FormulaError::NumError)?
            };
        }

        Ok(CellValue::Number(count as f64))
    }

    fn register_lookup_functions(&mut self) {
        // Basic lookup functions
        self.register(
            "VLOOKUP",
            FunctionCategory::Lookup,
            3,
            Some(4),
            Self::vlookup,
        );
        self.register(
            "HLOOKUP",
            FunctionCategory::Lookup,
            3,
            Some(4),
            Self::hlookup,
        );
        self.register("LOOKUP", FunctionCategory::Lookup, 2, Some(3), Self::lookup);

        // Advanced lookup functions
        self.register("INDEX", FunctionCategory::Lookup, 2, Some(3), Self::index);
        self.register(
            "MATCH",
            FunctionCategory::Lookup,
            2,
            Some(3),
            Self::match_fn,
        );
        self.register(
            "XLOOKUP",
            FunctionCategory::Lookup,
            3,
            Some(6),
            Self::xlookup,
        );

        // Reference manipulation functions
        self.register("ROW", FunctionCategory::Lookup, 0, Some(1), Self::row);
        self.register("COLUMN", FunctionCategory::Lookup, 0, Some(1), Self::column);
        self.register("CHOOSE", FunctionCategory::Lookup, 2, None, Self::choose);
        self.register(
            "INDIRECT",
            FunctionCategory::Lookup,
            1,
            Some(2),
            Self::indirect,
        );
        self.register("OFFSET", FunctionCategory::Lookup, 3, Some(5), Self::offset);
    }

    // VLOOKUP(lookup_value, table_array, col_index_num, [range_lookup])
    // Searches for a value in the first column of a table and returns a value in the same row from another column
    fn vlookup(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let lookup_value = evaluator.evaluate(&args[0], cell_values)?;

        // Get table range
        let (table_start, table_end) = match &args[1] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let col_index = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => {
                if n < 1.0 {
                    return Err(FormulaError::ValueError);
                }
                n as usize
            }
            _ => return Err(FormulaError::ValueError),
        };

        let range_lookup = if args.len() > 3 {
            match evaluator.evaluate(&args[3], cell_values)? {
                CellValue::Boolean(b) => b,
                CellValue::Number(n) => n != 0.0,
                _ => true,
            }
        } else {
            true // Default is approximate match
        };

        // Parse table range
        let (start_col, start_row) = parse_cell_ref(&table_start.to_string())?;
        let (end_col, end_row) = parse_cell_ref(&table_end.to_string())?;

        // Validate col_index
        let num_cols = end_col - start_col + 1;
        if col_index > num_cols {
            return Err(FormulaError::InvalidRef);
        }

        // Search in first column
        let search_col = start_col;
        let return_col = start_col + col_index - 1;

        if range_lookup {
            // Approximate match - find largest value <= lookup_value
            let mut best_match_row = None;
            let mut best_match_value: Option<CellValue> = None;

            for row in start_row..=end_row {
                let cell_ref = format!("{}{}", super::dependency::col_to_letter(search_col), row);
                let cell_val = cell_values
                    .get(&cell_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                // Compare values
                let is_match = match (&lookup_value, &cell_val) {
                    (CellValue::Number(lv), CellValue::Number(cv)) => {
                        if cv <= lv {
                            let should_update = match &best_match_value {
                                None => true,
                                Some(CellValue::Number(bv)) => cv > bv,
                                _ => false,
                            };
                            if should_update {
                                best_match_value = Some(CellValue::Number(*cv));
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    }
                    (CellValue::String(lv), CellValue::String(cv)) => {
                        if cv <= lv {
                            let should_update = match &best_match_value {
                                None => true,
                                Some(CellValue::String(bv)) => cv > bv,
                                _ => false,
                            };
                            if should_update {
                                best_match_value = Some(CellValue::String(cv.clone()));
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    }
                    _ => false,
                };

                if is_match {
                    best_match_row = Some(row);
                }
            }

            if let Some(row) = best_match_row {
                let result_ref = format!("{}{}", super::dependency::col_to_letter(return_col), row);
                Ok(cell_values
                    .get(&result_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty))
            } else {
                Err(FormulaError::NA)
            }
        } else {
            // Exact match
            for row in start_row..=end_row {
                let cell_ref = format!("{}{}", super::dependency::col_to_letter(search_col), row);
                let cell_val = cell_values
                    .get(&cell_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                let is_match = match (&lookup_value, &cell_val) {
                    (CellValue::Number(lv), CellValue::Number(cv)) => {
                        (lv - cv).abs() < f64::EPSILON
                    }
                    (CellValue::String(lv), CellValue::String(cv)) => lv == cv,
                    (CellValue::Boolean(lv), CellValue::Boolean(cv)) => lv == cv,
                    _ => false,
                };

                if is_match {
                    let result_ref =
                        format!("{}{}", super::dependency::col_to_letter(return_col), row);
                    return Ok(cell_values
                        .get(&result_ref)
                        .cloned()
                        .unwrap_or(CellValue::Empty));
                }
            }

            Err(FormulaError::NA)
        }
    }

    // HLOOKUP(lookup_value, table_array, row_index_num, [range_lookup])
    // Searches for a value in the first row of a table and returns a value in the same column from another row
    fn hlookup(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let lookup_value = evaluator.evaluate(&args[0], cell_values)?;

        // Get table range
        let (table_start, table_end) = match &args[1] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let row_index = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => {
                if n < 1.0 {
                    return Err(FormulaError::ValueError);
                }
                n as usize
            }
            _ => return Err(FormulaError::ValueError),
        };

        let range_lookup = if args.len() > 3 {
            match evaluator.evaluate(&args[3], cell_values)? {
                CellValue::Boolean(b) => b,
                CellValue::Number(n) => n != 0.0,
                _ => true,
            }
        } else {
            true
        };

        // Parse table range
        let (start_col, start_row) = parse_cell_ref(&table_start.to_string())?;
        let (end_col, end_row) = parse_cell_ref(&table_end.to_string())?;

        // Validate row_index
        let num_rows = end_row - start_row + 1;
        if row_index > num_rows {
            return Err(FormulaError::InvalidRef);
        }

        // Search in first row
        let search_row = start_row;
        let return_row = start_row + row_index - 1;

        if range_lookup {
            // Approximate match
            let mut best_match_col = None;
            let mut best_match_value: Option<CellValue> = None;

            for col in start_col..=end_col {
                let cell_ref = format!("{}{}", super::dependency::col_to_letter(col), search_row);
                let cell_val = cell_values
                    .get(&cell_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                let is_match = match (&lookup_value, &cell_val) {
                    (CellValue::Number(lv), CellValue::Number(cv)) => {
                        if cv <= lv {
                            let should_update = match &best_match_value {
                                None => true,
                                Some(CellValue::Number(bv)) => cv > bv,
                                _ => false,
                            };
                            if should_update {
                                best_match_value = Some(CellValue::Number(*cv));
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    }
                    (CellValue::String(lv), CellValue::String(cv)) => {
                        if cv <= lv {
                            let should_update = match &best_match_value {
                                None => true,
                                Some(CellValue::String(bv)) => cv > bv,
                                _ => false,
                            };
                            if should_update {
                                best_match_value = Some(CellValue::String(cv.clone()));
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    }
                    _ => false,
                };

                if is_match {
                    best_match_col = Some(col);
                }
            }

            if let Some(col) = best_match_col {
                let result_ref = format!("{}{}", super::dependency::col_to_letter(col), return_row);
                Ok(cell_values
                    .get(&result_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty))
            } else {
                Err(FormulaError::NA)
            }
        } else {
            // Exact match
            for col in start_col..=end_col {
                let cell_ref = format!("{}{}", super::dependency::col_to_letter(col), search_row);
                let cell_val = cell_values
                    .get(&cell_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                let is_match = match (&lookup_value, &cell_val) {
                    (CellValue::Number(lv), CellValue::Number(cv)) => {
                        (lv - cv).abs() < f64::EPSILON
                    }
                    (CellValue::String(lv), CellValue::String(cv)) => lv == cv,
                    (CellValue::Boolean(lv), CellValue::Boolean(cv)) => lv == cv,
                    _ => false,
                };

                if is_match {
                    let result_ref =
                        format!("{}{}", super::dependency::col_to_letter(col), return_row);
                    return Ok(cell_values
                        .get(&result_ref)
                        .cloned()
                        .unwrap_or(CellValue::Empty));
                }
            }

            Err(FormulaError::NA)
        }
    }

    // LOOKUP(lookup_value, lookup_vector, [result_vector])
    // Searches for a value in a vector and returns corresponding value from result vector
    fn lookup(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let lookup_value = evaluator.evaluate(&args[0], cell_values)?;

        // Get lookup vector
        let (lookup_start, lookup_end) = match &args[1] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let (lookup_start_col, lookup_start_row) = parse_cell_ref(&lookup_start.to_string())?;
        let (lookup_end_col, lookup_end_row) = parse_cell_ref(&lookup_end.to_string())?;

        // Determine if lookup vector is horizontal or vertical
        let is_horizontal = lookup_end_row == lookup_start_row;
        let is_vertical = lookup_end_col == lookup_start_col;

        if !is_horizontal && !is_vertical {
            return Err(FormulaError::ValueError);
        }

        // Get result vector (if provided, otherwise use lookup vector)
        let (result_start, result_end) = if args.len() > 2 {
            match &args[2] {
                ExprNode::Range(start, end) => (start.clone(), end.clone()),
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            (lookup_start.clone(), lookup_end.clone())
        };

        let (result_start_col, result_start_row) = parse_cell_ref(&result_start.to_string())?;
        let (result_end_col, result_end_row) = parse_cell_ref(&result_end.to_string())?;

        // Find largest value <= lookup_value (approximate match only)
        let mut best_match_index = None;
        let mut best_match_value: Option<CellValue> = None;

        if is_vertical {
            for (idx, row) in (lookup_start_row..=lookup_end_row).enumerate() {
                let cell_ref = format!(
                    "{}{}",
                    super::dependency::col_to_letter(lookup_start_col),
                    row
                );
                let cell_val = cell_values
                    .get(&cell_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                let is_match = match (&lookup_value, &cell_val) {
                    (CellValue::Number(lv), CellValue::Number(cv)) => {
                        if cv <= lv {
                            let should_update = match &best_match_value {
                                None => true,
                                Some(CellValue::Number(bv)) => cv > bv,
                                _ => false,
                            };
                            if should_update {
                                best_match_value = Some(CellValue::Number(*cv));
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    }
                    (CellValue::String(lv), CellValue::String(cv)) => {
                        if cv <= lv {
                            let should_update = match &best_match_value {
                                None => true,
                                Some(CellValue::String(bv)) => cv > bv,
                                _ => false,
                            };
                            if should_update {
                                best_match_value = Some(CellValue::String(cv.clone()));
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    }
                    _ => false,
                };

                if is_match {
                    best_match_index = Some(idx);
                }
            }

            if let Some(idx) = best_match_index {
                let result_row = result_start_row + idx;
                let result_ref = format!(
                    "{}{}",
                    super::dependency::col_to_letter(result_start_col),
                    result_row
                );
                Ok(cell_values
                    .get(&result_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty))
            } else {
                Err(FormulaError::NA)
            }
        } else {
            // Horizontal
            for (idx, col) in (lookup_start_col..=lookup_end_col).enumerate() {
                let cell_ref = format!(
                    "{}{}",
                    super::dependency::col_to_letter(col),
                    lookup_start_row
                );
                let cell_val = cell_values
                    .get(&cell_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                let is_match = match (&lookup_value, &cell_val) {
                    (CellValue::Number(lv), CellValue::Number(cv)) => {
                        if cv <= lv {
                            let should_update = match &best_match_value {
                                None => true,
                                Some(CellValue::Number(bv)) => cv > bv,
                                _ => false,
                            };
                            if should_update {
                                best_match_value = Some(CellValue::Number(*cv));
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    }
                    (CellValue::String(lv), CellValue::String(cv)) => {
                        if cv <= lv {
                            let should_update = match &best_match_value {
                                None => true,
                                Some(CellValue::String(bv)) => cv > bv,
                                _ => false,
                            };
                            if should_update {
                                best_match_value = Some(CellValue::String(cv.clone()));
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    }
                    _ => false,
                };

                if is_match {
                    best_match_index = Some(idx);
                }
            }

            if let Some(idx) = best_match_index {
                let result_col = result_start_col + idx;
                let result_ref = format!(
                    "{}{}",
                    super::dependency::col_to_letter(result_col),
                    result_start_row
                );
                Ok(cell_values
                    .get(&result_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty))
            } else {
                Err(FormulaError::NA)
            }
        }
    }

    fn expand_range(
        &self,
        start: &super::parser::CellReference,
        end: &super::parser::CellReference,
        cell_values: &HashMap<String, CellValue>,
    ) -> Result<Vec<CellValue>, FormulaError> {
        let (start_col, start_row) = parse_cell_ref(&start.to_string())?;
        let (end_col, end_row) = parse_cell_ref(&end.to_string())?;

        let mut values = Vec::new();

        for row in start_row..=end_row {
            for col in start_col..=end_col {
                let cell_ref = format!("{}{}", super::dependency::col_to_letter(col), row);
                let val = cell_values
                    .get(&cell_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);
                values.push(val);
            }
        }

        Ok(values)
    }

    // INDEX(array, row_num, [column_num])
    // Returns a value from a table based on row and column numbers
    fn index(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        // Get array range
        let (array_start, array_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let row_num = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => {
                if n < 0.0 {
                    return Err(FormulaError::ValueError);
                }
                n as usize
            }
            _ => return Err(FormulaError::ValueError),
        };

        let col_num = if args.len() > 2 {
            match evaluator.evaluate(&args[2], cell_values)? {
                CellValue::Number(n) => {
                    if n < 0.0 {
                        return Err(FormulaError::ValueError);
                    }
                    n as usize
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1
        };

        // Parse array range
        let (start_col, start_row) = parse_cell_ref(&array_start.to_string())?;
        let (end_col, end_row) = parse_cell_ref(&array_end.to_string())?;

        // If row_num is 0, return entire column
        // If col_num is 0, return entire row
        // For now, we'll just handle single cell returns

        if row_num == 0 || col_num == 0 {
            // Would need to return a range - not supported yet
            return Err(FormulaError::ValueError);
        }

        // Calculate target cell
        let target_row = start_row + row_num - 1;
        let target_col = start_col + col_num - 1;

        // Validate bounds
        if target_row > end_row || target_col > end_col {
            return Err(FormulaError::InvalidRef);
        }

        let result_ref = format!(
            "{}{}",
            super::dependency::col_to_letter(target_col),
            target_row
        );
        Ok(cell_values
            .get(&result_ref)
            .cloned()
            .unwrap_or(CellValue::Empty))
    }

    // MATCH(lookup_value, lookup_array, [match_type])
    // Returns the relative position of an item in an array
    fn match_fn(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let lookup_value = evaluator.evaluate(&args[0], cell_values)?;

        // Get lookup array
        let (array_start, array_end) = match &args[1] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let match_type = if args.len() > 2 {
            match evaluator.evaluate(&args[2], cell_values)? {
                CellValue::Number(n) => n as i32,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1 // Default: find largest value <= lookup_value
        };

        // Parse array range
        let (start_col, start_row) = parse_cell_ref(&array_start.to_string())?;
        let (end_col, end_row) = parse_cell_ref(&array_end.to_string())?;

        // Determine if array is horizontal or vertical
        let is_horizontal = end_row == start_row;
        let is_vertical = end_col == start_col;

        if !is_horizontal && !is_vertical {
            return Err(FormulaError::ValueError);
        }

        match match_type {
            1 => {
                // Find largest value <= lookup_value (assumes sorted ascending)
                let mut best_match_index = None;
                let mut best_match_value: Option<CellValue> = None;

                if is_vertical {
                    for (idx, row) in (start_row..=end_row).enumerate() {
                        let cell_ref =
                            format!("{}{}", super::dependency::col_to_letter(start_col), row);
                        let cell_val = cell_values
                            .get(&cell_ref)
                            .cloned()
                            .unwrap_or(CellValue::Empty);

                        let is_match = match (&lookup_value, &cell_val) {
                            (CellValue::Number(lv), CellValue::Number(cv)) => {
                                if cv <= lv {
                                    let should_update = match &best_match_value {
                                        None => true,
                                        Some(CellValue::Number(bv)) => cv > bv,
                                        _ => false,
                                    };
                                    if should_update {
                                        best_match_value = Some(CellValue::Number(*cv));
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                            (CellValue::String(lv), CellValue::String(cv)) => {
                                if cv <= lv {
                                    let should_update = match &best_match_value {
                                        None => true,
                                        Some(CellValue::String(bv)) => cv > bv,
                                        _ => false,
                                    };
                                    if should_update {
                                        best_match_value = Some(CellValue::String(cv.clone()));
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                            _ => false,
                        };

                        if is_match {
                            best_match_index = Some(idx + 1); // 1-based
                        }
                    }
                } else {
                    for (idx, col) in (start_col..=end_col).enumerate() {
                        let cell_ref =
                            format!("{}{}", super::dependency::col_to_letter(col), start_row);
                        let cell_val = cell_values
                            .get(&cell_ref)
                            .cloned()
                            .unwrap_or(CellValue::Empty);

                        let is_match = match (&lookup_value, &cell_val) {
                            (CellValue::Number(lv), CellValue::Number(cv)) => {
                                if cv <= lv {
                                    let should_update = match &best_match_value {
                                        None => true,
                                        Some(CellValue::Number(bv)) => cv > bv,
                                        _ => false,
                                    };
                                    if should_update {
                                        best_match_value = Some(CellValue::Number(*cv));
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                            (CellValue::String(lv), CellValue::String(cv)) => {
                                if cv <= lv {
                                    let should_update = match &best_match_value {
                                        None => true,
                                        Some(CellValue::String(bv)) => cv > bv,
                                        _ => false,
                                    };
                                    if should_update {
                                        best_match_value = Some(CellValue::String(cv.clone()));
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                            _ => false,
                        };

                        if is_match {
                            best_match_index = Some(idx + 1);
                        }
                    }
                }

                best_match_index
                    .map(|idx| CellValue::Number(idx as f64))
                    .ok_or(FormulaError::NA)
            }
            0 => {
                // Exact match
                if is_vertical {
                    for (idx, row) in (start_row..=end_row).enumerate() {
                        let cell_ref =
                            format!("{}{}", super::dependency::col_to_letter(start_col), row);
                        let cell_val = cell_values
                            .get(&cell_ref)
                            .cloned()
                            .unwrap_or(CellValue::Empty);

                        let is_match = match (&lookup_value, &cell_val) {
                            (CellValue::Number(lv), CellValue::Number(cv)) => {
                                (lv - cv).abs() < f64::EPSILON
                            }
                            (CellValue::String(lv), CellValue::String(cv)) => lv == cv,
                            (CellValue::Boolean(lv), CellValue::Boolean(cv)) => lv == cv,
                            _ => false,
                        };

                        if is_match {
                            return Ok(CellValue::Number((idx + 1) as f64));
                        }
                    }
                } else {
                    for (idx, col) in (start_col..=end_col).enumerate() {
                        let cell_ref =
                            format!("{}{}", super::dependency::col_to_letter(col), start_row);
                        let cell_val = cell_values
                            .get(&cell_ref)
                            .cloned()
                            .unwrap_or(CellValue::Empty);

                        let is_match = match (&lookup_value, &cell_val) {
                            (CellValue::Number(lv), CellValue::Number(cv)) => {
                                (lv - cv).abs() < f64::EPSILON
                            }
                            (CellValue::String(lv), CellValue::String(cv)) => lv == cv,
                            (CellValue::Boolean(lv), CellValue::Boolean(cv)) => lv == cv,
                            _ => false,
                        };

                        if is_match {
                            return Ok(CellValue::Number((idx + 1) as f64));
                        }
                    }
                }

                Err(FormulaError::NA)
            }
            -1 => {
                // Find smallest value >= lookup_value (assumes sorted descending)
                let mut best_match_index = None;
                let mut best_match_value: Option<CellValue> = None;

                if is_vertical {
                    for (idx, row) in (start_row..=end_row).enumerate() {
                        let cell_ref =
                            format!("{}{}", super::dependency::col_to_letter(start_col), row);
                        let cell_val = cell_values
                            .get(&cell_ref)
                            .cloned()
                            .unwrap_or(CellValue::Empty);

                        let is_match = match (&lookup_value, &cell_val) {
                            (CellValue::Number(lv), CellValue::Number(cv)) => {
                                if cv >= lv {
                                    let should_update = match &best_match_value {
                                        None => true,
                                        Some(CellValue::Number(bv)) => cv < bv,
                                        _ => false,
                                    };
                                    if should_update {
                                        best_match_value = Some(CellValue::Number(*cv));
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                            (CellValue::String(lv), CellValue::String(cv)) => {
                                if cv >= lv {
                                    let should_update = match &best_match_value {
                                        None => true,
                                        Some(CellValue::String(bv)) => cv < bv,
                                        _ => false,
                                    };
                                    if should_update {
                                        best_match_value = Some(CellValue::String(cv.clone()));
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                            _ => false,
                        };

                        if is_match {
                            best_match_index = Some(idx + 1);
                        }
                    }
                } else {
                    for (idx, col) in (start_col..=end_col).enumerate() {
                        let cell_ref =
                            format!("{}{}", super::dependency::col_to_letter(col), start_row);
                        let cell_val = cell_values
                            .get(&cell_ref)
                            .cloned()
                            .unwrap_or(CellValue::Empty);

                        let is_match = match (&lookup_value, &cell_val) {
                            (CellValue::Number(lv), CellValue::Number(cv)) => {
                                if cv >= lv {
                                    let should_update = match &best_match_value {
                                        None => true,
                                        Some(CellValue::Number(bv)) => cv < bv,
                                        _ => false,
                                    };
                                    if should_update {
                                        best_match_value = Some(CellValue::Number(*cv));
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                            (CellValue::String(lv), CellValue::String(cv)) => {
                                if cv >= lv {
                                    let should_update = match &best_match_value {
                                        None => true,
                                        Some(CellValue::String(bv)) => cv < bv,
                                        _ => false,
                                    };
                                    if should_update {
                                        best_match_value = Some(CellValue::String(cv.clone()));
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                            _ => false,
                        };

                        if is_match {
                            best_match_index = Some(idx + 1);
                        }
                    }
                }

                best_match_index
                    .map(|idx| CellValue::Number(idx as f64))
                    .ok_or(FormulaError::NA)
            }
            _ => Err(FormulaError::ValueError),
        }
    }

    // XLOOKUP(lookup_value, lookup_array, return_array, [if_not_found], [match_mode], [search_mode])
    // Modern lookup function with more features
    fn xlookup(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let lookup_value = evaluator.evaluate(&args[0], cell_values)?;

        // Get lookup array
        let (lookup_start, lookup_end) = match &args[1] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        // Get return array
        let (return_start, return_end) = match &args[2] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let if_not_found = if args.len() > 3 {
            Some(evaluator.evaluate(&args[3], cell_values)?)
        } else {
            None
        };

        let match_mode = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => n as i32,
                _ => 0,
            }
        } else {
            0 // Default: exact match
        };

        // Parse lookup array
        let (lookup_start_col, lookup_start_row) = parse_cell_ref(&lookup_start.to_string())?;
        let (lookup_end_col, lookup_end_row) = parse_cell_ref(&lookup_end.to_string())?;

        // Parse return array
        let (return_start_col, return_start_row) = parse_cell_ref(&return_start.to_string())?;

        // Determine if arrays are horizontal or vertical
        let is_horizontal = lookup_end_row == lookup_start_row;
        let is_vertical = lookup_end_col == lookup_start_col;

        if !is_horizontal && !is_vertical {
            return Err(FormulaError::ValueError);
        }

        // Search based on match_mode
        let found_index = if match_mode == 0 {
            // Exact match
            if is_vertical {
                (lookup_start_row..=lookup_end_row).position(|row| {
                    let cell_ref = format!(
                        "{}{}",
                        super::dependency::col_to_letter(lookup_start_col),
                        row
                    );
                    let cell_val = cell_values
                        .get(&cell_ref)
                        .cloned()
                        .unwrap_or(CellValue::Empty);

                    match (&lookup_value, &cell_val) {
                        (CellValue::Number(lv), CellValue::Number(cv)) => {
                            (lv - cv).abs() < f64::EPSILON
                        }
                        (CellValue::String(lv), CellValue::String(cv)) => lv == cv,
                        (CellValue::Boolean(lv), CellValue::Boolean(cv)) => lv == cv,
                        _ => false,
                    }
                })
            } else {
                (lookup_start_col..=lookup_end_col).position(|col| {
                    let cell_ref = format!(
                        "{}{}",
                        super::dependency::col_to_letter(col),
                        lookup_start_row
                    );
                    let cell_val = cell_values
                        .get(&cell_ref)
                        .cloned()
                        .unwrap_or(CellValue::Empty);

                    match (&lookup_value, &cell_val) {
                        (CellValue::Number(lv), CellValue::Number(cv)) => {
                            (lv - cv).abs() < f64::EPSILON
                        }
                        (CellValue::String(lv), CellValue::String(cv)) => lv == cv,
                        (CellValue::Boolean(lv), CellValue::Boolean(cv)) => lv == cv,
                        _ => false,
                    }
                })
            }
        } else {
            // For simplicity, treat other match modes as exact match for now
            // Full implementation would handle -1 (exact or next smaller) and 1 (exact or next larger)
            None
        };

        if let Some(idx) = found_index {
            if is_vertical {
                let result_row = return_start_row + idx;
                let result_ref = format!(
                    "{}{}",
                    super::dependency::col_to_letter(return_start_col),
                    result_row
                );
                Ok(cell_values
                    .get(&result_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty))
            } else {
                let result_col = return_start_col + idx;
                let result_ref = format!(
                    "{}{}",
                    super::dependency::col_to_letter(result_col),
                    return_start_row
                );
                Ok(cell_values
                    .get(&result_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty))
            }
        } else {
            if_not_found.ok_or(FormulaError::NA)
        }
    }

    // ROW([reference])
    // Returns the row number of a reference
    fn row(
        &self,
        args: &[ExprNode],
        _cell_values: &HashMap<String, CellValue>,
        _evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.is_empty() {
            // Would need context of calling cell - not supported yet
            return Err(FormulaError::ValueError);
        }

        match &args[0] {
            ExprNode::CellRef(cell_ref) => {
                let (_, row) = parse_cell_ref(&cell_ref.to_string())?;
                Ok(CellValue::Number(row as f64))
            }
            ExprNode::Range(start, _) => {
                let (_, row) = parse_cell_ref(&start.to_string())?;
                Ok(CellValue::Number(row as f64))
            }
            _ => Err(FormulaError::ValueError),
        }
    }

    // COLUMN([reference])
    // Returns the column number of a reference
    fn column(
        &self,
        args: &[ExprNode],
        _cell_values: &HashMap<String, CellValue>,
        _evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.is_empty() {
            // Would need context of calling cell - not supported yet
            return Err(FormulaError::ValueError);
        }

        match &args[0] {
            ExprNode::CellRef(cell_ref) => {
                let (col, _) = parse_cell_ref(&cell_ref.to_string())?;
                Ok(CellValue::Number(col as f64))
            }
            ExprNode::Range(start, _) => {
                let (col, _) = parse_cell_ref(&start.to_string())?;
                Ok(CellValue::Number(col as f64))
            }
            _ => Err(FormulaError::ValueError),
        }
    }

    // CHOOSE(index_num, value1, [value2], ...)
    // Returns a value from a list based on index
    fn choose(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let index = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => {
                if n < 1.0 || n > (args.len() - 1) as f64 {
                    return Err(FormulaError::ValueError);
                }
                n as usize
            }
            _ => return Err(FormulaError::ValueError),
        };

        evaluator.evaluate(&args[index], cell_values)
    }

    // INDIRECT(ref_text, [a1])
    // Returns a reference specified by a text string
    fn indirect(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let ref_text = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::String(s) => s,
            _ => return Err(FormulaError::ValueError),
        };

        // Try to parse as cell reference
        if let Ok((col, row)) = parse_cell_ref(&ref_text) {
            let cell_ref = format!("{}{}", super::dependency::col_to_letter(col), row);
            Ok(cell_values
                .get(&cell_ref)
                .cloned()
                .unwrap_or(CellValue::Empty))
        } else {
            Err(FormulaError::InvalidRef)
        }
    }

    // OFFSET(reference, rows, cols, [height], [width])
    // Returns a reference offset from a starting reference
    fn offset(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        // Get starting reference
        let (start_col, start_row) = match &args[0] {
            ExprNode::CellRef(cell_ref) => parse_cell_ref(&cell_ref.to_string())?,
            ExprNode::Range(start, _) => parse_cell_ref(&start.to_string())?,
            _ => return Err(FormulaError::ValueError),
        };

        let row_offset = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n as i32,
            _ => return Err(FormulaError::ValueError),
        };

        let col_offset = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n as i32,
            _ => return Err(FormulaError::ValueError),
        };

        // Calculate new position
        let new_row = (start_row as i32 + row_offset) as usize;
        let new_col = (start_col as i32 + col_offset) as usize;

        if new_row < 1 || new_col < 1 {
            return Err(FormulaError::InvalidRef);
        }

        // For now, just return single cell value
        // Full implementation would handle height and width parameters
        let result_ref = format!("{}{}", super::dependency::col_to_letter(new_col), new_row);
        Ok(cell_values
            .get(&result_ref)
            .cloned()
            .unwrap_or(CellValue::Empty))
    }

    fn register_logical_functions(&mut self) {
        // IF function
        self.register("IF", FunctionCategory::Logical, 2, Some(3), Self::if_fn);

        // Conditional aggregation functions
        self.register("SUMIF", FunctionCategory::Logical, 2, Some(3), Self::sumif);
        self.register("SUMIFS", FunctionCategory::Logical, 3, None, Self::sumifs);
        self.register(
            "COUNTIF",
            FunctionCategory::Logical,
            2,
            Some(2),
            Self::countif,
        );
        self.register(
            "COUNTIFS",
            FunctionCategory::Logical,
            2,
            None,
            Self::countifs,
        );
        self.register(
            "AVERAGEIF",
            FunctionCategory::Logical,
            2,
            Some(3),
            Self::averageif,
        );
        self.register(
            "AVERAGEIFS",
            FunctionCategory::Logical,
            3,
            None,
            Self::averageifs,
        );

        // Logical test functions
        self.register("AND", FunctionCategory::Logical, 1, None, Self::and);
        self.register("OR", FunctionCategory::Logical, 1, None, Self::or);
        self.register("NOT", FunctionCategory::Logical, 1, Some(1), Self::not);
        self.register("XOR", FunctionCategory::Logical, 1, None, Self::xor);

        // Error handling functions
        self.register(
            "IFERROR",
            FunctionCategory::Logical,
            2,
            Some(2),
            Self::iferror,
        );
        self.register("IFNA", FunctionCategory::Logical, 2, Some(2), Self::ifna);
        self.register(
            "ISERROR",
            FunctionCategory::Information,
            1,
            Some(1),
            Self::iserror,
        );
        self.register(
            "ISNA",
            FunctionCategory::Information,
            1,
            Some(1),
            Self::isna,
        );

        // Type checking functions
        self.register(
            "ISNUMBER",
            FunctionCategory::Information,
            1,
            Some(1),
            Self::isnumber,
        );
        self.register(
            "ISTEXT",
            FunctionCategory::Information,
            1,
            Some(1),
            Self::istext,
        );
        self.register(
            "ISBLANK",
            FunctionCategory::Information,
            1,
            Some(1),
            Self::isblank,
        );
        self.register(
            "ISLOGICAL",
            FunctionCategory::Information,
            1,
            Some(1),
            Self::islogical,
        );
    }

    // IF(logical_test, value_if_true, [value_if_false])
    // Returns one value if a condition is true and another if it's false
    fn if_fn(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let condition = evaluator.evaluate(&args[0], cell_values)?;

        let is_true = match condition {
            CellValue::Boolean(b) => b,
            CellValue::Number(n) => n != 0.0,
            CellValue::String(s) => !s.is_empty(),
            CellValue::Empty => false,
            CellValue::Error(e) => return Err(e),
            CellValue::Array(_) => true, // Arrays are considered truthy
        };

        if is_true {
            evaluator.evaluate(&args[1], cell_values)
        } else {
            if args.len() > 2 {
                evaluator.evaluate(&args[2], cell_values)
            } else {
                Ok(CellValue::Boolean(false))
            }
        }
    }

    // Helper function to evaluate criteria
    fn evaluate_criteria(&self, value: &CellValue, criteria: &str) -> bool {
        // Parse criteria string (e.g., ">5", "<=10", "text", "=text")
        let criteria = criteria.trim();

        if criteria.is_empty() {
            return matches!(value, CellValue::Empty);
        }

        // Check for comparison operators
        if criteria.starts_with(">=") {
            if let CellValue::Number(v) = value {
                if let Ok(n) = criteria[2..].trim().parse::<f64>() {
                    return *v >= n;
                }
            }
        } else if criteria.starts_with("<=") {
            if let CellValue::Number(v) = value {
                if let Ok(n) = criteria[2..].trim().parse::<f64>() {
                    return *v <= n;
                }
            }
        } else if criteria.starts_with("<>") {
            if let CellValue::Number(v) = value {
                if let Ok(n) = criteria[2..].trim().parse::<f64>() {
                    return (*v - n).abs() >= f64::EPSILON;
                }
            } else if let CellValue::String(v) = value {
                return v != &criteria[2..].trim();
            }
        } else if criteria.starts_with('>') {
            if let CellValue::Number(v) = value {
                if let Ok(n) = criteria[1..].trim().parse::<f64>() {
                    return *v > n;
                }
            }
        } else if criteria.starts_with('<') {
            if let CellValue::Number(v) = value {
                if let Ok(n) = criteria[1..].trim().parse::<f64>() {
                    return *v < n;
                }
            }
        } else if criteria.starts_with('=') {
            let compare_val = &criteria[1..].trim();
            if let Ok(n) = compare_val.parse::<f64>() {
                if let CellValue::Number(v) = value {
                    return (*v - n).abs() < f64::EPSILON;
                }
            } else if let CellValue::String(v) = value {
                return v == compare_val;
            }
        } else {
            // Try direct comparison
            if let Ok(n) = criteria.parse::<f64>() {
                if let CellValue::Number(v) = value {
                    return (*v - n).abs() < f64::EPSILON;
                }
            } else if let CellValue::String(v) = value {
                return v == criteria;
            }
        }

        false
    }

    // SUMIF(range, criteria, [sum_range])
    // Sums cells that meet a criteria
    fn sumif(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        // Get criteria range
        let (criteria_start, criteria_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        // Get criteria
        let criteria = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::String(s) => s,
            CellValue::Number(n) => n.to_string(),
            _ => return Err(FormulaError::ValueError),
        };

        // Get sum range (if provided, otherwise use criteria range)
        let (sum_start, sum_end) = if args.len() > 2 {
            match &args[2] {
                ExprNode::Range(start, end) => (start.clone(), end.clone()),
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            (criteria_start.clone(), criteria_end.clone())
        };

        // Parse ranges
        let (crit_start_col, crit_start_row) = parse_cell_ref(&criteria_start.to_string())?;
        let (crit_end_col, crit_end_row) = parse_cell_ref(&criteria_end.to_string())?;
        let (sum_start_col, sum_start_row) = parse_cell_ref(&sum_start.to_string())?;

        let mut sum = 0.0;

        for row in crit_start_row..=crit_end_row {
            for col in crit_start_col..=crit_end_col {
                let crit_ref = format!("{}{}", super::dependency::col_to_letter(col), row);
                let crit_val = cell_values
                    .get(&crit_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                if self.evaluate_criteria(&crit_val, &criteria) {
                    // Calculate corresponding sum cell
                    let sum_row = sum_start_row + (row - crit_start_row);
                    let sum_col = sum_start_col + (col - crit_start_col);
                    let sum_ref =
                        format!("{}{}", super::dependency::col_to_letter(sum_col), sum_row);

                    if let Some(CellValue::Number(n)) = cell_values.get(&sum_ref) {
                        sum += n;
                    }
                }
            }
        }

        Ok(CellValue::Number(sum))
    }

    // SUMIFS(sum_range, criteria_range1, criteria1, [criteria_range2, criteria2], ...)
    // Sums cells that meet multiple criteria
    fn sumifs(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.len() < 3 || (args.len() - 1) % 2 != 0 {
            return Err(FormulaError::ValueError);
        }

        // Get sum range
        let (sum_start, sum_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let (sum_start_col, sum_start_row) = parse_cell_ref(&sum_start.to_string())?;
        let (sum_end_col, sum_end_row) = parse_cell_ref(&sum_end.to_string())?;

        // Collect criteria ranges and criteria
        let mut criteria_list = Vec::new();
        for i in (1..args.len()).step_by(2) {
            let (crit_start, crit_end) = match &args[i] {
                ExprNode::Range(start, end) => (start, end),
                _ => return Err(FormulaError::ValueError),
            };

            let criteria = match evaluator.evaluate(&args[i + 1], cell_values)? {
                CellValue::String(s) => s,
                CellValue::Number(n) => n.to_string(),
                _ => return Err(FormulaError::ValueError),
            };

            criteria_list.push((crit_start.clone(), crit_end.clone(), criteria));
        }

        let mut sum = 0.0;

        for row in sum_start_row..=sum_end_row {
            for col in sum_start_col..=sum_end_col {
                let mut all_match = true;

                // Check all criteria
                for (crit_start, crit_end, criteria) in &criteria_list {
                    let (crit_start_col, crit_start_row) = parse_cell_ref(&crit_start.to_string())?;

                    // Calculate corresponding criteria cell
                    let crit_row = crit_start_row + (row - sum_start_row);
                    let crit_col = crit_start_col + (col - sum_start_col);
                    let crit_ref =
                        format!("{}{}", super::dependency::col_to_letter(crit_col), crit_row);
                    let crit_val = cell_values
                        .get(&crit_ref)
                        .cloned()
                        .unwrap_or(CellValue::Empty);

                    if !self.evaluate_criteria(&crit_val, criteria) {
                        all_match = false;
                        break;
                    }
                }

                if all_match {
                    let sum_ref = format!("{}{}", super::dependency::col_to_letter(col), row);
                    if let Some(CellValue::Number(n)) = cell_values.get(&sum_ref) {
                        sum += n;
                    }
                }
            }
        }

        Ok(CellValue::Number(sum))
    }

    // COUNTIF(range, criteria)
    // Counts cells that meet a criteria
    fn countif(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let (range_start, range_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let criteria = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::String(s) => s,
            CellValue::Number(n) => n.to_string(),
            _ => return Err(FormulaError::ValueError),
        };

        let (start_col, start_row) = parse_cell_ref(&range_start.to_string())?;
        let (end_col, end_row) = parse_cell_ref(&range_end.to_string())?;

        let mut count = 0.0;

        for row in start_row..=end_row {
            for col in start_col..=end_col {
                let cell_ref = format!("{}{}", super::dependency::col_to_letter(col), row);
                let cell_val = cell_values
                    .get(&cell_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                if self.evaluate_criteria(&cell_val, &criteria) {
                    count += 1.0;
                }
            }
        }

        Ok(CellValue::Number(count))
    }

    // COUNTIFS(criteria_range1, criteria1, [criteria_range2, criteria2], ...)
    // Counts cells that meet multiple criteria
    fn countifs(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.len() < 2 || args.len() % 2 != 0 {
            return Err(FormulaError::ValueError);
        }

        // Get first range to determine size
        let (first_start, first_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let (first_start_col, first_start_row) = parse_cell_ref(&first_start.to_string())?;
        let (first_end_col, first_end_row) = parse_cell_ref(&first_end.to_string())?;

        // Collect criteria ranges and criteria
        let mut criteria_list = Vec::new();
        for i in (0..args.len()).step_by(2) {
            let (crit_start, crit_end) = match &args[i] {
                ExprNode::Range(start, end) => (start, end),
                _ => return Err(FormulaError::ValueError),
            };

            let criteria = match evaluator.evaluate(&args[i + 1], cell_values)? {
                CellValue::String(s) => s,
                CellValue::Number(n) => n.to_string(),
                _ => return Err(FormulaError::ValueError),
            };

            criteria_list.push((crit_start.clone(), crit_end.clone(), criteria));
        }

        let mut count = 0.0;

        for row in first_start_row..=first_end_row {
            for col in first_start_col..=first_end_col {
                let mut all_match = true;

                // Check all criteria
                for (crit_start, crit_end, criteria) in &criteria_list {
                    let (crit_start_col, crit_start_row) = parse_cell_ref(&crit_start.to_string())?;

                    // Calculate corresponding criteria cell
                    let crit_row = crit_start_row + (row - first_start_row);
                    let crit_col = crit_start_col + (col - first_start_col);
                    let crit_ref =
                        format!("{}{}", super::dependency::col_to_letter(crit_col), crit_row);
                    let crit_val = cell_values
                        .get(&crit_ref)
                        .cloned()
                        .unwrap_or(CellValue::Empty);

                    if !self.evaluate_criteria(&crit_val, criteria) {
                        all_match = false;
                        break;
                    }
                }

                if all_match {
                    count += 1.0;
                }
            }
        }

        Ok(CellValue::Number(count))
    }

    // AVERAGEIF(range, criteria, [average_range])
    // Averages cells that meet a criteria
    fn averageif(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let (criteria_start, criteria_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let criteria = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::String(s) => s,
            CellValue::Number(n) => n.to_string(),
            _ => return Err(FormulaError::ValueError),
        };

        let (avg_start, avg_end) = if args.len() > 2 {
            match &args[2] {
                ExprNode::Range(start, end) => (start.clone(), end.clone()),
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            (criteria_start.clone(), criteria_end.clone())
        };

        let (crit_start_col, crit_start_row) = parse_cell_ref(&criteria_start.to_string())?;
        let (crit_end_col, crit_end_row) = parse_cell_ref(&criteria_end.to_string())?;
        let (avg_start_col, avg_start_row) = parse_cell_ref(&avg_start.to_string())?;

        let mut sum = 0.0;
        let mut count = 0.0;

        for row in crit_start_row..=crit_end_row {
            for col in crit_start_col..=crit_end_col {
                let crit_ref = format!("{}{}", super::dependency::col_to_letter(col), row);
                let crit_val = cell_values
                    .get(&crit_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                if self.evaluate_criteria(&crit_val, &criteria) {
                    let avg_row = avg_start_row + (row - crit_start_row);
                    let avg_col = avg_start_col + (col - crit_start_col);
                    let avg_ref =
                        format!("{}{}", super::dependency::col_to_letter(avg_col), avg_row);

                    if let Some(CellValue::Number(n)) = cell_values.get(&avg_ref) {
                        sum += n;
                        count += 1.0;
                    }
                }
            }
        }

        if count == 0.0 {
            return Err(FormulaError::DivByZero);
        }

        Ok(CellValue::Number(sum / count))
    }

    // AVERAGEIFS(average_range, criteria_range1, criteria1, [criteria_range2, criteria2], ...)
    // Averages cells that meet multiple criteria
    fn averageifs(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.len() < 3 || (args.len() - 1) % 2 != 0 {
            return Err(FormulaError::ValueError);
        }

        let (avg_start, avg_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let (avg_start_col, avg_start_row) = parse_cell_ref(&avg_start.to_string())?;
        let (avg_end_col, avg_end_row) = parse_cell_ref(&avg_end.to_string())?;

        let mut criteria_list = Vec::new();
        for i in (1..args.len()).step_by(2) {
            let (crit_start, crit_end) = match &args[i] {
                ExprNode::Range(start, end) => (start, end),
                _ => return Err(FormulaError::ValueError),
            };

            let criteria = match evaluator.evaluate(&args[i + 1], cell_values)? {
                CellValue::String(s) => s,
                CellValue::Number(n) => n.to_string(),
                _ => return Err(FormulaError::ValueError),
            };

            criteria_list.push((crit_start.clone(), crit_end.clone(), criteria));
        }

        let mut sum = 0.0;
        let mut count = 0.0;

        for row in avg_start_row..=avg_end_row {
            for col in avg_start_col..=avg_end_col {
                let mut all_match = true;

                for (crit_start, crit_end, criteria) in &criteria_list {
                    let (crit_start_col, crit_start_row) = parse_cell_ref(&crit_start.to_string())?;

                    let crit_row = crit_start_row + (row - avg_start_row);
                    let crit_col = crit_start_col + (col - avg_start_col);
                    let crit_ref =
                        format!("{}{}", super::dependency::col_to_letter(crit_col), crit_row);
                    let crit_val = cell_values
                        .get(&crit_ref)
                        .cloned()
                        .unwrap_or(CellValue::Empty);

                    if !self.evaluate_criteria(&crit_val, criteria) {
                        all_match = false;
                        break;
                    }
                }

                if all_match {
                    let avg_ref = format!("{}{}", super::dependency::col_to_letter(col), row);
                    if let Some(CellValue::Number(n)) = cell_values.get(&avg_ref) {
                        sum += n;
                        count += 1.0;
                    }
                }
            }
        }

        if count == 0.0 {
            return Err(FormulaError::DivByZero);
        }

        Ok(CellValue::Number(sum / count))
    }

    // AND(logical1, [logical2], ...)
    // Returns TRUE if all arguments are TRUE
    fn and(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        for arg in args {
            let val = evaluator.evaluate(arg, cell_values)?;

            let is_true = match val {
                CellValue::Boolean(b) => b,
                CellValue::Number(n) => n != 0.0,
                CellValue::String(_) => return Err(FormulaError::ValueError),
                CellValue::Empty => false,
                CellValue::Error(e) => return Err(e),
                CellValue::Array(_) => true, // Arrays are considered truthy
            };

            if !is_true {
                return Ok(CellValue::Boolean(false));
            }
        }

        Ok(CellValue::Boolean(true))
    }

    // OR(logical1, [logical2], ...)
    // Returns TRUE if any argument is TRUE
    fn or(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        for arg in args {
            let val = evaluator.evaluate(arg, cell_values)?;

            let is_true = match val {
                CellValue::Boolean(b) => b,
                CellValue::Number(n) => n != 0.0,
                CellValue::String(_) => return Err(FormulaError::ValueError),
                CellValue::Empty => false,
                CellValue::Error(e) => return Err(e),
                CellValue::Array(_) => true, // Arrays are considered truthy
            };

            if is_true {
                return Ok(CellValue::Boolean(true));
            }
        }

        Ok(CellValue::Boolean(false))
    }

    // NOT(logical)
    // Reverses the logic of its argument
    fn not(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let val = evaluator.evaluate(&args[0], cell_values)?;

        let is_true = match val {
            CellValue::Boolean(b) => b,
            CellValue::Number(n) => n != 0.0,
            CellValue::String(_) => return Err(FormulaError::ValueError),
            CellValue::Empty => false,
            CellValue::Error(e) => return Err(e),
            CellValue::Array(_) => true, // Arrays are considered truthy
        };

        Ok(CellValue::Boolean(!is_true))
    }

    // XOR(logical1, [logical2], ...)
    // Returns TRUE if an odd number of arguments are TRUE
    fn xor(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let mut true_count = 0;

        for arg in args {
            let val = evaluator.evaluate(arg, cell_values)?;

            let is_true = match val {
                CellValue::Boolean(b) => b,
                CellValue::Number(n) => n != 0.0,
                CellValue::String(_) => return Err(FormulaError::ValueError),
                CellValue::Empty => false,
                CellValue::Error(e) => return Err(e),
                CellValue::Array(_) => true, // Arrays are considered truthy
            };

            if is_true {
                true_count += 1;
            }
        }

        Ok(CellValue::Boolean(true_count % 2 == 1))
    }

    // IFERROR(value, value_if_error)
    // Returns value_if_error if value is an error, otherwise returns value
    fn iferror(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        match evaluator.evaluate(&args[0], cell_values) {
            Ok(val) => match val {
                CellValue::Error(_) => evaluator.evaluate(&args[1], cell_values),
                _ => Ok(val),
            },
            Err(_) => evaluator.evaluate(&args[1], cell_values),
        }
    }

    // IFNA(value, value_if_na)
    // Returns value_if_na if value is #N/A, otherwise returns value
    fn ifna(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        match evaluator.evaluate(&args[0], cell_values) {
            Ok(val) => match val {
                CellValue::Error(FormulaError::NA) => {
                    evaluator.evaluate(&args[1], cell_values)
                }
                _ => Ok(val),
            },
            Err(FormulaError::NA) => evaluator.evaluate(&args[1], cell_values),
            Err(e) => Err(e),
        }
    }

    // ISERROR(value)
    // Returns TRUE if value is any error
    fn iserror(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        match evaluator.evaluate(&args[0], cell_values) {
            Ok(val) => Ok(CellValue::Boolean(matches!(val, CellValue::Error(_)))),
            Err(_) => Ok(CellValue::Boolean(true)),
        }
    }

    // ISNA(value)
    // Returns TRUE if value is #N/A error
    fn isna(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        match evaluator.evaluate(&args[0], cell_values) {
            Ok(val) => Ok(CellValue::Boolean(matches!(
                val,
                CellValue::Error(FormulaError::NA)
            ))),
            Err(FormulaError::NA) => Ok(CellValue::Boolean(true)),
            Err(_) => Ok(CellValue::Boolean(false)),
        }
    }

    // ISNUMBER(value)
    // Returns TRUE if value is a number
    fn isnumber(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        match evaluator.evaluate(&args[0], cell_values) {
            Ok(val) => Ok(CellValue::Boolean(matches!(val, CellValue::Number(_)))),
            Err(_) => Ok(CellValue::Boolean(false)),
        }
    }

    // ISTEXT(value)
    // Returns TRUE if value is text
    fn istext(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        match evaluator.evaluate(&args[0], cell_values) {
            Ok(val) => Ok(CellValue::Boolean(matches!(val, CellValue::String(_)))),
            Err(_) => Ok(CellValue::Boolean(false)),
        }
    }

    // ISBLANK(value)
    // Returns TRUE if value is empty
    fn isblank(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        match evaluator.evaluate(&args[0], cell_values) {
            Ok(val) => Ok(CellValue::Boolean(matches!(val, CellValue::Empty))),
            Err(_) => Ok(CellValue::Boolean(false)),
        }
    }

    // ISLOGICAL(value)
    // Returns TRUE if value is a logical value (TRUE or FALSE)
    fn islogical(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        match evaluator.evaluate(&args[0], cell_values) {
            Ok(val) => Ok(CellValue::Boolean(matches!(val, CellValue::Boolean(_)))),
            Err(_) => Ok(CellValue::Boolean(false)),
        }
    }

    // PV(rate, nper, pmt, [fv], [type])
    // Calculates the present value of an investment
    fn pv(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let rate = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let nper = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pmt = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let fv = if args.len() > 3 {
            match evaluator.evaluate(&args[3], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let payment_type = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => {
                    if n == 0.0 {
                        0.0
                    } else {
                        1.0
                    }
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0 // Default: payments at end of period
        };

        let pv = if rate == 0.0 {
            -pmt * nper - fv
        } else {
            let pvif = (1.0f64 + rate).powf(nper as f64);
            let pv_annuity = pmt * (1.0 - 1.0 / pvif) / rate * (1.0 + rate * payment_type);
            let pv_lump = fv / pvif;
            -pv_annuity - pv_lump
        };

        Ok(CellValue::Number(pv))
    }

    // FV(rate, nper, pmt, [pv], [type])
    // Calculates the future value of an investment
    fn fv(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let rate = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let nper = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pmt = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pv = if args.len() > 3 {
            match evaluator.evaluate(&args[3], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let payment_type = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => {
                    if n == 0.0 {
                        0.0
                    } else {
                        1.0
                    }
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0 // Default: payments at end of period
        };

        let fv = if rate == 0.0 {
            -pv - pmt * nper
        } else {
            let fvif = (1.0f64 + rate).powf(nper as f64);
            let fv_annuity = pmt * ((fvif - 1.0) / rate) * (1.0 + rate * payment_type);
            let fv_lump = pv * fvif;
            -fv_annuity - fv_lump
        };

        Ok(CellValue::Number(fv))
    }

    // NPV(rate, value1, [value2], ...)
    // Calculates net present value of cash flows
    fn npv(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let rate = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        // Collect all cash flow values
        let mut cash_flows = Vec::new();
        for arg in &args[1..] {
            match arg {
                ExprNode::Range(start, end) => {
                    let values = self.expand_range(start, end, cell_values)?;
                    for val in values {
                        if let CellValue::Number(n) = val {
                            cash_flows.push(n);
                        }
                    }
                }
                _ => {
                    let val = evaluator.evaluate(arg, cell_values)?;
                    if let CellValue::Number(n) = val {
                        cash_flows.push(n);
                    }
                }
            }
        }

        if cash_flows.is_empty() {
            return Err(FormulaError::ValueError);
        }

        // Calculate NPV
        let mut npv = 0.0;
        for (i, &cash_flow) in cash_flows.iter().enumerate() {
            npv += cash_flow / (1.0f64 + rate).powf((i + 1) as f64);
        }

        Ok(CellValue::Number(npv))
    }

    // PMT(rate, nper, pv, [fv], [type])
    // Calculates the payment for a loan
    fn pmt(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let rate = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let nper = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pv = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let fv = if args.len() > 3 {
            match evaluator.evaluate(&args[3], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let payment_type = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => {
                    if n == 0.0 {
                        0.0
                    } else {
                        1.0
                    }
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let pmt = if rate == 0.0 {
            -(pv + fv) / nper
        } else {
            let pvif = (1.0f64 + rate).powf(nper as f64);
            let payment = (rate * (pv * pvif + fv)) / ((pvif - 1.0) * (1.0 + rate * payment_type));
            -payment
        };

        Ok(CellValue::Number(pmt))
    }

    // PPMT(rate, per, nper, pv, [fv], [type])
    // Calculates the principal payment for a specific period
    fn ppmt(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let rate = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let per = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let nper = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pv = match evaluator.evaluate(&args[3], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let fv = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let payment_type = if args.len() > 5 {
            match evaluator.evaluate(&args[5], cell_values)? {
                CellValue::Number(n) => {
                    if n == 0.0 {
                        0.0
                    } else {
                        1.0
                    }
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        if per < 1.0 || per > nper {
            return Err(FormulaError::NumError);
        }

        // Calculate total payment using PMT
        let pmt_args = if args.len() > 5 {
            vec![
                args[0].clone(),
                args[2].clone(),
                args[3].clone(),
                args[4].clone(),
                args[5].clone(),
            ]
        } else if args.len() > 4 {
            vec![
                args[0].clone(),
                args[2].clone(),
                args[3].clone(),
                args[4].clone(),
            ]
        } else {
            vec![args[0].clone(), args[2].clone(), args[3].clone()]
        };

        let payment = match self.pmt(&pmt_args, cell_values, evaluator)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        // Calculate interest payment for this period
        let ipmt_args = vec![
            args[0].clone(),
            args[1].clone(),
            args[2].clone(),
            args[3].clone(),
        ];
        let interest = match self.ipmt(&ipmt_args, cell_values, evaluator)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        // Principal payment = Total payment - Interest payment
        let ppmt = payment - interest;

        Ok(CellValue::Number(ppmt))
    }

    // IPMT(rate, per, nper, pv, [fv], [type])
    // Calculates the interest payment for a specific period
    fn ipmt(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let rate = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let per = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let nper = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pv = match evaluator.evaluate(&args[3], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let fv = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let payment_type = if args.len() > 5 {
            match evaluator.evaluate(&args[5], cell_values)? {
                CellValue::Number(n) => {
                    if n == 0.0 {
                        0.0
                    } else {
                        1.0
                    }
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        if per < 1.0 || per > nper {
            return Err(FormulaError::NumError);
        }

        // Calculate total payment
        let pmt_args = if args.len() > 5 {
            vec![
                args[0].clone(),
                args[2].clone(),
                args[3].clone(),
                args[4].clone(),
                args[5].clone(),
            ]
        } else if args.len() > 4 {
            vec![
                args[0].clone(),
                args[2].clone(),
                args[3].clone(),
                args[4].clone(),
            ]
        } else {
            vec![args[0].clone(), args[2].clone(), args[3].clone()]
        };

        let payment = match self.pmt(&pmt_args, cell_values, evaluator)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        // Calculate remaining balance at the beginning of the period
        let mut balance = pv;
        for i in 1..per as i32 {
            let interest = balance * rate;
            let principal = payment - interest;
            balance += principal;
        }

        // Interest for this period
        let ipmt = if payment_type == 1.0 && per == 1.0 {
            0.0 // No interest on first payment if paid at beginning
        } else {
            balance * rate
        };

        Ok(CellValue::Number(-ipmt))
    }

    // RATE(nper, pmt, pv, [fv], [type], [guess])
    // Calculates the interest rate per period using iterative solving
    fn rate(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let nper = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pmt = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pv = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let fv = if args.len() > 3 {
            match evaluator.evaluate(&args[3], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let payment_type = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => {
                    if n == 0.0 {
                        0.0
                    } else {
                        1.0
                    }
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let guess = if args.len() > 5 {
            match evaluator.evaluate(&args[5], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.1 // Default guess: 10%
        };

        // Newton-Raphson method to solve for rate
        let mut rate = guess;
        let max_iterations = 100;
        let tolerance = 1e-7;

        for _ in 0..max_iterations {
            let f = if rate == 0.0 {
                pv + pmt * nper + fv
            } else {
                let pvif = (1.0f64 + rate).powf(nper as f64);
                pv * pvif + pmt * (1.0 + rate * payment_type) * (pvif - 1.0) / rate + fv
            };

            if f.abs() < tolerance {
                return Ok(CellValue::Number(rate));
            }

            // Calculate derivative
            let df = if rate == 0.0 {
                -nper * pmt
            } else {
                let pvif = (1.0f64 + rate).powf(nper as f64);
                let term1 = nper * pv * pvif / (1.0 + rate);
                let term2 = pmt
                    * (1.0 + rate * payment_type)
                    * (nper * pvif / (1.0 + rate) - (pvif - 1.0) / (rate * rate));
                let term3 = pmt * payment_type * (pvif - 1.0) / rate;
                term1 + term2 + term3
            };

            if df.abs() < 1e-10 {
                return Err(FormulaError::NumError);
            }

            rate = rate - f / df;

            // Prevent negative rates from going too far
            if rate < -0.99 {
                rate = -0.99;
            }
        }

        Err(FormulaError::NumError) // Did not converge
    }

    // NPER(rate, pmt, pv, [fv], [type])
    // Calculates the number of periods for an investment
    fn nper(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let rate = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pmt = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let pv = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let fv = if args.len() > 3 {
            match evaluator.evaluate(&args[3], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let payment_type = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => {
                    if n == 0.0 {
                        0.0
                    } else {
                        1.0
                    }
                }
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.0
        };

        let nper = if rate == 0.0 {
            if pmt == 0.0 {
                return Err(FormulaError::NumError);
            }
            -(pv + fv) / pmt
        } else {
            let adjusted_pmt = pmt * (1.0 + rate * payment_type);
            if adjusted_pmt == 0.0 {
                return Err(FormulaError::NumError);
            }

            let numerator = (adjusted_pmt - fv * rate).ln();
            let denominator = (adjusted_pmt + pv * rate).ln();

            if denominator == 0.0 || numerator.is_nan() || denominator.is_nan() {
                return Err(FormulaError::NumError);
            }

            numerator / denominator
        };

        if nper.is_nan() || nper.is_infinite() {
            return Err(FormulaError::NumError);
        }

        Ok(CellValue::Number(nper))
    }

    // IRR(values, [guess])
    // Calculates the internal rate of return for a series of cash flows
    fn irr(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        // Collect cash flows
        let mut cash_flows = Vec::new();
        match &args[0] {
            ExprNode::Range(start, end) => {
                let values = self.expand_range(start, end, cell_values)?;
                for val in values {
                    if let CellValue::Number(n) = val {
                        cash_flows.push(n);
                    }
                }
            }
            _ => {
                return Err(FormulaError::ValueError);
            }
        }

        if cash_flows.len() < 2 {
            return Err(FormulaError::ValueError);
        }

        let guess = if args.len() > 1 {
            match evaluator.evaluate(&args[1], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.1 // Default guess: 10%
        };

        // Newton-Raphson method
        let mut rate = guess;
        let max_iterations = 100;
        let tolerance = 1e-7;

        for _ in 0..max_iterations {
            let mut npv = 0.0;
            let mut dnpv = 0.0;

            for (i, &cf) in cash_flows.iter().enumerate() {
                let period = i as f64;
                let discount = (1.0f64 + rate).powf(period as f64);
                npv += cf / discount;
                dnpv -= period * cf / ((1.0 + rate) * discount);
            }

            if (npv as f64).abs() < tolerance {
                return Ok(CellValue::Number(rate));
            }

            if (dnpv as f64).abs() < 1e-10 {
                return Err(FormulaError::NumError);
            }

            rate = rate - npv / dnpv;
        }

        Err(FormulaError::NumError) // Did not converge
    }

    // XIRR(values, dates, [guess])
    // Calculates IRR for irregular cash flows
    fn xirr(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        // Collect cash flows
        let mut cash_flows = Vec::new();
        match &args[0] {
            ExprNode::Range(start, end) => {
                let values = self.expand_range(start, end, cell_values)?;
                for val in values {
                    if let CellValue::Number(n) = val {
                        cash_flows.push(n);
                    }
                }
            }
            _ => {
                return Err(FormulaError::ValueError);
            }
        }

        // Collect dates
        let mut dates = Vec::new();
        match &args[1] {
            ExprNode::Range(start, end) => {
                let values = self.expand_range(start, end, cell_values)?;
                for val in values {
                    if let CellValue::Number(n) = val {
                        dates.push(n);
                    }
                }
            }
            _ => {
                return Err(FormulaError::ValueError);
            }
        }

        if cash_flows.len() != dates.len() || cash_flows.len() < 2 {
            return Err(FormulaError::ValueError);
        }

        let guess = if args.len() > 2 {
            match evaluator.evaluate(&args[2], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            0.1 // Default guess: 10%
        };

        let base_date = dates[0];

        // Newton-Raphson method
        let mut rate = guess;
        let max_iterations = 100;
        let tolerance = 1e-7;

        for _ in 0..max_iterations {
            let mut xnpv = 0.0;
            let mut dxnpv = 0.0;

            for (i, &cf) in cash_flows.iter().enumerate() {
                let years = (dates[i] - base_date) / 365.0;
                let discount = (1.0f64 + rate).powf(years as f64);
                xnpv += cf / discount;
                dxnpv -= years * cf / ((1.0 + rate) * discount);
            }

            if (xnpv as f64).abs() < tolerance {
                return Ok(CellValue::Number(rate));
            }

            if (dxnpv as f64).abs() < 1e-10 {
                return Err(FormulaError::NumError);
            }

            rate = rate - xnpv / dxnpv;
        }

        Err(FormulaError::NumError) // Did not converge
    }

    // SLN(cost, salvage, life)
    // Calculates straight-line depreciation
    fn sln(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let cost = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let salvage = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let life = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        if life == 0.0 {
            return Err(FormulaError::DivByZero);
        }

        let depreciation = (cost - salvage) / life;
        Ok(CellValue::Number(depreciation))
    }

    // DB(cost, salvage, life, period, [month])
    // Calculates declining balance depreciation
    fn db(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let cost = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let salvage = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let life = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let period = match evaluator.evaluate(&args[3], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let month = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            12.0
        };

        if life == 0.0 || cost == 0.0 {
            return Err(FormulaError::NumError);
        }

        if period < 1.0 || period > life + 1.0 {
            return Err(FormulaError::NumError);
        }

        // Calculate depreciation rate
        let rate = 1.0 - (salvage / cost).powf(1.0 / life);
        let rate = (rate * 1000.0f64).round() / 1000.0; // Round to 3 decimal places

        // Calculate depreciation for the period
        let mut total_depreciation = 0.0;
        let mut book_value = cost;

        for p in 1..=period as i32 {
            let depreciation = if p == 1 {
                cost * rate * month / 12.0
            } else if p as f64 == life + 1.0 {
                book_value * rate * (12.0 - month) / 12.0
            } else {
                book_value * rate
            };

            if p == period as i32 {
                return Ok(CellValue::Number(depreciation));
            }

            book_value -= depreciation;
            total_depreciation += depreciation;
        }

        Ok(CellValue::Number(0.0))
    }

    // DDB(cost, salvage, life, period, [factor])
    // Calculates double declining balance depreciation
    fn ddb(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let cost = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let salvage = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let life = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let period = match evaluator.evaluate(&args[3], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let factor = if args.len() > 4 {
            match evaluator.evaluate(&args[4], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            2.0 // Default: double declining
        };

        if life == 0.0 {
            return Err(FormulaError::DivByZero);
        }

        if period < 1.0 || period > life {
            return Err(FormulaError::NumError);
        }

        let rate = factor / life;
        let mut book_value = cost;

        // Calculate depreciation up to the requested period
        for p in 1..=period as i32 {
            let depreciation = book_value * rate;

            // Don't depreciate below salvage value
            let actual_depreciation = if book_value - depreciation < salvage {
                book_value - salvage
            } else {
                depreciation
            };

            if p == period as i32 {
                return Ok(CellValue::Number(actual_depreciation.max(0.0)));
            }

            book_value -= actual_depreciation;
        }

        Ok(CellValue::Number(0.0))
    }

    // SYD(cost, salvage, life, period)
    // Calculates sum-of-years digits depreciation
    fn syd(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let cost = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let salvage = match evaluator.evaluate(&args[1], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let life = match evaluator.evaluate(&args[2], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        let period = match evaluator.evaluate(&args[3], cell_values)? {
            CellValue::Number(n) => n,
            _ => return Err(FormulaError::ValueError),
        };

        if life == 0.0 {
            return Err(FormulaError::DivByZero);
        }

        if period < 1.0 || period > life {
            return Err(FormulaError::NumError);
        }

        // Sum of years digits
        let syd = life * (life + 1.0) / 2.0;

        // Depreciation for this period
        let depreciation = (cost - salvage) * (life - period + 1.0) / syd;

        Ok(CellValue::Number(depreciation))
    }

    fn register_financial_functions(&mut self) {
        // Present/future value functions
        self.register("PV", FunctionCategory::Financial, 3, Some(5), Self::pv);
        self.register("FV", FunctionCategory::Financial, 3, Some(5), Self::fv);
        self.register("NPV", FunctionCategory::Financial, 2, None, Self::npv);

        // Payment functions
        self.register("PMT", FunctionCategory::Financial, 3, Some(5), Self::pmt);
        self.register("PPMT", FunctionCategory::Financial, 4, Some(6), Self::ppmt);
        self.register("IPMT", FunctionCategory::Financial, 4, Some(6), Self::ipmt);

        // Rate and period functions
        self.register("RATE", FunctionCategory::Financial, 3, Some(6), Self::rate);
        self.register("NPER", FunctionCategory::Financial, 3, Some(5), Self::nper);
        self.register("IRR", FunctionCategory::Financial, 1, Some(2), Self::irr);
        self.register("XIRR", FunctionCategory::Financial, 2, Some(3), Self::xirr);

        // Depreciation functions
        self.register("SLN", FunctionCategory::Financial, 3, Some(3), Self::sln);
        self.register("DB", FunctionCategory::Financial, 4, Some(5), Self::db);
        self.register("DDB", FunctionCategory::Financial, 4, Some(5), Self::ddb);
        self.register("SYD", FunctionCategory::Financial, 4, Some(4), Self::syd);
    }

    // Database function registration
    fn register_database_functions(&mut self) {
        self.register("DSUM", FunctionCategory::Database, 3, Some(3), Self::dsum);
        self.register(
            "DAVERAGE",
            FunctionCategory::Database,
            3,
            Some(3),
            Self::daverage,
        );
        self.register(
            "DCOUNT",
            FunctionCategory::Database,
            3,
            Some(3),
            Self::dcount,
        );
        self.register(
            "DCOUNTA",
            FunctionCategory::Database,
            3,
            Some(3),
            Self::dcounta,
        );
        self.register("DMAX", FunctionCategory::Database, 3, Some(3), Self::dmax);
        self.register("DMIN", FunctionCategory::Database, 3, Some(3), Self::dmin);
        self.register("DGET", FunctionCategory::Database, 3, Some(3), Self::dget);
    }

    // Helper function to parse criteria range and match records
    // Database functions use: database_range, field, criteria_range
    // The database_range has headers in the first row
    // The criteria_range has headers in the first row and criteria in subsequent rows
    fn match_database_criteria(
        &self,
        database_start: &super::parser::CellReference,
        database_end: &super::parser::CellReference,
        criteria_start: &super::parser::CellReference,
        criteria_end: &super::parser::CellReference,
        cell_values: &HashMap<String, CellValue>,
    ) -> Result<Vec<usize>, FormulaError> {
        // Parse database range
        let (db_start_col, db_start_row) = parse_cell_ref(&database_start.to_string())?;
        let (db_end_col, db_end_row) = parse_cell_ref(&database_end.to_string())?;

        // Parse criteria range
        let (crit_start_col, crit_start_row) = parse_cell_ref(&criteria_start.to_string())?;
        let (crit_end_col, crit_end_row) = parse_cell_ref(&criteria_end.to_string())?;

        // Read database headers (first row)
        let mut db_headers: HashMap<String, usize> = HashMap::new();
        for col in db_start_col..=db_end_col {
            let header_ref = format!("{}{}", super::dependency::col_to_letter(col), db_start_row);
            if let Some(CellValue::String(header)) = cell_values.get(&header_ref) {
                db_headers.insert(header.to_lowercase(), col);
            }
        }

        // Read criteria headers and values
        let mut criteria: Vec<(usize, Vec<CellValue>)> = Vec::new();
        for crit_col in crit_start_col..=crit_end_col {
            let crit_header_ref = format!(
                "{}{}",
                super::dependency::col_to_letter(crit_col),
                crit_start_row
            );
            if let Some(CellValue::String(crit_header)) = cell_values.get(&crit_header_ref) {
                // Find matching column in database
                if let Some(&db_col) = db_headers.get(&crit_header.to_lowercase()) {
                    // Collect criteria values for this column
                    let mut crit_values = Vec::new();
                    for crit_row in (crit_start_row + 1)..=crit_end_row {
                        let crit_val_ref =
                            format!("{}{}", super::dependency::col_to_letter(crit_col), crit_row);
                        let crit_val = cell_values
                            .get(&crit_val_ref)
                            .cloned()
                            .unwrap_or(CellValue::Empty);
                        if !matches!(crit_val, CellValue::Empty) {
                            crit_values.push(crit_val);
                        }
                    }
                    if !crit_values.is_empty() {
                        criteria.push((db_col, crit_values));
                    }
                }
            }
        }

        // Match records against criteria
        let mut matching_rows = Vec::new();
        for db_row in (db_start_row + 1)..=db_end_row {
            let mut row_matches = true;

            // Check if row matches all criteria (AND logic within a row)
            for (db_col, crit_values) in &criteria {
                let cell_ref = format!("{}{}", super::dependency::col_to_letter(*db_col), db_row);
                let cell_val = cell_values
                    .get(&cell_ref)
                    .cloned()
                    .unwrap_or(CellValue::Empty);

                // Check if cell value matches any of the criteria values (OR logic across criteria rows)
                let mut matches_any = false;
                for crit_val in crit_values {
                    if self.values_match(&cell_val, crit_val) {
                        matches_any = true;
                        break;
                    }
                }

                if !matches_any {
                    row_matches = false;
                    break;
                }
            }

            if row_matches {
                matching_rows.push(db_row);
            }
        }

        Ok(matching_rows)
    }

    // Helper to check if two values match (supports wildcards for strings)
    fn values_match(&self, cell_val: &CellValue, criteria_val: &CellValue) -> bool {
        match (cell_val, criteria_val) {
            (CellValue::Number(cv), CellValue::Number(crit)) => (cv - crit).abs() < f64::EPSILON,
            (CellValue::String(cv), CellValue::String(crit)) => {
                // Support simple wildcards: * (any characters) and ? (single character)
                if crit.contains('*') || crit.contains('?') {
                    self.wildcard_match(cv, crit)
                } else if crit.starts_with('>') || crit.starts_with('<') || crit.starts_with('=') {
                    // Support comparison operators
                    self.comparison_match(cv, crit)
                } else {
                    cv.eq_ignore_ascii_case(crit)
                }
            }
            (CellValue::Boolean(cv), CellValue::Boolean(crit)) => cv == crit,
            (CellValue::Empty, CellValue::Empty) => true,
            _ => false,
        }
    }

    // Simple wildcard matching
    fn wildcard_match(&self, text: &str, pattern: &str) -> bool {
        let text_lower = text.to_lowercase();
        let pattern_lower = pattern.to_lowercase();

        // Convert wildcard pattern to regex-like matching
        let mut pattern_chars = pattern_lower.chars().peekable();
        let mut text_chars = text_lower.chars().peekable();

        while let Some(p) = pattern_chars.next() {
            match p {
                '*' => {
                    // Match zero or more characters
                    if pattern_chars.peek().is_none() {
                        return true; // * at end matches everything
                    }
                    // Try to match rest of pattern at different positions
                    let remaining_pattern: String = pattern_chars.clone().collect();
                    let remaining_text: String = text_chars.clone().collect();
                    for i in 0..=remaining_text.len() {
                        let test_text: String = remaining_text.chars().skip(i).collect();
                        if self.wildcard_match(&test_text, &remaining_pattern) {
                            return true;
                        }
                    }
                    return false;
                }
                '?' => {
                    // Match exactly one character
                    if text_chars.next().is_none() {
                        return false;
                    }
                }
                _ => {
                    // Match exact character
                    if text_chars.next() != Some(p) {
                        return false;
                    }
                }
            }
        }

        text_chars.peek().is_none()
    }

    // Comparison matching for strings (e.g., ">5", "<=10")
    fn comparison_match(&self, text: &str, criteria: &str) -> bool {
        // Try to parse as numeric comparison
        if let Some(stripped) = criteria.strip_prefix(">=") {
            if let (Ok(text_num), Ok(crit_num)) = (text.parse::<f64>(), stripped.parse::<f64>()) {
                return text_num >= crit_num;
            }
            return text >= stripped;
        } else if let Some(stripped) = criteria.strip_prefix("<=") {
            if let (Ok(text_num), Ok(crit_num)) = (text.parse::<f64>(), stripped.parse::<f64>()) {
                return text_num <= crit_num;
            }
            return text <= stripped;
        } else if let Some(stripped) = criteria.strip_prefix("<>") {
            if let (Ok(text_num), Ok(crit_num)) = (text.parse::<f64>(), stripped.parse::<f64>()) {
                return (text_num - crit_num).abs() >= f64::EPSILON;
            }
            return text != stripped;
        } else if let Some(stripped) = criteria.strip_prefix('>') {
            if let (Ok(text_num), Ok(crit_num)) = (text.parse::<f64>(), stripped.parse::<f64>()) {
                return text_num > crit_num;
            }
            return text > stripped;
        } else if let Some(stripped) = criteria.strip_prefix('<') {
            if let (Ok(text_num), Ok(crit_num)) = (text.parse::<f64>(), stripped.parse::<f64>()) {
                return text_num < crit_num;
            }
            return text < stripped;
        } else if let Some(stripped) = criteria.strip_prefix('=') {
            if let (Ok(text_num), Ok(crit_num)) = (text.parse::<f64>(), stripped.parse::<f64>()) {
                return (text_num - crit_num).abs() < f64::EPSILON;
            }
            return text.eq_ignore_ascii_case(stripped);
        }

        false
    }

    // Helper to get field column index
    fn get_field_column(
        &self,
        database_start: &super::parser::CellReference,
        database_end: &super::parser::CellReference,
        field: &CellValue,
        cell_values: &HashMap<String, CellValue>,
    ) -> Result<usize, FormulaError> {
        let (db_start_col, db_start_row) = parse_cell_ref(&database_start.to_string())?;
        let (db_end_col, _) = parse_cell_ref(&database_end.to_string())?;

        match field {
            CellValue::Number(n) => {
                let col_index = *n as usize;
                if col_index < 1 || col_index > (db_end_col - db_start_col + 1) {
                    return Err(FormulaError::ValueError);
                }
                Ok(db_start_col + col_index - 1)
            }
            CellValue::String(field_name) => {
                // Search for field name in headers
                for col in db_start_col..=db_end_col {
                    let header_ref =
                        format!("{}{}", super::dependency::col_to_letter(col), db_start_row);
                    if let Some(CellValue::String(header)) = cell_values.get(&header_ref) {
                        if header.eq_ignore_ascii_case(field_name) {
                            return Ok(col);
                        }
                    }
                }
                Err(FormulaError::ValueError)
            }
            _ => Err(FormulaError::ValueError),
        }
    }

    // DSUM: Sum values in a field (column) of records that match criteria
    fn dsum(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        // Get database range
        let (database_start, database_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        // Get field
        let field = evaluator.evaluate(&args[1], cell_values)?;

        // Get criteria range
        let (criteria_start, criteria_end) = match &args[2] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        // Get field column
        let field_col = self.get_field_column(database_start, database_end, &field, cell_values)?;

        // Get matching rows
        let matching_rows = self.match_database_criteria(
            database_start,
            database_end,
            criteria_start,
            criteria_end,
            cell_values,
        )?;

        // Sum values in field column for matching rows
        let mut sum = 0.0;
        for row in matching_rows {
            let cell_ref = format!("{}{}", super::dependency::col_to_letter(field_col), row);
            if let Some(CellValue::Number(n)) = cell_values.get(&cell_ref) {
                sum += n;
            }
        }

        Ok(CellValue::Number(sum))
    }

    // DAVERAGE: Average values in a field of records that match criteria
    fn daverage(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let (database_start, database_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field = evaluator.evaluate(&args[1], cell_values)?;

        let (criteria_start, criteria_end) = match &args[2] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field_col = self.get_field_column(database_start, database_end, &field, cell_values)?;

        let matching_rows = self.match_database_criteria(
            database_start,
            database_end,
            criteria_start,
            criteria_end,
            cell_values,
        )?;

        let mut sum = 0.0;
        let mut count = 0;
        for row in matching_rows {
            let cell_ref = format!("{}{}", super::dependency::col_to_letter(field_col), row);
            if let Some(CellValue::Number(n)) = cell_values.get(&cell_ref) {
                sum += n;
                count += 1;
            }
        }

        if count == 0 {
            return Err(FormulaError::DivByZero);
        }

        Ok(CellValue::Number(sum / count as f64))
    }

    // DCOUNT: Count numeric values in a field of records that match criteria
    fn dcount(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let (database_start, database_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field = evaluator.evaluate(&args[1], cell_values)?;

        let (criteria_start, criteria_end) = match &args[2] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field_col = self.get_field_column(database_start, database_end, &field, cell_values)?;

        let matching_rows = self.match_database_criteria(
            database_start,
            database_end,
            criteria_start,
            criteria_end,
            cell_values,
        )?;

        let mut count = 0;
        for row in matching_rows {
            let cell_ref = format!("{}{}", super::dependency::col_to_letter(field_col), row);
            if let Some(CellValue::Number(_)) = cell_values.get(&cell_ref) {
                count += 1;
            }
        }

        Ok(CellValue::Number(count as f64))
    }

    // DCOUNTA: Count non-empty values in a field of records that match criteria
    fn dcounta(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let (database_start, database_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field = evaluator.evaluate(&args[1], cell_values)?;

        let (criteria_start, criteria_end) = match &args[2] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field_col = self.get_field_column(database_start, database_end, &field, cell_values)?;

        let matching_rows = self.match_database_criteria(
            database_start,
            database_end,
            criteria_start,
            criteria_end,
            cell_values,
        )?;

        let mut count = 0;
        for row in matching_rows {
            let cell_ref = format!("{}{}", super::dependency::col_to_letter(field_col), row);
            let cell_val = cell_values
                .get(&cell_ref)
                .cloned()
                .unwrap_or(CellValue::Empty);
            if !matches!(cell_val, CellValue::Empty) {
                count += 1;
            }
        }

        Ok(CellValue::Number(count as f64))
    }

    // DMAX: Find maximum value in a field of records that match criteria
    fn dmax(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let (database_start, database_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field = evaluator.evaluate(&args[1], cell_values)?;

        let (criteria_start, criteria_end) = match &args[2] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field_col = self.get_field_column(database_start, database_end, &field, cell_values)?;

        let matching_rows = self.match_database_criteria(
            database_start,
            database_end,
            criteria_start,
            criteria_end,
            cell_values,
        )?;

        let mut max_val = f64::NEG_INFINITY;
        let mut found = false;
        for row in matching_rows {
            let cell_ref = format!("{}{}", super::dependency::col_to_letter(field_col), row);
            if let Some(CellValue::Number(n)) = cell_values.get(&cell_ref) {
                if *n > max_val {
                    max_val = *n;
                    found = true;
                }
            }
        }

        if !found {
            return Ok(CellValue::Number(0.0));
        }

        Ok(CellValue::Number(max_val))
    }

    // DMIN: Find minimum value in a field of records that match criteria
    fn dmin(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let (database_start, database_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field = evaluator.evaluate(&args[1], cell_values)?;

        let (criteria_start, criteria_end) = match &args[2] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field_col = self.get_field_column(database_start, database_end, &field, cell_values)?;

        let matching_rows = self.match_database_criteria(
            database_start,
            database_end,
            criteria_start,
            criteria_end,
            cell_values,
        )?;

        let mut min_val = f64::INFINITY;
        let mut found = false;
        for row in matching_rows {
            let cell_ref = format!("{}{}", super::dependency::col_to_letter(field_col), row);
            if let Some(CellValue::Number(n)) = cell_values.get(&cell_ref) {
                if *n < min_val {
                    min_val = *n;
                    found = true;
                }
            }
        }

        if !found {
            return Ok(CellValue::Number(0.0));
        }

        Ok(CellValue::Number(min_val))
    }

    // DGET: Extract a single value from a field of records that match criteria
    fn dget(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        let (database_start, database_end) = match &args[0] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field = evaluator.evaluate(&args[1], cell_values)?;

        let (criteria_start, criteria_end) = match &args[2] {
            ExprNode::Range(start, end) => (start, end),
            _ => return Err(FormulaError::ValueError),
        };

        let field_col = self.get_field_column(database_start, database_end, &field, cell_values)?;

        let matching_rows = self.match_database_criteria(
            database_start,
            database_end,
            criteria_start,
            criteria_end,
            cell_values,
        )?;

        // DGET requires exactly one matching record
        if matching_rows.is_empty() {
            return Err(FormulaError::ValueError);
        }

        if matching_rows.len() > 1 {
            return Err(FormulaError::NumError);
        }

        let row = matching_rows[0];
        let cell_ref = format!("{}{}", super::dependency::col_to_letter(field_col), row);
        Ok(cell_values
            .get(&cell_ref)
            .cloned()
            .unwrap_or(CellValue::Empty))
    }

    // Array formula functions
    fn sort(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.is_empty() {
            return Err(FormulaError::ValueError);
        }

        // Evaluate the array argument
        let array_val = evaluator.evaluate(&args[0], cell_values)?;

        match array_val {
            CellValue::Array(arr) => {
                // Create a mutable copy to sort
                let mut elements = arr.clone();
                
                // Simple numeric sort - for more complex sorting we'd need comparison functions
                elements.sort_by(|a, b| {
                    match (a, b) {
                        (CellValue::Number(n1), CellValue::Number(n2)) => n1.partial_cmp(n2).unwrap_or(std::cmp::Ordering::Equal),
                        (CellValue::String(s1), CellValue::String(s2)) => s1.cmp(s2),
                        _ => std::cmp::Ordering::Equal, // Default comparison
                    }
                });

                Ok(CellValue::Array(elements))
            }
            _ => {
                // If it's not an array, return as-is
                Ok(array_val)
            }
        }
    }

    fn filter(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.len() < 2 {
            return Err(FormulaError::ValueError);
        }

        // First argument is the array to filter
        let array_val = evaluator.evaluate(&args[0], cell_values)?;
        // Second argument is the filter condition
        let condition = evaluator.evaluate(&args[1], cell_values)?;

        match (&array_val, &condition) {
            (CellValue::Array(arr), CellValue::Array(condition_arr)) => {
                // Filter array based on condition array
                let mut result = Vec::new();
                
                for (i, elem) in arr.iter().enumerate() {
                    // Get the corresponding condition value
                    let condition_val = if i < condition_arr.len() {
                        &condition_arr[i]
                    } else {
                        &CellValue::Boolean(false)
                    };
                    
                    // Check if the condition is true
                    if matches!(condition_val, CellValue::Boolean(true)) {
                        result.push(elem.clone());
                    }
                }
                
                Ok(CellValue::Array(result))
            }
            (CellValue::Array(arr), CellValue::Boolean(filter_bool)) => {
                // Filter entire array based on single condition
                if *filter_bool {
                    Ok(CellValue::Array(arr.clone()))
                } else {
                    Ok(CellValue::Array(Vec::new())) // Return empty array
                }
            }
            _ => {
                // If it's not an array, return as-is if condition is true, or empty
                if matches!(condition, CellValue::Boolean(true)) {
                    Ok(array_val)
                } else {
                    Ok(CellValue::Array(Vec::new()))
                }
            }
        }
    }

    fn unique(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.is_empty() {
            return Err(FormulaError::ValueError);
        }

        let array_val = evaluator.evaluate(&args[0], cell_values)?;

        match array_val {
            CellValue::Array(arr) => {
                // Remove duplicates while preserving order
                let mut unique_elements = Vec::new();
                let mut seen = std::collections::HashSet::new();
                
                for elem in arr {
                    // Create a simple string representation for comparison
                    let key = match &elem {
                        CellValue::Number(n) => n.to_string(),
                        CellValue::String(s) => s.clone(),
                        CellValue::Boolean(b) => b.to_string(),
                        CellValue::Empty => "empty".to_string(),
                        _ => format!("{:?}", elem), // For complex types
                    };
                    
                    if !seen.contains(&key) {
                        seen.insert(key);
                        unique_elements.push(elem);
                    }
                }
                
                Ok(CellValue::Array(unique_elements))
            }
            _ => {
                // If it's not an array, return as-is
                Ok(array_val)
            }
        }
    }

    fn sequence(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.is_empty() {
            return Err(FormulaError::ValueError);
        }

        // First argument: number of rows
        let rows = match evaluator.evaluate(&args[0], cell_values)? {
            CellValue::Number(n) => n as usize,
            _ => return Err(FormulaError::ValueError),
        };

        // Second argument: number of columns (optional, default 1)
        let cols = if args.len() > 1 {
            match evaluator.evaluate(&args[1], cell_values)? {
                CellValue::Number(n) => n as usize,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1
        };

        // Third argument: starting value (optional, default 1)
        let start = if args.len() > 2 {
            match evaluator.evaluate(&args[2], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1.0
        };

        // Fourth argument: step (optional, default 1)
        let step = if args.len() > 3 {
            match evaluator.evaluate(&args[3], cell_values)? {
                CellValue::Number(n) => n,
                _ => return Err(FormulaError::ValueError),
            }
        } else {
            1.0
        };

        // Generate the sequence
        let mut result = Vec::new();
        let total_elements = rows * cols;
        
        for i in 0..total_elements {
            let value = start + (i as f64) * step;
            result.push(CellValue::Number(value));
        }

        Ok(CellValue::Array(result))
    }

    fn transpose(
        &self,
        args: &[ExprNode],
        cell_values: &HashMap<String, CellValue>,
        evaluator: &mut Evaluator,
    ) -> Result<CellValue, FormulaError> {
        if args.is_empty() {
            return Err(FormulaError::ValueError);
        }

        let array_val = evaluator.evaluate(&args[0], cell_values)?;

        match array_val {
            CellValue::Array(arr) => {
                // For a simple 1D array, return a 1D array with one element per "row"
                // In a more advanced implementation, we would handle 2D arrays
                Ok(CellValue::Array(arr))
            }
            _ => {
                // If it's not an array, wrap it in a single-element array
                Ok(CellValue::Array(vec![array_val]))
            }
        }
    }

    fn register_array_functions(&mut self) {
        self.register("SORT", FunctionCategory::Math, 1, Some(1), Self::sort);
        self.register("FILTER", FunctionCategory::Math, 2, Some(2), Self::filter);
        self.register("UNIQUE", FunctionCategory::Math, 1, Some(1), Self::unique);
        self.register("SEQUENCE", FunctionCategory::Math, 1, Some(4), Self::sequence);
        self.register("TRANSPOSE", FunctionCategory::Math, 1, Some(1), Self::transpose);
    }
    
    /// Get all available function names for autocomplete
    pub fn get_all_function_names(&self) -> Vec<String> {
        self.functions.keys().cloned().collect()
    }
    
    /// Get functions that match a prefix for autocomplete
    pub fn get_functions_by_prefix(&self, prefix: &str) -> Vec<String> {
        let upper_prefix = prefix.to_uppercase();
        self.functions
            .keys()
            .filter(|name| name.starts_with(&upper_prefix))
            .cloned()
            .collect()
    }
    
    /// Get all functions with their metadata
    #[allow(dead_code)]
    pub fn get_all_functions_with_metadata(&self) -> Vec<(&String, &FunctionMetadata)> {
        self.functions.iter().collect()
    }
    
    /// Get function info for UI (without the implementation function)
    pub fn get_function_info(&self, name: &str) -> Option<FunctionInfo> {
        self.functions.get(&name.to_uppercase()).map(|metadata| {
            FunctionInfo {
                name: metadata.name.clone(),
                category: metadata.category.clone(),
                min_args: metadata.min_args,
                max_args: metadata.max_args,
            }
        })
    }
    
    /// Get all function info for UI (without implementation functions)
    pub fn get_all_function_info(&self) -> Vec<FunctionInfo> {
        self.functions.values().map(|metadata| {
            FunctionInfo {
                name: metadata.name.clone(),
                category: metadata.category.clone(),
                min_args: metadata.min_args,
                max_args: metadata.max_args,
            }
        }).collect()
    }
}
