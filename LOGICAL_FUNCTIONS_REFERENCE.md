# Logical and Conditional Functions Reference

## IF Function
**Syntax:** `IF(logical_test, value_if_true, [value_if_false])`

Returns one value if a condition is true and another if it's false.

**Examples:**
```
=IF(A1>10, "High", "Low")
=IF(B2=0, "Zero", B2)
=IF(C1>100, "A", IF(C1>50, "B", "C"))  // Nested IF
```

## Conditional Aggregation Functions

### SUMIF
**Syntax:** `SUMIF(range, criteria, [sum_range])`

Sums cells that meet a criteria.

**Examples:**
```
=SUMIF(A1:A10, ">5")
=SUMIF(A1:A10, "=Apple")
=SUMIF(A1:A10, ">5", B1:B10)
```

### SUMIFS
**Syntax:** `SUMIFS(sum_range, criteria_range1, criteria1, [criteria_range2, criteria2], ...)`

Sums cells that meet multiple criteria.

**Examples:**
```
=SUMIFS(C1:C10, A1:A10, ">5", B1:B10, "<100")
```

### COUNTIF
**Syntax:** `COUNTIF(range, criteria)`

Counts cells that meet a criteria.

**Examples:**
```
=COUNTIF(A1:A10, ">5")
=COUNTIF(A1:A10, "Apple")
```

### COUNTIFS
**Syntax:** `COUNTIFS(criteria_range1, criteria1, [criteria_range2, criteria2], ...)`

Counts cells that meet multiple criteria.

**Examples:**
```
=COUNTIFS(A1:A10, ">5", B1:B10, "<100")
```

### AVERAGEIF
**Syntax:** `AVERAGEIF(range, criteria, [average_range])`

Averages cells that meet a criteria.

**Examples:**
```
=AVERAGEIF(A1:A10, ">5")
=AVERAGEIF(A1:A10, ">5", B1:B10)
```

### AVERAGEIFS
**Syntax:** `AVERAGEIFS(average_range, criteria_range1, criteria1, [criteria_range2, criteria2], ...)`

Averages cells that meet multiple criteria.

**Examples:**
```
=AVERAGEIFS(C1:C10, A1:A10, ">5", B1:B10, "<100")
```

## Logical Test Functions

### AND
**Syntax:** `AND(logical1, [logical2], ...)`

Returns TRUE if all arguments are TRUE.

**Examples:**
```
=AND(A1>5, B1<10)
=AND(TRUE, TRUE, TRUE)
```

### OR
**Syntax:** `OR(logical1, [logical2], ...)`

Returns TRUE if any argument is TRUE.

**Examples:**
```
=OR(A1>5, B1<10)
=OR(FALSE, TRUE, FALSE)
```

### NOT
**Syntax:** `NOT(logical)`

Reverses the logic of its argument.

**Examples:**
```
=NOT(A1>5)
=NOT(FALSE)
```

### XOR
**Syntax:** `XOR(logical1, [logical2], ...)`

Returns TRUE if an odd number of arguments are TRUE.

**Examples:**
```
=XOR(TRUE, FALSE)  // TRUE
=XOR(TRUE, TRUE)   // FALSE
```

## Error Handling Functions

### IFERROR
**Syntax:** `IFERROR(value, value_if_error)`

Returns value_if_error if value is an error, otherwise returns value.

**Examples:**
```
=IFERROR(A1/B1, "Division Error")
=IFERROR(VLOOKUP(A1, B:C, 2, FALSE), "Not Found")
```

### IFNA
**Syntax:** `IFNA(value, value_if_na)`

Returns value_if_na if value is #N/A, otherwise returns value.

**Examples:**
```
=IFNA(VLOOKUP(A1, B:C, 2, FALSE), "Not Found")
```

### ISERROR
**Syntax:** `ISERROR(value)`

Returns TRUE if value is any error.

**Examples:**
```
=ISERROR(A1/B1)
=IF(ISERROR(A1), "Error", A1)
```

### ISNA
**Syntax:** `ISNA(value)`

Returns TRUE if value is #N/A error.

**Examples:**
```
=ISNA(VLOOKUP(A1, B:C, 2, FALSE))
```

## Type Checking Functions

### ISNUMBER
**Syntax:** `ISNUMBER(value)`

Returns TRUE if value is a number.

**Examples:**
```
=ISNUMBER(A1)
=IF(ISNUMBER(A1), A1*2, "Not a number")
```

### ISTEXT
**Syntax:** `ISTEXT(value)`

Returns TRUE if value is text.

**Examples:**
```
=ISTEXT(A1)
=IF(ISTEXT(A1), UPPER(A1), A1)
```

### ISBLANK
**Syntax:** `ISBLANK(value)`

Returns TRUE if value is empty.

**Examples:**
```
=ISBLANK(A1)
=IF(ISBLANK(A1), "Empty", A1)
```

### ISLOGICAL
**Syntax:** `ISLOGICAL(value)`

Returns TRUE if value is a logical value (TRUE or FALSE).

**Examples:**
```
=ISLOGICAL(A1)
=IF(ISLOGICAL(A1), "Boolean", "Not Boolean")
```

## Criteria Syntax

For conditional functions (SUMIF, COUNTIF, AVERAGEIF, etc.), criteria can be:

- **Comparison operators:** `">5"`, `"<10"`, `">=100"`, `"<=50"`, `"<>0"`, `"=Apple"`
- **Direct values:** `5`, `"Apple"` (equivalent to `"=5"`, `"=Apple"`)
- **Empty string:** `""` (matches empty cells)

**Examples:**
```
=SUMIF(A:A, ">100")        // Sum values greater than 100
=COUNTIF(B:B, "Apple")     // Count cells containing "Apple"
=AVERAGEIF(C:C, "<>0")     // Average non-zero values
=SUMIF(D:D, ">=50")        // Sum values >= 50
```
