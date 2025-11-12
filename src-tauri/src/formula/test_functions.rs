#[cfg(test)]
mod tests {
    use crate::formula::evaluator::{CellValue, Evaluator, ExprNode};
    use crate::formula::functions::FunctionRegistry;
    use crate::formula::parser::CellReference;
    use std::collections::HashMap;

    #[test]
    fn test_sum_function() {
        let registry = FunctionRegistry::new();
        let args = vec![
            ExprNode::Number(1.0),
            ExprNode::Number(2.0),
            ExprNode::Number(3.0),
        ];
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("SUM", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 6.0);
        }
    }

    #[test]
    fn test_average_function() {
        let registry = FunctionRegistry::new();
        let args = vec![
            ExprNode::Number(10.0),
            ExprNode::Number(20.0),
            ExprNode::Number(30.0),
        ];
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("AVERAGE", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 20.0);
        }
    }

    #[test]
    fn test_round_function() {
        let registry = FunctionRegistry::new();
        let args = vec![ExprNode::Number(3.14159), ExprNode::Number(2.0)];
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("ROUND", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 3.14);
        }
    }

    #[test]
    fn test_sqrt_function() {
        let registry = FunctionRegistry::new();
        let args = vec![ExprNode::Number(16.0)];
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("SQRT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 4.0);
        }
    }

    #[test]
    fn test_power_function() {
        let registry = FunctionRegistry::new();
        let args = vec![ExprNode::Number(2.0), ExprNode::Number(3.0)];
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("POWER", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 8.0);
        }
    }

    #[test]
    fn test_min_max_functions() {
        let registry = FunctionRegistry::new();
        let args = vec![
            ExprNode::Number(5.0),
            ExprNode::Number(2.0),
            ExprNode::Number(8.0),
            ExprNode::Number(1.0),
        ];
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let min_result = registry.call("MIN", &args, &cell_values, &mut evaluator);
        assert!(min_result.is_ok());
        if let Ok(CellValue::Number(n)) = min_result {
            assert_eq!(n, 1.0);
        }

        let max_result = registry.call("MAX", &args, &cell_values, &mut evaluator);
        assert!(max_result.is_ok());
        if let Ok(CellValue::Number(n)) = max_result {
            assert_eq!(n, 8.0);
        }
    }

    #[test]
    fn test_count_functions() {
        let registry = FunctionRegistry::new();
        let args = vec![
            ExprNode::Number(1.0),
            ExprNode::String("text".to_string()),
            ExprNode::Number(2.0),
        ];
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // COUNT should only count numbers
        let count_result = registry.call("COUNT", &args, &cell_values, &mut evaluator);
        assert!(count_result.is_ok());
        if let Ok(CellValue::Number(n)) = count_result {
            assert_eq!(n, 2.0);
        }

        // COUNTA should count all non-empty values
        let counta_result = registry.call("COUNTA", &args, &cell_values, &mut evaluator);
        assert!(counta_result.is_ok());
        if let Ok(CellValue::Number(n)) = counta_result {
            assert_eq!(n, 3.0);
        }
    }

    #[test]
    fn test_trigonometric_functions() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // Test SIN(0) = 0
        let sin_args = vec![ExprNode::Number(0.0)];
        let sin_result = registry.call("SIN", &sin_args, &cell_values, &mut evaluator);
        assert!(sin_result.is_ok());
        if let Ok(CellValue::Number(n)) = sin_result {
            assert!((n - 0.0).abs() < 1e-10);
        }

        // Test COS(0) = 1
        let cos_args = vec![ExprNode::Number(0.0)];
        let cos_result = registry.call("COS", &cos_args, &cell_values, &mut evaluator);
        assert!(cos_result.is_ok());
        if let Ok(CellValue::Number(n)) = cos_result {
            assert!((n - 1.0).abs() < 1e-10);
        }
    }

    #[test]
    fn test_logarithmic_functions() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // Test LN(e) = 1
        let ln_args = vec![ExprNode::Number(std::f64::consts::E)];
        let ln_result = registry.call("LN", &ln_args, &cell_values, &mut evaluator);
        assert!(ln_result.is_ok());
        if let Ok(CellValue::Number(n)) = ln_result {
            assert!((n - 1.0).abs() < 1e-10);
        }

        // Test LOG10(100) = 2
        let log10_args = vec![ExprNode::Number(100.0)];
        let log10_result = registry.call("LOG10", &log10_args, &cell_values, &mut evaluator);
        assert!(log10_result.is_ok());
        if let Ok(CellValue::Number(n)) = log10_result {
            assert!((n - 2.0).abs() < 1e-10);
        }
    }

    #[test]
    fn test_median_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // Odd number of values
        let args_odd = vec![
            ExprNode::Number(1.0),
            ExprNode::Number(3.0),
            ExprNode::Number(5.0),
        ];
        let result_odd = registry.call("MEDIAN", &args_odd, &cell_values, &mut evaluator);
        assert!(result_odd.is_ok());
        if let Ok(CellValue::Number(n)) = result_odd {
            assert_eq!(n, 3.0);
        }

        // Even number of values
        let args_even = vec![
            ExprNode::Number(1.0),
            ExprNode::Number(2.0),
            ExprNode::Number(3.0),
            ExprNode::Number(4.0),
        ];
        let result_even = registry.call("MEDIAN", &args_even, &cell_values, &mut evaluator);
        assert!(result_even.is_ok());
        if let Ok(CellValue::Number(n)) = result_even {
            assert_eq!(n, 2.5);
        }
    }

    // Text function tests
    #[test]
    fn test_left_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![
            ExprNode::String("Hello World".to_string()),
            ExprNode::Number(5.0),
        ];
        let result = registry.call("LEFT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "Hello");
        }
    }

    #[test]
    fn test_right_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![
            ExprNode::String("Hello World".to_string()),
            ExprNode::Number(5.0),
        ];
        let result = registry.call("RIGHT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "World");
        }
    }

    #[test]
    fn test_mid_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![
            ExprNode::String("Hello World".to_string()),
            ExprNode::Number(7.0), // Start at position 7 (1-based)
            ExprNode::Number(5.0), // Extract 5 characters
        ];
        let result = registry.call("MID", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "World");
        }
    }

    #[test]
    fn test_len_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![ExprNode::String("Hello".to_string())];
        let result = registry.call("LEN", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 5.0);
        }
    }

    #[test]
    fn test_upper_lower_functions() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![ExprNode::String("Hello World".to_string())];

        let upper_result = registry.call("UPPER", &args, &cell_values, &mut evaluator);
        assert!(upper_result.is_ok());
        if let Ok(CellValue::String(s)) = upper_result {
            assert_eq!(s, "HELLO WORLD");
        }

        let lower_result = registry.call("LOWER", &args, &cell_values, &mut evaluator);
        assert!(lower_result.is_ok());
        if let Ok(CellValue::String(s)) = lower_result {
            assert_eq!(s, "hello world");
        }
    }

    #[test]
    fn test_proper_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![ExprNode::String("hello world".to_string())];
        let result = registry.call("PROPER", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "Hello World");
        }
    }

    #[test]
    fn test_trim_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![ExprNode::String("  Hello   World  ".to_string())];
        let result = registry.call("TRIM", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "Hello World");
        }
    }

    #[test]
    fn test_find_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![
            ExprNode::String("World".to_string()),
            ExprNode::String("Hello World".to_string()),
        ];
        let result = registry.call("FIND", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 7.0); // 1-based position
        }
    }

    #[test]
    fn test_search_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // SEARCH is case-insensitive
        let args = vec![
            ExprNode::String("world".to_string()),
            ExprNode::String("Hello World".to_string()),
        ];
        let result = registry.call("SEARCH", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 7.0);
        }
    }

    #[test]
    fn test_concatenate_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![
            ExprNode::String("Hello".to_string()),
            ExprNode::String(" ".to_string()),
            ExprNode::String("World".to_string()),
        ];
        let result = registry.call("CONCATENATE", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "Hello World");
        }
    }

    #[test]
    fn test_substitute_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![
            ExprNode::String("Hello World World".to_string()),
            ExprNode::String("World".to_string()),
            ExprNode::String("Universe".to_string()),
        ];
        let result = registry.call("SUBSTITUTE", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "Hello Universe Universe");
        }
    }

    #[test]
    fn test_replace_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![
            ExprNode::String("Hello World".to_string()),
            ExprNode::Number(7.0), // Start position (1-based)
            ExprNode::Number(5.0), // Number of characters to replace
            ExprNode::String("Universe".to_string()),
        ];
        let result = registry.call("REPLACE", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "Hello Universe");
        }
    }

    #[test]
    fn test_value_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let args = vec![ExprNode::String("123.45".to_string())];
        let result = registry.call("VALUE", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 123.45);
        }
    }

    // Date/Time function tests
    #[test]
    fn test_date_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // DATE(2024, 1, 1) should return Excel serial for January 1, 2024
        let args = vec![
            ExprNode::Number(2024.0),
            ExprNode::Number(1.0),
            ExprNode::Number(1.0),
        ];
        let result = registry.call("DATE", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            // Excel serial for 2024-01-01 is 45292
            assert_eq!(n, 45292.0);
        }
    }

    #[test]
    fn test_year_month_day_functions() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // Use Excel serial for 2024-06-15 (45287 + 165 days)
        let date_serial = 45457.0;

        let year_args = vec![ExprNode::Number(date_serial)];
        let year_result = registry.call("YEAR", &year_args, &cell_values, &mut evaluator);
        assert!(year_result.is_ok());
        if let Ok(CellValue::Number(n)) = year_result {
            assert_eq!(n, 2024.0);
        }

        let month_args = vec![ExprNode::Number(date_serial)];
        let month_result = registry.call("MONTH", &month_args, &cell_values, &mut evaluator);
        assert!(month_result.is_ok());
        if let Ok(CellValue::Number(n)) = month_result {
            assert_eq!(n, 6.0);
        }

        let day_args = vec![ExprNode::Number(date_serial)];
        let day_result = registry.call("DAY", &day_args, &cell_values, &mut evaluator);
        assert!(day_result.is_ok());
        if let Ok(CellValue::Number(n)) = day_result {
            assert_eq!(n, 15.0);
        }
    }

    #[test]
    fn test_weekday_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // 2024-01-01 is a Monday
        let date_serial = 45292.0;

        // Default return type (1 = Sunday, 2 = Monday, etc.)
        let args1 = vec![ExprNode::Number(date_serial)];
        let result1 = registry.call("WEEKDAY", &args1, &cell_values, &mut evaluator);
        assert!(result1.is_ok());
        if let Ok(CellValue::Number(n)) = result1 {
            assert_eq!(n, 2.0); // Monday = 2
        }

        // Return type 2 (1 = Monday, 2 = Tuesday, etc.)
        let args2 = vec![ExprNode::Number(date_serial), ExprNode::Number(2.0)];
        let result2 = registry.call("WEEKDAY", &args2, &cell_values, &mut evaluator);
        assert!(result2.is_ok());
        if let Ok(CellValue::Number(n)) = result2 {
            assert_eq!(n, 1.0); // Monday = 1
        }
    }

    #[test]
    fn test_time_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // TIME(12, 30, 0) should return 0.520833... (12.5 hours / 24 hours)
        let args = vec![
            ExprNode::Number(12.0),
            ExprNode::Number(30.0),
            ExprNode::Number(0.0),
        ];
        let result = registry.call("TIME", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert!((n - 0.520833).abs() < 0.0001);
        }
    }

    #[test]
    fn test_hour_minute_second_functions() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // Serial for a date with time 14:30:45
        let time_fraction = (14.0 * 3600.0 + 30.0 * 60.0 + 45.0) / 86400.0;
        let datetime_serial = 45292.0 + time_fraction;

        let hour_args = vec![ExprNode::Number(datetime_serial)];
        let hour_result = registry.call("HOUR", &hour_args, &cell_values, &mut evaluator);
        assert!(hour_result.is_ok());
        if let Ok(CellValue::Number(n)) = hour_result {
            assert_eq!(n, 14.0);
        }

        let minute_args = vec![ExprNode::Number(datetime_serial)];
        let minute_result = registry.call("MINUTE", &minute_args, &cell_values, &mut evaluator);
        assert!(minute_result.is_ok());
        if let Ok(CellValue::Number(n)) = minute_result {
            assert_eq!(n, 30.0);
        }

        let second_args = vec![ExprNode::Number(datetime_serial)];
        let second_result = registry.call("SECOND", &second_args, &cell_values, &mut evaluator);
        assert!(second_result.is_ok());
        if let Ok(CellValue::Number(n)) = second_result {
            assert_eq!(n, 45.0);
        }
    }

    #[test]
    fn test_days_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // Days between 2024-01-01 and 2024-01-31
        let start_date = 45292.0; // 2024-01-01
        let end_date = 45322.0; // 2024-01-31

        let args = vec![ExprNode::Number(end_date), ExprNode::Number(start_date)];
        let result = registry.call("DAYS", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 30.0);
        }
    }

    #[test]
    fn test_datedif_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // Test DATEDIF with "D" (days)
        let start_date = 45292.0; // 2024-01-01
        let end_date = 45322.0; // 2024-01-31

        let args_days = vec![
            ExprNode::Number(start_date),
            ExprNode::Number(end_date),
            ExprNode::String("D".to_string()),
        ];
        let result_days = registry.call("DATEDIF", &args_days, &cell_values, &mut evaluator);
        assert!(result_days.is_ok());
        if let Ok(CellValue::Number(n)) = result_days {
            assert_eq!(n, 30.0);
        }

        // Test DATEDIF with "M" (months)
        let args_months = vec![
            ExprNode::Number(start_date),
            ExprNode::Number(end_date),
            ExprNode::String("M".to_string()),
        ];
        let result_months = registry.call("DATEDIF", &args_months, &cell_values, &mut evaluator);
        assert!(result_months.is_ok());
        if let Ok(CellValue::Number(n)) = result_months {
            assert_eq!(n, 0.0); // Less than 1 complete month
        }
    }

    #[test]
    fn test_networkdays_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // Count working days from Monday 2024-01-01 to Friday 2024-01-05
        // Should be 5 days (all weekdays)
        let start_date = 45292.0; // 2024-01-01 (Monday)
        let end_date = 45296.0; // 2024-01-05 (Friday)

        let args = vec![ExprNode::Number(start_date), ExprNode::Number(end_date)];
        let result = registry.call("NETWORKDAYS", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 5.0);
        }
    }

    #[test]
    fn test_today_now_functions() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // TODAY should return a number (Excel serial date)
        let today_args = vec![];
        let today_result = registry.call("TODAY", &today_args, &cell_values, &mut evaluator);
        assert!(today_result.is_ok());
        if let Ok(CellValue::Number(n)) = today_result {
            // Should be a reasonable date (after 2020-01-01 which is ~43831)
            assert!(n > 43831.0);
        }

        // NOW should return a number with time component
        let now_args = vec![];
        let now_result = registry.call("NOW", &now_args, &cell_values, &mut evaluator);
        assert!(now_result.is_ok());
        if let Ok(CellValue::Number(n)) = now_result {
            // Should be a reasonable datetime (after 2020-01-01)
            assert!(n > 43831.0);
            // Should have a fractional part (time component)
            assert!(n.fract() > 0.0);
        }
    }

    #[test]
    fn test_vlookup_exact_match() {
        let registry = FunctionRegistry::new();

        // Create a simple lookup table in cells
        let mut cell_values = HashMap::new();
        cell_values.insert("A1".to_string(), CellValue::String("Apple".to_string()));
        cell_values.insert("B1".to_string(), CellValue::Number(1.0));
        cell_values.insert("A2".to_string(), CellValue::String("Banana".to_string()));
        cell_values.insert("B2".to_string(), CellValue::Number(2.0));
        cell_values.insert("A3".to_string(), CellValue::String("Cherry".to_string()));
        cell_values.insert("B3".to_string(), CellValue::Number(3.0));

        let args = vec![
            ExprNode::String("Banana".to_string()),
            ExprNode::Range(
                CellReference {
                    col: "A".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "B".to_string(),
                    row: "3".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
            ExprNode::Number(2.0),    // Return column 2
            ExprNode::Boolean(false), // Exact match
        ];

        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("VLOOKUP", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 2.0);
        }
    }

    #[test]
    fn test_hlookup_exact_match() {
        let registry = FunctionRegistry::new();

        // Create a horizontal lookup table
        let mut cell_values = HashMap::new();
        cell_values.insert("A1".to_string(), CellValue::String("Apple".to_string()));
        cell_values.insert("B1".to_string(), CellValue::String("Banana".to_string()));
        cell_values.insert("C1".to_string(), CellValue::String("Cherry".to_string()));
        cell_values.insert("A2".to_string(), CellValue::Number(1.0));
        cell_values.insert("B2".to_string(), CellValue::Number(2.0));
        cell_values.insert("C2".to_string(), CellValue::Number(3.0));

        let args = vec![
            ExprNode::String("Banana".to_string()),
            ExprNode::Range(
                CellReference {
                    col: "A".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "C".to_string(),
                    row: "2".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
            ExprNode::Number(2.0),    // Return row 2
            ExprNode::Boolean(false), // Exact match
        ];

        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("HLOOKUP", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 2.0);
        }
    }

    #[test]
    fn test_index_function() {
        let registry = FunctionRegistry::new();

        // Create a 3x3 array
        let mut cell_values = HashMap::new();
        cell_values.insert("A1".to_string(), CellValue::Number(1.0));
        cell_values.insert("B1".to_string(), CellValue::Number(2.0));
        cell_values.insert("C1".to_string(), CellValue::Number(3.0));
        cell_values.insert("A2".to_string(), CellValue::Number(4.0));
        cell_values.insert("B2".to_string(), CellValue::Number(5.0));
        cell_values.insert("C2".to_string(), CellValue::Number(6.0));
        cell_values.insert("A3".to_string(), CellValue::Number(7.0));
        cell_values.insert("B3".to_string(), CellValue::Number(8.0));
        cell_values.insert("C3".to_string(), CellValue::Number(9.0));

        let args = vec![
            ExprNode::Range(
                CellReference {
                    col: "A".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "C".to_string(),
                    row: "3".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
            ExprNode::Number(2.0), // Row 2
            ExprNode::Number(2.0), // Column 2
        ];

        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("INDEX", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 5.0); // Should return B2
        }
    }

    #[test]
    fn test_match_exact() {
        let registry = FunctionRegistry::new();

        // Create a vertical array
        let mut cell_values = HashMap::new();
        cell_values.insert("A1".to_string(), CellValue::String("Apple".to_string()));
        cell_values.insert("A2".to_string(), CellValue::String("Banana".to_string()));
        cell_values.insert("A3".to_string(), CellValue::String("Cherry".to_string()));

        let args = vec![
            ExprNode::String("Banana".to_string()),
            ExprNode::Range(
                CellReference {
                    col: "A".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "A".to_string(),
                    row: "3".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
            ExprNode::Number(0.0), // Exact match
        ];

        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("MATCH", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 2.0); // Banana is at position 2
        }
    }

    #[test]
    fn test_row_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();

        let args = vec![ExprNode::CellRef(CellReference {
            col: "B".to_string(),
            row: "5".to_string(),
            col_absolute: false,
            row_absolute: false,
        })];

        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("ROW", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 5.0);
        }
    }

    #[test]
    fn test_column_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();

        let args = vec![ExprNode::CellRef(CellReference {
            col: "C".to_string(),
            row: "1".to_string(),
            col_absolute: false,
            row_absolute: false,
        })];

        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("COLUMN", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 3.0); // Column C is column 3
        }
    }

    #[test]
    fn test_choose_function() {
        let registry = FunctionRegistry::new();
        let cell_values = HashMap::new();

        let args = vec![
            ExprNode::Number(2.0), // Choose the 2nd value
            ExprNode::String("Apple".to_string()),
            ExprNode::String("Banana".to_string()),
            ExprNode::String("Cherry".to_string()),
        ];

        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("CHOOSE", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "Banana");
        }
    }

    #[test]
    fn test_indirect_function() {
        let registry = FunctionRegistry::new();

        let mut cell_values = HashMap::new();
        cell_values.insert("B5".to_string(), CellValue::Number(42.0));

        let args = vec![ExprNode::String("B5".to_string())];

        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("INDIRECT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 42.0);
        }
    }

    #[test]
    fn test_offset_function() {
        let registry = FunctionRegistry::new();

        let mut cell_values = HashMap::new();
        cell_values.insert("A1".to_string(), CellValue::Number(1.0));
        cell_values.insert("B2".to_string(), CellValue::Number(5.0));
        cell_values.insert("C3".to_string(), CellValue::Number(9.0));

        let args = vec![
            ExprNode::CellRef(CellReference {
                col: "A".to_string(),
                row: "1".to_string(),
                col_absolute: false,
                row_absolute: false,
            }),
            ExprNode::Number(1.0), // Offset 1 row down
            ExprNode::Number(1.0), // Offset 1 column right
        ];

        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let result = registry.call("OFFSET", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 5.0); // Should return B2
        }
    }

    #[test]
    fn test_if_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // Test IF with true condition
        let args = vec![
            ExprNode::Boolean(true),
            ExprNode::Number(10.0),
            ExprNode::Number(20.0),
        ];
        let result = registry.call("IF", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 10.0);
        }

        // Test IF with false condition
        let args = vec![
            ExprNode::Boolean(false),
            ExprNode::Number(10.0),
            ExprNode::Number(20.0),
        ];
        let result = registry.call("IF", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 20.0);
        }
    }

    #[test]
    fn test_and_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // All true
        let args = vec![
            ExprNode::Boolean(true),
            ExprNode::Boolean(true),
            ExprNode::Boolean(true),
        ];
        let result = registry.call("AND", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, true);
        }

        // One false
        let args = vec![
            ExprNode::Boolean(true),
            ExprNode::Boolean(false),
            ExprNode::Boolean(true),
        ];
        let result = registry.call("AND", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, false);
        }
    }

    #[test]
    fn test_or_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // All false
        let args = vec![ExprNode::Boolean(false), ExprNode::Boolean(false)];
        let result = registry.call("OR", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, false);
        }

        // One true
        let args = vec![
            ExprNode::Boolean(false),
            ExprNode::Boolean(true),
            ExprNode::Boolean(false),
        ];
        let result = registry.call("OR", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, true);
        }
    }

    #[test]
    fn test_not_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        let args = vec![ExprNode::Boolean(true)];
        let result = registry.call("NOT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, false);
        }

        let args = vec![ExprNode::Boolean(false)];
        let result = registry.call("NOT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, true);
        }
    }

    #[test]
    fn test_isnumber_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        let args = vec![ExprNode::Number(42.0)];
        let result = registry.call("ISNUMBER", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, true);
        }

        let args = vec![ExprNode::String("text".to_string())];
        let result = registry.call("ISNUMBER", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, false);
        }
    }

    #[test]
    fn test_istext_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        let args = vec![ExprNode::String("hello".to_string())];
        let result = registry.call("ISTEXT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, true);
        }

        let args = vec![ExprNode::Number(42.0)];
        let result = registry.call("ISTEXT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Boolean(b)) = result {
            assert_eq!(b, false);
        }
    }

    #[test]
    fn test_pv_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // PV(rate=5%, nper=10, pmt=-100)
        let args = vec![
            ExprNode::Number(0.05),
            ExprNode::Number(10.0),
            ExprNode::Number(-100.0),
        ];
        let result = registry.call("PV", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert!((n - 772.17).abs() < 1.0); // Approximate check
        }
    }

    #[test]
    fn test_fv_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // FV(rate=5%, nper=10, pmt=-100)
        let args = vec![
            ExprNode::Number(0.05),
            ExprNode::Number(10.0),
            ExprNode::Number(-100.0),
        ];
        let result = registry.call("FV", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert!((n - 1257.79).abs() < 1.0); // Approximate check
        }
    }

    #[test]
    fn test_pmt_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // PMT(rate=5%, nper=10, pv=1000)
        let args = vec![
            ExprNode::Number(0.05),
            ExprNode::Number(10.0),
            ExprNode::Number(1000.0),
        ];
        let result = registry.call("PMT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert!((n + 129.50).abs() < 1.0); // Approximate check (negative because it's a payment)
        }
    }

    #[test]
    fn test_nper_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // NPER(rate=5%, pmt=-100, pv=1000)
        let args = vec![
            ExprNode::Number(0.05),
            ExprNode::Number(-100.0),
            ExprNode::Number(1000.0),
        ];
        let result = registry.call("NPER", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert!(n > 0.0 && n < 20.0); // Should be around 15 periods
        }
    }

    #[test]
    fn test_sln_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // SLN(cost=10000, salvage=1000, life=5)
        let args = vec![
            ExprNode::Number(10000.0),
            ExprNode::Number(1000.0),
            ExprNode::Number(5.0),
        ];
        let result = registry.call("SLN", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 1800.0); // (10000 - 1000) / 5 = 1800
        }
    }

    #[test]
    fn test_ddb_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // DDB(cost=10000, salvage=1000, life=5, period=1)
        let args = vec![
            ExprNode::Number(10000.0),
            ExprNode::Number(1000.0),
            ExprNode::Number(5.0),
            ExprNode::Number(1.0),
        ];
        let result = registry.call("DDB", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert!((n - 4000.0).abs() < 1.0); // First year double declining balance
        }
    }

    #[test]
    fn test_syd_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);
        let cell_values = HashMap::new();

        // SYD(cost=10000, salvage=1000, life=5, period=1)
        let args = vec![
            ExprNode::Number(10000.0),
            ExprNode::Number(1000.0),
            ExprNode::Number(5.0),
            ExprNode::Number(1.0),
        ];
        let result = registry.call("SYD", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 3000.0); // (10000-1000) * 5/15 = 3000
        }
    }

    #[test]
    fn test_dsum_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        // Create a simple database
        // A1:C4 = database with headers: Name, Age, Salary
        // D1:D2 = criteria: Age > 25
        let mut cell_values = HashMap::new();

        // Database headers
        cell_values.insert("A1".to_string(), CellValue::String("Name".to_string()));
        cell_values.insert("B1".to_string(), CellValue::String("Age".to_string()));
        cell_values.insert("C1".to_string(), CellValue::String("Salary".to_string()));

        // Database records
        cell_values.insert("A2".to_string(), CellValue::String("John".to_string()));
        cell_values.insert("B2".to_string(), CellValue::Number(30.0));
        cell_values.insert("C2".to_string(), CellValue::Number(50000.0));

        cell_values.insert("A3".to_string(), CellValue::String("Jane".to_string()));
        cell_values.insert("B3".to_string(), CellValue::Number(25.0));
        cell_values.insert("C3".to_string(), CellValue::Number(45000.0));

        cell_values.insert("A4".to_string(), CellValue::String("Bob".to_string()));
        cell_values.insert("B4".to_string(), CellValue::Number(35.0));
        cell_values.insert("C4".to_string(), CellValue::Number(60000.0));

        // Criteria
        cell_values.insert("D1".to_string(), CellValue::String("Age".to_string()));
        cell_values.insert("D2".to_string(), CellValue::String(">25".to_string()));

        let args = vec![
            ExprNode::Range(
                CellReference {
                    col: "A".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "C".to_string(),
                    row: "4".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
            ExprNode::String("Salary".to_string()),
            ExprNode::Range(
                CellReference {
                    col: "D".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "D".to_string(),
                    row: "2".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
        ];

        let result = registry.call("DSUM", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 110000.0); // 50000 + 60000 (John and Bob have age > 25)
        }
    }

    #[test]
    fn test_daverage_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let mut cell_values = HashMap::new();

        // Database
        cell_values.insert("A1".to_string(), CellValue::String("Name".to_string()));
        cell_values.insert("B1".to_string(), CellValue::String("Score".to_string()));

        cell_values.insert("A2".to_string(), CellValue::String("Alice".to_string()));
        cell_values.insert("B2".to_string(), CellValue::Number(85.0));

        cell_values.insert("A3".to_string(), CellValue::String("Bob".to_string()));
        cell_values.insert("B3".to_string(), CellValue::Number(90.0));

        cell_values.insert("A4".to_string(), CellValue::String("Charlie".to_string()));
        cell_values.insert("B4".to_string(), CellValue::Number(95.0));

        // Criteria (all records)
        cell_values.insert("C1".to_string(), CellValue::String("Name".to_string()));
        cell_values.insert("C2".to_string(), CellValue::String("*".to_string()));

        let args = vec![
            ExprNode::Range(
                CellReference {
                    col: "A".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "B".to_string(),
                    row: "4".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
            ExprNode::String("Score".to_string()),
            ExprNode::Range(
                CellReference {
                    col: "C".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "C".to_string(),
                    row: "2".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
        ];

        let result = registry.call("DAVERAGE", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 90.0); // (85 + 90 + 95) / 3
        }
    }

    #[test]
    fn test_dcount_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let mut cell_values = HashMap::new();

        // Database
        cell_values.insert("A1".to_string(), CellValue::String("Product".to_string()));
        cell_values.insert("B1".to_string(), CellValue::String("Quantity".to_string()));

        cell_values.insert("A2".to_string(), CellValue::String("Apple".to_string()));
        cell_values.insert("B2".to_string(), CellValue::Number(10.0));

        cell_values.insert("A3".to_string(), CellValue::String("Banana".to_string()));
        cell_values.insert("B3".to_string(), CellValue::Number(15.0));

        cell_values.insert("A4".to_string(), CellValue::String("Orange".to_string()));
        cell_values.insert("B4".to_string(), CellValue::Number(8.0));

        // Criteria: Quantity >= 10
        cell_values.insert("C1".to_string(), CellValue::String("Quantity".to_string()));
        cell_values.insert("C2".to_string(), CellValue::String(">=10".to_string()));

        let args = vec![
            ExprNode::Range(
                CellReference {
                    col: "A".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "B".to_string(),
                    row: "4".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
            ExprNode::String("Quantity".to_string()),
            ExprNode::Range(
                CellReference {
                    col: "C".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "C".to_string(),
                    row: "2".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
        ];

        let result = registry.call("DCOUNT", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::Number(n)) = result {
            assert_eq!(n, 2.0); // Apple (10) and Banana (15)
        }
    }

    #[test]
    fn test_dmax_dmin_functions() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let mut cell_values = HashMap::new();

        // Database
        cell_values.insert("A1".to_string(), CellValue::String("Item".to_string()));
        cell_values.insert("B1".to_string(), CellValue::String("Price".to_string()));

        cell_values.insert("A2".to_string(), CellValue::String("Item1".to_string()));
        cell_values.insert("B2".to_string(), CellValue::Number(100.0));

        cell_values.insert("A3".to_string(), CellValue::String("Item2".to_string()));
        cell_values.insert("B3".to_string(), CellValue::Number(200.0));

        cell_values.insert("A4".to_string(), CellValue::String("Item3".to_string()));
        cell_values.insert("B4".to_string(), CellValue::Number(150.0));

        // Criteria (all)
        cell_values.insert("C1".to_string(), CellValue::String("Item".to_string()));
        cell_values.insert("C2".to_string(), CellValue::String("*".to_string()));

        let args = vec![
            ExprNode::Range(
                CellReference {
                    col: "A".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "B".to_string(),
                    row: "4".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
            ExprNode::String("Price".to_string()),
            ExprNode::Range(
                CellReference {
                    col: "C".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "C".to_string(),
                    row: "2".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
        ];

        let result_max = registry.call("DMAX", &args, &cell_values, &mut evaluator);
        assert!(result_max.is_ok());
        if let Ok(CellValue::Number(n)) = result_max {
            assert_eq!(n, 200.0);
        }

        let result_min = registry.call("DMIN", &args, &cell_values, &mut evaluator);
        assert!(result_min.is_ok());
        if let Ok(CellValue::Number(n)) = result_min {
            assert_eq!(n, 100.0);
        }
    }

    #[test]
    fn test_dget_function() {
        let registry = FunctionRegistry::new();
        let tokens = vec![];
        let mut evaluator = Evaluator::new(tokens);

        let mut cell_values = HashMap::new();

        // Database
        cell_values.insert("A1".to_string(), CellValue::String("ID".to_string()));
        cell_values.insert("B1".to_string(), CellValue::String("Name".to_string()));
        cell_values.insert("C1".to_string(), CellValue::String("Value".to_string()));

        cell_values.insert("A2".to_string(), CellValue::Number(1.0));
        cell_values.insert("B2".to_string(), CellValue::String("Alpha".to_string()));
        cell_values.insert("C2".to_string(), CellValue::Number(100.0));

        cell_values.insert("A3".to_string(), CellValue::Number(2.0));
        cell_values.insert("B3".to_string(), CellValue::String("Beta".to_string()));
        cell_values.insert("C3".to_string(), CellValue::Number(200.0));

        // Criteria: ID = 2
        cell_values.insert("D1".to_string(), CellValue::String("ID".to_string()));
        cell_values.insert("D2".to_string(), CellValue::Number(2.0));

        let args = vec![
            ExprNode::Range(
                CellReference {
                    col: "A".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "C".to_string(),
                    row: "3".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
            ExprNode::String("Name".to_string()),
            ExprNode::Range(
                CellReference {
                    col: "D".to_string(),
                    row: "1".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
                CellReference {
                    col: "D".to_string(),
                    row: "2".to_string(),
                    col_absolute: false,
                    row_absolute: false,
                },
            ),
        ];

        let result = registry.call("DGET", &args, &cell_values, &mut evaluator);
        assert!(result.is_ok());
        if let Ok(CellValue::String(s)) = result {
            assert_eq!(s, "Beta");
        }
    }
}
