# Formula Engine Core Infrastructure

This module implements the core formula engine infrastructure for the spreadsheet application.

## Components

### 1. Parser (`parser.rs`)
Enhanced to support:
- **All operators**:
  - Arithmetic: `+`, `-`, `*`, `/`, `^`, `%`
  - Comparison: `=`, `<>`, `<`, `<=`, `>`, `>=`
  - String concatenation: `&`
- **Reference types**:
  - Relative: `A1`, `B2`
  - Absolute: `$A$1`
  - Mixed: `$A1`, `A$1`
- **Range references**: `A1:B10`

### 2. Evaluator (`evaluator.rs`)
Enhanced to support:
- **Operator precedence**:
  1. Parentheses
  2. Unary operators (`-`, `+`)
  3. Percent (`%`)
  4. Power (`^`)
  5. Multiplication/Division (`*`, `/`)
  6. Addition/Subtraction (`+`, `-`)
  7. Concatenation (`&`)
  8. Comparison (`=`, `<>`, `<`, `<=`, `>`, `>=`)
- **Value types**:
  - Numbers
  - Strings
  - Booleans
  - Empty cells
  - Errors
- **Operations**:
  - Arithmetic operations on numbers
  - Comparison operations on numbers and strings
  - String concatenation
  - Boolean literals (TRUE, FALSE)

### 3. Dependency Graph (`dependency.rs`)
Implements:
- **Cell tracking**: Maintains relationships between cells
- **Cycle detection**: Detects circular references using DFS
- **Topological sorting**: Uses Kahn's algorithm for calculation order
- **Affected cells**: Identifies all cells impacted by a change
- **Reference parsing**: Converts A1 notation to row/column indices

Key features:
- `add_dependency(cell, dependency)`: Adds a dependency relationship
- `remove_cell(cell)`: Removes all dependencies for a cell
- `would_create_cycle(from, to)`: Checks if adding a dependency would create a cycle
- `topological_sort()`: Returns cells in calculation order
- `get_affected_cells(cell)`: Returns all cells affected by a change

### 4. Functions (`functions.rs`)
Basic function registry with:
- `SUM` function with range support
- Extensible architecture for adding more functions (Task 2)

### 5. Error Handling (`error.rs`)
Comprehensive error types:
- `#DIV/0!`: Division by zero
- `#REF!`: Invalid cell reference
- `#VALUE!`: Type mismatch
- `#CIRC!`: Circular reference
- `#SPILL!`: Array spill error
- `#NAME?`: Unknown function/name
- `#NUM!`: Invalid numeric value
- `#N/A`: Value not available

## Usage Examples

### Basic Arithmetic
```rust
let input = "=2+3*4".to_string();
let mut parser = Parser::new(input);
let tokens = parser.tokenize()?;
let mut evaluator = Evaluator::new(tokens);
let ast = evaluator.parse()?;
let result = evaluator.evaluate(&ast, &cell_values)?;
// Result: 14.0
```

### Comparison
```rust
let input = "=A1>10".to_string();
// Returns: CellValue::Boolean(true/false)
```

### Absolute References
```rust
let input = "=$A$1+B2".to_string();
// $A$1 is absolute, B2 is relative
```

### Range References
```rust
let input = "=SUM(A1:A10)".to_string();
// Sums all cells from A1 to A10
```

### Dependency Tracking
```rust
let mut graph = DependencyGraph::new();
let a1 = CellId::from_a1("Sheet1".to_string(), "A1")?;
let b1 = CellId::from_a1("Sheet1".to_string(), "B1")?;

// B1 depends on A1
graph.add_dependency(b1.clone(), a1.clone());

// Check for cycles
if graph.would_create_cycle(&a1, &b1) {
    // Would create a cycle!
}

// Get calculation order
let order = graph.topological_sort()?;
```

## Testing

Run tests with:
```bash
cargo test --package spreadsheet-app
```

Tests cover:
- Basic arithmetic operations
- Comparison operators
- Cell references (relative, absolute, mixed)
- Range references
- Dependency graph operations
- Cycle detection
- Topological sorting

## Requirements Satisfied

This implementation satisfies the following requirements from the design document:

- **1.1**: Formula parsing with lexer and parser
- **1.2**: Dependency graph for cell relationships
- **1.5**: Arithmetic operators
- **1.6**: Comparison operators
- **1.7**: Logical operators (prepared for AND, OR, NOT functions)
- **1.9**: Circular reference detection
- **1.10**: Cell references
- **1.11**: Absolute, mixed, and relative references
- **1.12**: Topological sorting for calculation order
- **1.13**: Incremental recalculation (dirty flag support)

## Next Steps

Task 2 will expand the function library with:
- Mathematical functions (AVERAGE, MIN, MAX, ROUND, etc.)
- Statistical functions (MEDIAN, MODE, STDEV, etc.)
- Trigonometric functions (SIN, COS, TAN, etc.)
- And more...
