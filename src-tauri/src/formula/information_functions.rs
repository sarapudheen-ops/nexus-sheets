use crate::formula::FormulaValue;

/// ISBLANK - Check if value is blank/empty
pub fn isblank(value: &FormulaValue) -> FormulaValue {
    FormulaValue::Boolean(matches!(value, FormulaValue::Empty))
}

/// ISERROR - Check if value is an error
pub fn iserror(value: &FormulaValue) -> FormulaValue {
    FormulaValue::Boolean(matches!(value, FormulaValue::Error(_)))
}

/// ISERR - Check if value is any error except #N/A
pub fn iserr(value: &FormulaValue) -> FormulaValue {
    match value {
        FormulaValue::Error(msg) if msg != "#N/A" => FormulaValue::Boolean(true),
        _ => FormulaValue::Boolean(false),
    }
}

/// ISLOGICAL - Check if value is boolean
pub fn islogical(value: &FormulaValue) -> FormulaValue {
    FormulaValue::Boolean(matches!(value, FormulaValue::Boolean(_)))
}

/// ISNA - Check if value is #N/A error
pub fn isna(value: &FormulaValue) -> FormulaValue {
    match value {
        FormulaValue::Error(msg) if msg == "#N/A" => FormulaValue::Boolean(true),
        _ => FormulaValue::Boolean(false),
    }
}

/// ISNONTEXT - Check if value is not text
pub fn isnontext(value: &FormulaValue) -> FormulaValue {
    FormulaValue::Boolean(!matches!(value, FormulaValue::String(_)))
}

/// ISNUMBER - Check if value is a number
pub fn isnumber(value: &FormulaValue) -> FormulaValue {
    FormulaValue::Boolean(matches!(value, FormulaValue::Number(_)))
}

/// ISTEXT - Check if value is text
pub fn istext(value: &FormulaValue) -> FormulaValue {
    FormulaValue::Boolean(matches!(value, FormulaValue::String(_)))
}

/// ISEVEN - Check if number is even
pub fn iseven(value: &FormulaValue) -> Result<FormulaValue, String> {
    match value {
        FormulaValue::Number(n) => {
            let rounded = n.round();
            Ok(FormulaValue::Boolean((rounded as i64) % 2 == 0))
        }
        _ => Err("ISEVEN requires a number".to_string()),
    }
}

/// ISODD - Check if number is odd
pub fn isodd(value: &FormulaValue) -> Result<FormulaValue, String> {
    match value {
        FormulaValue::Number(n) => {
            let rounded = n.round();
            Ok(FormulaValue::Boolean((rounded as i64) % 2 != 0))
        }
        _ => Err("ISODD requires a number".to_string()),
    }
}

/// TYPE - Return type of value
pub fn type_of(value: &FormulaValue) -> FormulaValue {
    let type_code = match value {
        FormulaValue::Number(_) => 1,
        FormulaValue::String(_) => 2,
        FormulaValue::Boolean(_) => 4,
        FormulaValue::Error(_) => 16,
        FormulaValue::Empty => 1, // Treat empty as 0 (number)
        _ => 1,
    };
    FormulaValue::Number(type_code as f64)
}

/// N - Convert value to number
pub fn n(value: &FormulaValue) -> FormulaValue {
    match value {
        FormulaValue::Number(n) => FormulaValue::Number(*n),
        FormulaValue::Boolean(true) => FormulaValue::Number(1.0),
        FormulaValue::Boolean(false) => FormulaValue::Number(0.0),
        FormulaValue::String(s) => {
            if let Ok(num) = s.parse::<f64>() {
                FormulaValue::Number(num)
            } else {
                FormulaValue::Number(0.0)
            }
        }
        _ => FormulaValue::Number(0.0),
    }
}

/// NA - Return #N/A error
pub fn na() -> FormulaValue {
    FormulaValue::Error("#N/A".to_string())
}

/// ERROR.TYPE - Return error type code
pub fn error_type(value: &FormulaValue) -> Result<FormulaValue, String> {
    match value {
        FormulaValue::Error(msg) => {
            let code = match msg.as_str() {
                "#NULL!" => 1,
                "#DIV/0!" => 2,
                "#VALUE!" => 3,
                "#REF!" => 4,
                "#NAME?" => 5,
                "#NUM!" => 6,
                "#N/A" => 7,
                "#GETTING_DATA" => 8,
                _ => 7, // Default to #N/A
            };
            Ok(FormulaValue::Number(code as f64))
        }
        _ => Err("ERROR.TYPE requires an error value".to_string()),
    }
}

