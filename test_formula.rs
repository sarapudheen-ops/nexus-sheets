// Standalone test file to verify formula module compiles
// Run with: rustc --edition 2021 test_formula.rs

use std::collections::HashMap;

// Include the formula module files inline for testing
include!("src-tauri/src/formula/error.rs");
include!("src-tauri/src/formula/parser.rs");
include!("src-tauri/src/formula/dependency.rs");
include!("src-tauri/src/formula/evaluator.rs");
include!("src-tauri/src/formula/functions.rs");

fn main() {
    println!("Testing formula engine compilation...");
    
    // Test 1: Basic arithmetic
    let input = "2+3".to_string();
    let mut parser = Parser::new(input);
    match parser.tokenize() {
        Ok(tokens) => {
            let mut evaluator = Evaluator::new(tokens);
            match evaluator.parse() {
                Ok(ast) => {
                    let cell_values = HashMap::new();
                    match evaluator.evaluate(&ast, &cell_values) {
                        Ok(CellValue::Number(n)) => println!("✓ Basic arithmetic: 2+3 = {}", n),
                        Ok(_) => println!("✗ Expected number result"),
                        Err(e) => println!("✗ Evaluation error: {}", e),
                    }
                }
                Err(e) => println!("✗ Parse error: {}", e),
            }
        }
        Err(e) => println!("✗ Tokenize error: {}", e),
    }
    
    // Test 2: Comparison
    let input = "5>3".to_string();
    let mut parser = Parser::new(input);
    match parser.tokenize() {
        Ok(tokens) => {
            let mut evaluator = Evaluator::new(tokens);
            match evaluator.parse() {
                Ok(ast) => {
                    let cell_values = HashMap::new();
                    match evaluator.evaluate(&ast, &cell_values) {
                        Ok(CellValue::Boolean(b)) => println!("✓ Comparison: 5>3 = {}", b),
                        Ok(_) => println!("✗ Expected boolean result"),
                        Err(e) => println!("✗ Evaluation error: {}", e),
                    }
                }
                Err(e) => println!("✗ Parse error: {}", e),
            }
        }
        Err(e) => println!("✗ Tokenize error: {}", e),
    }
    
    // Test 3: Absolute reference parsing
    let input = "$A$1".to_string();
    let mut parser = Parser::new(input);
    match parser.tokenize() {
        Ok(tokens) => {
            if let Some(token) = tokens.first() {
                if let TokenType::CellRef(cell_ref) = &token.token_type {
                    println!("✓ Absolute reference: col_abs={}, row_abs={}", 
                             cell_ref.col_absolute, cell_ref.row_absolute);
                } else {
                    println!("✗ Expected cell reference token");
                }
            }
        }
        Err(e) => println!("✗ Tokenize error: {}", e),
    }
    
    println!("\nFormula engine compilation test complete!");
}
