// Temporary file to test compilation
#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::formula::parser::TokenType;
    use std::collections::HashMap;

    #[test]
    fn test_basic_arithmetic() {
        let input = "=2+3".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let cell_values = HashMap::new();
        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Number(n) = result {
            assert_eq!(n, 5.0);
        } else {
            panic!("Expected number");
        }
    }

    #[test]
    fn test_comparison() {
        let input = "=5>3".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let cell_values = HashMap::new();
        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Boolean(b) = result {
            assert!(b);
        } else {
            panic!("Expected boolean");
        }
    }

    #[test]
    fn test_cell_reference() {
        let input = "=A1+B1".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let mut cell_values = HashMap::new();
        cell_values.insert("A1".to_string(), CellValue::Number(10.0));
        cell_values.insert("B1".to_string(), CellValue::Number(20.0));

        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Number(n) = result {
            assert_eq!(n, 30.0);
        } else {
            panic!("Expected number");
        }
    }

    #[test]
    fn test_absolute_reference() {
        let input = "=$A$1".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();

        // Check that we parsed an absolute reference
        assert!(tokens.len() > 0);
        if let TokenType::CellRef(cell_ref) = &tokens[0].token_type {
            assert!(cell_ref.col_absolute);
            assert!(cell_ref.row_absolute);
            assert_eq!(cell_ref.col, "A");
            assert_eq!(cell_ref.row, "1");
        } else {
            panic!("Expected cell reference");
        }
    }

    #[test]
    fn test_range() {
        let input = "=SUM(A1:A3)".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let mut cell_values = HashMap::new();
        cell_values.insert("A1".to_string(), CellValue::Number(1.0));
        cell_values.insert("A2".to_string(), CellValue::Number(2.0));
        cell_values.insert("A3".to_string(), CellValue::Number(3.0));

        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Number(n) = result {
            assert_eq!(n, 6.0);
        } else {
            panic!("Expected number");
        }
    }

    #[test]
    fn test_if_function() {
        let input = "=IF(5>3, 10, 20)".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let cell_values = HashMap::new();
        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Number(n) = result {
            assert_eq!(n, 10.0);
        } else {
            panic!("Expected number 10");
        }
    }

    #[test]
    fn test_nested_if() {
        let input = "=IF(FALSE, 1, IF(TRUE, 2, 3))".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let cell_values = HashMap::new();
        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Number(n) = result {
            assert_eq!(n, 2.0);
        } else {
            panic!("Expected number 2");
        }
    }

    #[test]
    fn test_and_function() {
        let input = "=AND(TRUE, TRUE, TRUE)".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let cell_values = HashMap::new();
        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Boolean(b) = result {
            assert!(b);
        } else {
            panic!("Expected boolean true");
        }
    }

    #[test]
    fn test_or_function() {
        let input = "=OR(FALSE, TRUE, FALSE)".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let cell_values = HashMap::new();
        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Boolean(b) = result {
            assert!(b);
        } else {
            panic!("Expected boolean true");
        }
    }

    #[test]
    fn test_not_function() {
        let input = "=NOT(FALSE)".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let cell_values = HashMap::new();
        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Boolean(b) = result {
            assert!(b);
        } else {
            panic!("Expected boolean true");
        }
    }

    #[test]
    fn test_isnumber_function() {
        let input = "=ISNUMBER(42)".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let cell_values = HashMap::new();
        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Boolean(b) = result {
            assert!(b);
        } else {
            panic!("Expected boolean true");
        }
    }

    #[test]
    fn test_istext_function() {
        let input = "=ISTEXT(\"hello\")".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let cell_values = HashMap::new();
        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Boolean(b) = result {
            assert!(b);
        } else {
            panic!("Expected boolean true");
        }
    }

    #[test]
    fn test_countif_function() {
        let input = "=COUNTIF(A1:A5, \">3\")".to_string();
        let mut parser = Parser::new(input);
        let tokens = parser.tokenize().unwrap();
        let mut evaluator = Evaluator::new(tokens);
        let ast = evaluator.parse().unwrap();

        let mut cell_values = HashMap::new();
        cell_values.insert("A1".to_string(), CellValue::Number(1.0));
        cell_values.insert("A2".to_string(), CellValue::Number(4.0));
        cell_values.insert("A3".to_string(), CellValue::Number(3.0));
        cell_values.insert("A4".to_string(), CellValue::Number(5.0));
        cell_values.insert("A5".to_string(), CellValue::Number(2.0));

        let result = evaluator.evaluate(&ast, &cell_values).unwrap();

        if let CellValue::Number(n) = result {
            assert_eq!(n, 2.0); // 4 and 5 are > 3
        } else {
            panic!("Expected number 2");
        }
    }
}
