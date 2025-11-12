# Function Reference Guide

## Mathematical and Statistical Functions

### Basic Math Functions

| Function | Syntax | Description | Example |
|----------|--------|-------------|---------|
| SUM | `SUM(number1, [number2], ...)` | Adds all numbers | `=SUM(A1:A10)` |
| AVERAGE | `AVERAGE(number1, [number2], ...)` | Calculates arithmetic mean | `=AVERAGE(A1:A10)` |
| MIN | `MIN(number1, [number2], ...)` | Returns smallest value | `=MIN(A1:A10)` |
| MAX | `MAX(number1, [number2], ...)` | Returns largest value | `=MAX(A1:A10)` |
| COUNT | `COUNT(value1, [value2], ...)` | Counts numeric values | `=COUNT(A1:A10)` |
| COUNTA | `COUNTA(value1, [value2], ...)` | Counts non-empty values | `=COUNTA(A1:A10)` |
| COUNTBLANK | `COUNTBLANK(range)` | Counts empty cells | `=COUNTBLANK(A1:A10)` |

### Rounding Functions

| Function | Syntax | Description | Example |
|----------|--------|-------------|---------|
| ROUND | `ROUND(number, digits)` | Rounds to specified decimal places | `=ROUND(3.14159, 2)` → 3.14 |
| ROUNDUP | `ROUNDUP(number, digits)` | Rounds up away from zero | `=ROUNDUP(3.14159, 2)` → 3.15 |
| ROUNDDOWN | `ROUNDDOWN(number, digits)` | Rounds down toward zero | `=ROUNDDOWN(3.14159, 2)` → 3.14 |
| CEILING | `CEILING(number, [significance])` | Rounds up to nearest multiple | `=CEILING(4.3, 1)` → 5 |
| FLOOR | `FLOOR(number, [significance])` | Rounds down to nearest multiple | `=FLOOR(4.7, 1)` → 4 |
| TRUNC | `TRUNC(number, [digits])` | Truncates to integer or decimal | `=TRUNC(3.14159, 2)` → 3.14 |

### Statistical Functions

| Function | Syntax | Description | Example |
|----------|--------|-------------|---------|
| MEDIAN | `MEDIAN(number1, [number2], ...)` | Returns middle value | `=MEDIAN(1, 2, 3, 4, 5)` → 3 |
| MODE | `MODE(number1, [number2], ...)` | Returns most frequent value | `=MODE(1, 2, 2, 3)` → 2 |
| STDEV | `STDEV(number1, [number2], ...)` | Sample standard deviation | `=STDEV(A1:A10)` |
| VAR | `VAR(number1, [number2], ...)` | Sample variance | `=VAR(A1:A10)` |
| PERCENTILE | `PERCENTILE(array, k)` | k-th percentile (0 to 1) | `=PERCENTILE(A1:A10, 0.75)` |
| QUARTILE | `QUARTILE(array, quart)` | Quartile value (0 to 4) | `=QUARTILE(A1:A10, 1)` |

### Trigonometric Functions

| Function | Syntax | Description | Example |
|----------|--------|-------------|---------|
| SIN | `SIN(angle)` | Sine (radians) | `=SIN(0)` → 0 |
| COS | `COS(angle)` | Cosine (radians) | `=COS(0)` → 1 |
| TAN | `TAN(angle)` | Tangent (radians) | `=TAN(0)` → 0 |
| ASIN | `ASIN(number)` | Arcsine (-1 to 1) | `=ASIN(0.5)` |
| ACOS | `ACOS(number)` | Arccosine (-1 to 1) | `=ACOS(0.5)` |
| ATAN | `ATAN(number)` | Arctangent | `=ATAN(1)` |
| ATAN2 | `ATAN2(x, y)` | Arctangent of y/x | `=ATAN2(1, 1)` |

### Logarithmic & Exponential Functions

| Function | Syntax | Description | Example |
|----------|--------|-------------|---------|
| LOG | `LOG(number, [base])` | Logarithm (default base 10) | `=LOG(100)` → 2 |
| LOG10 | `LOG10(number)` | Base-10 logarithm | `=LOG10(100)` → 2 |
| LN | `LN(number)` | Natural logarithm | `=LN(2.71828)` → 1 |
| EXP | `EXP(number)` | e raised to power | `=EXP(1)` → 2.71828 |
| POWER | `POWER(base, exponent)` | Number raised to power | `=POWER(2, 3)` → 8 |
| SQRT | `SQRT(number)` | Square root | `=SQRT(16)` → 4 |
| ABS | `ABS(number)` | Absolute value | `=ABS(-5)` → 5 |
| SIGN | `SIGN(number)` | Sign of number | `=SIGN(-5)` → -1 |

### Random Functions

| Function | Syntax | Description | Example |
|----------|--------|-------------|---------|
| RAND | `RAND()` | Random number 0 to 1 | `=RAND()` |
| RANDBETWEEN | `RANDBETWEEN(bottom, top)` | Random integer in range | `=RANDBETWEEN(1, 100)` |

## Function Categories

Functions are organized into the following categories:
- **Math** - Basic arithmetic and mathematical operations
- **Statistical** - Statistical analysis and calculations
- **Text** - String manipulation (coming in Task 3)
- **DateTime** - Date and time operations (coming in Task 4)
- **Lookup** - Data lookup and reference (coming in Task 5)
- **Logical** - Conditional logic (coming in Task 6)
- **Financial** - Financial calculations (coming in Task 7)
- **Database** - Database-style queries (coming in Task 8)

## Error Handling

Functions return appropriate errors:
- `#VALUE!` - Invalid argument type
- `#DIV/0!` - Division by zero
- `#NUM!` - Numeric error (domain violation)
- `#NAME?` - Unknown function name

## Range Support

All aggregate functions support:
- Single values: `=SUM(5, 10, 15)`
- Cell references: `=SUM(A1, B1, C1)`
- Ranges: `=SUM(A1:A10)`
- Mixed: `=SUM(A1:A10, B5, 100)`

## Notes

1. **Angles**: Trigonometric functions use radians, not degrees
2. **Precision**: Floating-point arithmetic may have minor precision differences
3. **Empty Cells**: Treated as 0 for numeric functions, ignored for statistical functions
4. **Text Values**: Ignored by numeric functions, counted by COUNTA
5. **Random Functions**: Generate pseudo-random numbers based on system time

## Implementation Status

✅ **Implemented** (39 functions)
- All basic math functions
- All rounding functions
- All statistical functions
- All trigonometric functions
- All logarithmic/exponential functions
- Random number generation

🔄 **Coming Soon**
- Text functions (Task 3)
- Date/time functions (Task 4)
- Lookup functions (Task 5)
- Logical functions (Task 6)
- Financial functions (Task 7)
- Database functions (Task 8)

---

**Last Updated:** 2025-11-08
**Version:** 1.0
