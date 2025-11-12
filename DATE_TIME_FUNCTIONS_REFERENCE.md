# Date and Time Functions Reference

## Date Creation Functions

### DATE(year, month, day)
Creates a date value from year, month, and day components.

**Parameters:**
- `year`: Year (0-1899 adds 1900, e.g., 24 becomes 2024)
- `month`: Month (1-12)
- `day`: Day of month (1-31)

**Returns:** Excel serial date number

**Example:**
```
=DATE(2024, 6, 15)  → 45457
=DATE(24, 1, 1)     → 45292 (becomes 2024-01-01)
```

### TODAY()
Returns the current date (without time).

**Parameters:** None

**Returns:** Excel serial date for current date

**Example:**
```
=TODAY()  → 45657 (example for current date)
```

### NOW()
Returns the current date and time.

**Parameters:** None

**Returns:** Excel serial datetime (date + time fraction)

**Example:**
```
=NOW()  → 45657.625 (example: current date at 3:00 PM)
```

## Date Extraction Functions

### YEAR(date)
Extracts the year from a date value.

**Parameters:**
- `date`: Excel serial date

**Returns:** Year as a number

**Example:**
```
=YEAR(45457)  → 2024
```

### MONTH(date)
Extracts the month from a date value.

**Parameters:**
- `date`: Excel serial date

**Returns:** Month (1-12)

**Example:**
```
=MONTH(45457)  → 6
```

### DAY(date)
Extracts the day of month from a date value.

**Parameters:**
- `date`: Excel serial date

**Returns:** Day (1-31)

**Example:**
```
=DAY(45457)  → 15
```

### WEEKDAY(date, [return_type])
Returns the day of the week.

**Parameters:**
- `date`: Excel serial date
- `return_type` (optional): Format of return value
  - 1 (default): 1=Sunday, 2=Monday, ..., 7=Saturday
  - 2: 1=Monday, 2=Tuesday, ..., 7=Sunday
  - 3: 0=Monday, 1=Tuesday, ..., 6=Sunday

**Returns:** Day of week number

**Example:**
```
=WEEKDAY(45292)      → 2 (Monday in type 1)
=WEEKDAY(45292, 2)   → 1 (Monday in type 2)
=WEEKDAY(45292, 3)   → 0 (Monday in type 3)
```

## Time Functions

### TIME(hour, minute, second)
Creates a time value.

**Parameters:**
- `hour`: Hour (0-23)
- `minute`: Minute (0-59)
- `second`: Second (0-59)

**Returns:** Fractional day value (0.0 to 0.999...)

**Example:**
```
=TIME(12, 30, 0)  → 0.520833 (12:30 PM)
=TIME(0, 0, 0)    → 0.0 (midnight)
=TIME(23, 59, 59) → 0.999988 (11:59:59 PM)
```

### HOUR(time)
Extracts the hour from a datetime value.

**Parameters:**
- `time`: Excel serial datetime

**Returns:** Hour (0-23)

**Example:**
```
=HOUR(0.520833)  → 12
=HOUR(NOW())     → Current hour
```

### MINUTE(time)
Extracts the minute from a datetime value.

**Parameters:**
- `time`: Excel serial datetime

**Returns:** Minute (0-59)

**Example:**
```
=MINUTE(0.520833)  → 30
```

### SECOND(time)
Extracts the second from a datetime value.

**Parameters:**
- `time`: Excel serial datetime

**Returns:** Second (0-59)

**Example:**
```
=SECOND(0.520833)  → 0
```

## Date Arithmetic Functions

### DAYS(end_date, start_date)
Returns the number of days between two dates.

**Parameters:**
- `end_date`: Excel serial date
- `start_date`: Excel serial date

**Returns:** Number of days (can be negative)

**Example:**
```
=DAYS(45322, 45292)  → 30
=DAYS(45292, 45322)  → -30
```

### DATEDIF(start_date, end_date, unit)
Returns the difference between dates in specified units.

**Parameters:**
- `start_date`: Excel serial date
- `end_date`: Excel serial date
- `unit`: Unit of measurement (string)
  - "D": Days
  - "M": Complete months
  - "Y": Complete years
  - "MD": Days ignoring months and years
  - "YM": Months ignoring years
  - "YD": Days ignoring years

**Returns:** Difference in specified unit

**Example:**
```
=DATEDIF(45292, 45322, "D")   → 30 (days)
=DATEDIF(45292, 45457, "M")   → 5 (months)
=DATEDIF(45292, 45457, "Y")   → 0 (years)
=DATEDIF(45292, 45322, "MD")  → 30 (days, ignoring months)
```

### NETWORKDAYS(start_date, end_date, [holidays])
Returns the number of working days between two dates (excluding weekends and holidays).

**Parameters:**
- `start_date`: Excel serial date
- `end_date`: Excel serial date
- `holidays` (optional): Range or single date of holidays to exclude

**Returns:** Number of working days

**Example:**
```
=NETWORKDAYS(45292, 45296)           → 5 (Mon-Fri)
=NETWORKDAYS(45292, 45296, 45294)    → 4 (excluding one holiday)
=NETWORKDAYS(45292, 45296, A1:A5)    → Working days minus holidays in range
```

## Excel Date Serial Format

Excel stores dates as serial numbers:
- **Serial 1** = January 1, 1900
- **Serial 45292** = January 1, 2024
- **Time** is stored as fractional part:
  - 0.0 = midnight (00:00:00)
  - 0.5 = noon (12:00:00)
  - 0.999988 = 11:59:59 PM

### Examples:
- `45292.0` = January 1, 2024 at midnight
- `45292.5` = January 1, 2024 at noon
- `45292.75` = January 1, 2024 at 6:00 PM

## Notes

1. **Excel 1900 Leap Year Bug**: Excel incorrectly treats 1900 as a leap year. This implementation maintains compatibility with Excel by replicating this behavior.

2. **Date Ranges**: All functions validate date inputs and return errors for invalid dates.

3. **Weekends**: NETWORKDAYS considers Saturday and Sunday as weekends (non-working days).

4. **Negative Dates**: Functions return errors for negative serial dates.

5. **Time Precision**: Time values are stored with second precision. Fractional seconds are rounded.

## Error Handling

Functions return appropriate errors:
- `#NUM!` - Invalid date/time values
- `#VALUE!` - Wrong argument types
- `#DIV/0!` - Division by zero (not applicable to date functions)

## Compatibility

All functions are designed to be Excel-compatible:
- Same serial date format
- Same function signatures
- Same behavior for edge cases
- Same error handling