/// ISFORMULA - Check if cell contains a formula
/// Note: This would require access to cell metadata
pub fn isformula(is_formula: bool) -> FormulaValue {
    FormulaValue::Boolean(is_formula)
}

/// ISREF - Check if value is a reference
/// Note: This is conceptual as our formula engine doesn't distinguish references
pub fn isref() -> FormulaValue {
    FormulaValue::Boolean(true) // Simplified implementation
}

/// CELL - Get information about a cell
/// Returns simplified information
pub fn cell(info_type: &str, reference: &str) -> Result<FormulaValue, String> {
    match info_type {
        "address" => Ok(FormulaValue::String(reference.to_string())),
        "col" => {
            // Extract column from reference (simplified)
            let col_letter: String = reference.chars().take_while(|c| c.is_alphabetic()).collect();
            Ok(FormulaValue::String(col_letter))
        }
        "row" => {
            // Extract row from reference (simplified)
            let row_num: String = reference.chars().skip_while(|c| c.is_alphabetic()).collect();
            if let Ok(num) = row_num.parse::<f64>() {
                Ok(FormulaValue::Number(num))
            } else {
                Err("Invalid row number".to_string())
            }
        }
        "type" => Ok(FormulaValue::String("v".to_string())), // v = value
        "width" => Ok(FormulaValue::Number(10.0)), // Default width
        _ => Err(format!("Unknown info type: {}", info_type)),
    }
}

/// INFO - Get system information
pub fn info(type_text: &str) -> Result<FormulaValue, String> {
    match type_text {
        "directory" => Ok(FormulaValue::String(".".to_string())),
        "numfile" => Ok(FormulaValue::Number(1.0)),
        "origin" => Ok(FormulaValue::String("$A$1".to_string())),
        "osversion" => Ok(FormulaValue::String("Nexus Sheets 1.0".to_string())),
        "recalc" => Ok(FormulaValue::String("Automatic".to_string())),
        "release" => Ok(FormulaValue::String("1.0".to_string())),
        "system" => {
            if cfg!(target_os = "windows") {
                Ok(FormulaValue::String("Windows".to_string()))
            } else if cfg!(target_os = "macos") {
                Ok(FormulaValue::String("macOS".to_string()))
            } else {
                Ok(FormulaValue::String("Linux".to_string()))
            }
        }
        _ => Err(format!("Unknown info type: {}", type_text)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_isnumber() {
        assert_eq!(isnumber(&FormulaValue::Number(42.0)), FormulaValue::Boolean(true));
        assert_eq!(isnumber(&FormulaValue::String("text".to_string())), FormulaValue::Boolean(false));
    }

    #[test]
    fn test_istext() {
        assert_eq!(istext(&FormulaValue::String("hello".to_string())), FormulaValue::Boolean(true));
        assert_eq!(istext(&FormulaValue::Number(42.0)), FormulaValue::Boolean(false));
    }

    #[test]
    fn test_isblank() {
        assert_eq!(isblank(&FormulaValue::Empty), FormulaValue::Boolean(true));
        assert_eq!(isblank(&FormulaValue::Number(0.0)), FormulaValue::Boolean(false));
    }

    #[test]
    fn test_iserror() {
        assert_eq!(iserror(&FormulaValue::Error("#DIV/0!".to_string())), FormulaValue::Boolean(true));
        assert_eq!(iserror(&FormulaValue::Number(42.0)), FormulaValue::Boolean(false));
    }

    #[test]
    fn test_iseven() {
        assert_eq!(iseven(&FormulaValue::Number(4.0)).unwrap(), FormulaValue::Boolean(true));
        assert_eq!(iseven(&FormulaValue::Number(5.0)).unwrap(), FormulaValue::Boolean(false));
    }

    #[test]
    fn test_type_of() {
        assert_eq!(type_of(&FormulaValue::Number(42.0)), FormulaValue::Number(1.0));
        assert_eq!(type_of(&FormulaValue::String("text".to_string())), FormulaValue::Number(2.0));
        assert_eq!(type_of(&FormulaValue::Boolean(true)), FormulaValue::Number(4.0));
    }

    #[test]
    fn test_n() {
        assert_eq!(n(&FormulaValue::Number(42.0)), FormulaValue::Number(42.0));
        assert_eq!(n(&FormulaValue::Boolean(true)), FormulaValue::Number(1.0));
        assert_eq!(n(&FormulaValue::String("123".to_string())), FormulaValue::Number(123.0));
    }
}
