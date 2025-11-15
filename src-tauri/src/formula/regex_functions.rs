use regex::Regex;
use crate::formula::FormulaValue;

/// REGEX.MATCH - Check if text matches a regex pattern
pub fn regex_match(text: &str, pattern: &str) -> Result<FormulaValue, String> {
    let re = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    Ok(FormulaValue::Boolean(re.is_match(text)))
}

/// REGEX.EXTRACT - Extract first match from text
pub fn regex_extract(text: &str, pattern: &str) -> Result<FormulaValue, String> {
    let re = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    if let Some(captures) = re.captures(text) {
        if let Some(matched) = captures.get(0) {
            return Ok(FormulaValue::String(matched.as_str().to_string()));
        }
    }
    
    Ok(FormulaValue::String(String::new()))
}

/// REGEX.REPLACE - Replace matches with replacement text
pub fn regex_replace(text: &str, pattern: &str, replacement: &str) -> Result<FormulaValue, String> {
    let re = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    let result = re.replace_all(text, replacement).to_string();
    Ok(FormulaValue::String(result))
}

/// REGEX.EXTRACTALL - Extract all matches as array
pub fn regex_extract_all(text: &str, pattern: &str) -> Result<FormulaValue, String> {
    let re = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    let matches: Vec<String> = re.find_iter(text)
        .map(|m| m.as_str().to_string())
        .collect();
    
    // Return as comma-separated string (formula engine doesn't support arrays yet)
    Ok(FormulaValue::String(matches.join(", ")))
}

/// REGEX.SPLIT - Split text by regex pattern
pub fn regex_split(text: &str, pattern: &str) -> Result<FormulaValue, String> {
    let re = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    let parts: Vec<String> = re.split(text)
        .map(|s| s.to_string())
        .collect();
    
    // Return as comma-separated string
    Ok(FormulaValue::String(parts.join(", ")))
}

/// REGEX.COUNT - Count number of matches
pub fn regex_count(text: &str, pattern: &str) -> Result<FormulaValue, String> {
    let re = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    let count = re.find_iter(text).count();
    Ok(FormulaValue::Number(count as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regex_match() {
        let result = regex_match("hello@example.com", r"^\w+@\w+\.\w+$").unwrap();
        assert_eq!(result, FormulaValue::Boolean(true));
        
        let result = regex_match("invalid-email", r"^\w+@\w+\.\w+$").unwrap();
        assert_eq!(result, FormulaValue::Boolean(false));
    }

    #[test]
    fn test_regex_extract() {
        let result = regex_extract("Price: $123.45", r"\$\d+\.\d+").unwrap();
        assert_eq!(result, FormulaValue::String("$123.45".to_string()));
    }

    #[test]
    fn test_regex_replace() {
        let result = regex_replace("Hello World", r"\s+", "-").unwrap();
        assert_eq!(result, FormulaValue::String("Hello-World".to_string()));
    }

    #[test]
    fn test_regex_count() {
        let result = regex_count("apple, banana, apple, cherry", r"apple").unwrap();
        assert_eq!(result, FormulaValue::Number(2.0));
    }
}
