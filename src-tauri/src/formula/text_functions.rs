use crate::formula::FormulaValue;

/// TEXTJOIN - Join text values with delimiter
pub fn textjoin(delimiter: &str, ignore_empty: bool, values: &[FormulaValue]) -> FormulaValue {
    let strings: Vec<String> = values.iter()
        .filter_map(|v| match v {
            FormulaValue::String(s) => {
                if ignore_empty && s.is_empty() {
                    None
                } else {
                    Some(s.clone())
                }
            }
            FormulaValue::Number(n) => Some(n.to_string()),
            FormulaValue::Boolean(b) => Some(b.to_string()),
            FormulaValue::Empty if !ignore_empty => Some(String::new()),
            _ => None,
        })
        .collect();
    
    FormulaValue::String(strings.join(delimiter))
}

/// TEXTSPLIT - Split text by delimiter
pub fn textsplit(text: &str, col_delimiter: &str, row_delimiter: Option<&str>) -> Vec<Vec<String>> {
    if let Some(row_delim) = row_delimiter {
        // Split into rows first, then columns
        text.split(row_delim)
            .map(|row| row.split(col_delimiter).map(|s| s.to_string()).collect())
            .collect()
    } else {
        // Single row split
        vec![text.split(col_delimiter).map(|s| s.to_string()).collect()]
    }
}

/// CONCAT - Concatenate values (Excel 2019+)
pub fn concat(values: &[FormulaValue]) -> FormulaValue {
    let result: String = values.iter()
        .map(|v| match v {
            FormulaValue::String(s) => s.clone(),
            FormulaValue::Number(n) => n.to_string(),
            FormulaValue::Boolean(b) => b.to_string(),
            _ => String::new(),
        })
        .collect();
    
    FormulaValue::String(result)
}

/// CONCATENATE - Concatenate values (legacy)
pub fn concatenate(values: &[FormulaValue]) -> FormulaValue {
    concat(values)
}

/// TEXTBEFORE - Extract text before delimiter
pub fn textbefore(text: &str, delimiter: &str, instance: Option<i32>) -> Result<FormulaValue, String> {
    let instance = instance.unwrap_or(1);
    
    if instance < 1 {
        return Err("Instance must be positive".to_string());
    }
    
    let parts: Vec<&str> = text.split(delimiter).collect();
    
    if instance as usize > parts.len() - 1 {
        return Ok(FormulaValue::Error("#N/A".to_string()));
    }
    
    let result = parts[..instance as usize].join(delimiter);
    Ok(FormulaValue::String(result))
}

/// TEXTAFTER - Extract text after delimiter
pub fn textafter(text: &str, delimiter: &str, instance: Option<i32>) -> Result<FormulaValue, String> {
    let instance = instance.unwrap_or(1);
    
    if instance < 1 {
        return Err("Instance must be positive".to_string());
    }
    
    let parts: Vec<&str> = text.split(delimiter).collect();
    
    if instance as usize >= parts.len() {
        return Ok(FormulaValue::Error("#N/A".to_string()));
    }
    
    let result = parts[instance as usize..].join(delimiter);
    Ok(FormulaValue::String(result))
}

/// VALUETOTEXT - Convert value to text
pub fn valuetotext(value: &FormulaValue) -> FormulaValue {
    let text = match value {
        FormulaValue::String(s) => s.clone(),
        FormulaValue::Number(n) => n.to_string(),
        FormulaValue::Boolean(b) => b.to_string().to_uppercase(),
        FormulaValue::Error(e) => e.clone(),
        FormulaValue::Empty => String::new(),
        _ => String::new(),
    };
    
    FormulaValue::String(text)
}

/// ARRAYTOTEXT - Convert array to text representation
pub fn arraytotext(values: &[Vec<FormulaValue>]) -> FormulaValue {
    let rows: Vec<String> = values.iter()
        .map(|row| {
            let cells: Vec<String> = row.iter()
                .map(|v| match v {
                    FormulaValue::String(s) => format!("\"{}\"", s),
                    FormulaValue::Number(n) => n.to_string(),
                    FormulaValue::Boolean(b) => b.to_string().to_uppercase(),
                    _ => String::new(),
                })
                .collect();
            cells.join(", ")
        })
        .collect();
    
    FormulaValue::String(format!("{{{}}}", rows.join("; ")))
}

/// PROPER - Capitalize first letter of each word
pub fn proper(text: &str) -> FormulaValue {
    let result: String = text.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    
    FormulaValue::String(result)
}

/// UPPER - Convert to uppercase
pub fn upper(text: &str) -> FormulaValue {
    FormulaValue::String(text.to_uppercase())
}

/// LOWER - Convert to lowercase
pub fn lower(text: &str) -> FormulaValue {
    FormulaValue::String(text.to_lowercase())
}

/// TRIM - Remove extra spaces
pub fn trim(text: &str) -> FormulaValue {
    let trimmed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    FormulaValue::String(trimmed)
}

/// LEFT - Extract leftmost characters
pub fn left(text: &str, num_chars: Option<usize>) -> FormulaValue {
    let count = num_chars.unwrap_or(1);
    FormulaValue::String(text.chars().take(count).collect())
}

/// RIGHT - Extract rightmost characters
pub fn right(text: &str, num_chars: Option<usize>) -> FormulaValue {
    let count = num_chars.unwrap_or(1);
    let chars: Vec<char> = text.chars().collect();
    let start = chars.len().saturating_sub(count);
    FormulaValue::String(chars[start..].iter().collect())
}

/// MID - Extract substring
pub fn mid(text: &str, start: usize, num_chars: usize) -> Result<FormulaValue, String> {
    if start < 1 {
        return Err("Start position must be at least 1".to_string());
    }
    
    let chars: Vec<char> = text.chars().collect();
    let start_idx = (start - 1).min(chars.len());
    let end_idx = (start_idx + num_chars).min(chars.len());
    
    Ok(FormulaValue::String(chars[start_idx..end_idx].iter().collect()))
}

/// LEN - Get text length
pub fn len(text: &str) -> FormulaValue {
    FormulaValue::Number(text.chars().count() as f64)
}

/// FIND - Find substring position (case-sensitive)
pub fn find(find_text: &str, within_text: &str, start: Option<usize>) -> Result<FormulaValue, String> {
    let start_pos = start.unwrap_or(1);
    
    if start_pos < 1 {
        return Err("Start position must be at least 1".to_string());
    }
    
    let chars: Vec<char> = within_text.chars().collect();
    let search_start = (start_pos - 1).min(chars.len());
    let search_text: String = chars[search_start..].iter().collect();
    
    if let Some(pos) = search_text.find(find_text) {
        let char_pos = search_text[..pos].chars().count();
        Ok(FormulaValue::Number((search_start + char_pos + 1) as f64))
    } else {
        Ok(FormulaValue::Error("#VALUE!".to_string()))
    }
}

/// SEARCH - Find substring position (case-insensitive)
pub fn search(find_text: &str, within_text: &str, start: Option<usize>) -> Result<FormulaValue, String> {
    let start_pos = start.unwrap_or(1);
    
    if start_pos < 1 {
        return Err("Start position must be at least 1".to_string());
    }
    
    let chars: Vec<char> = within_text.chars().collect();
    let search_start = (start_pos - 1).min(chars.len());
    let search_text: String = chars[search_start..].iter().collect();
    let search_lower = search_text.to_lowercase();
    let find_lower = find_text.to_lowercase();
    
    if let Some(pos) = search_lower.find(&find_lower) {
        let char_pos = search_lower[..pos].chars().count();
        Ok(FormulaValue::Number((search_start + char_pos + 1) as f64))
    } else {
        Ok(FormulaValue::Error("#VALUE!".to_string()))
    }
}

/// SUBSTITUTE - Replace text occurrences
pub fn substitute(text: &str, old_text: &str, new_text: &str, instance: Option<usize>) -> FormulaValue {
    if let Some(inst) = instance {
        // Replace specific instance
        let mut result = text.to_string();
        let mut count = 0;
        
        while let Some(pos) = result.find(old_text) {
            count += 1;
            if count == inst {
                result.replace_range(pos..pos + old_text.len(), new_text);
                break;
            }
            result = result[..pos].to_string() + "�" + &result[pos + old_text.len()..];
        }
        
        FormulaValue::String(result.replace('�', old_text))
    } else {
        // Replace all instances
        FormulaValue::String(text.replace(old_text, new_text))
    }
}

/// REPLACE - Replace characters by position
pub fn replace(old_text: &str, start: usize, num_chars: usize, new_text: &str) -> Result<FormulaValue, String> {
    if start < 1 {
        return Err("Start position must be at least 1".to_string());
    }
    
    let chars: Vec<char> = old_text.chars().collect();
    let start_idx = (start - 1).min(chars.len());
    let end_idx = (start_idx + num_chars).min(chars.len());
    
    let mut result: String = chars[..start_idx].iter().collect();
    result.push_str(new_text);
    result.extend(chars[end_idx..].iter());
    
    Ok(FormulaValue::String(result))
}

/// REPT - Repeat text
pub fn rept(text: &str, number_times: usize) -> FormulaValue {
    FormulaValue::String(text.repeat(number_times))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_textjoin() {
        let values = vec![
            FormulaValue::String("Hello".to_string()),
            FormulaValue::String("World".to_string()),
        ];
        let result = textjoin(", ", false, &values);
        assert_eq!(result, FormulaValue::String("Hello, World".to_string()));
    }

    #[test]
    fn test_textsplit() {
        let result = textsplit("a,b,c", ",", None);
        assert_eq!(result, vec![vec!["a".to_string(), "b".to_string(), "c".to_string()]]);
    }

    #[test]
    fn test_proper() {
        let result = proper("hello WORLD");
        assert_eq!(result, FormulaValue::String("Hello World".to_string()));
    }

    #[test]
    fn test_find() {
        let result = find("world", "Hello world!", None).unwrap();
        assert_eq!(result, FormulaValue::Number(7.0));
    }

    #[test]
    fn test_substitute() {
        let result = substitute("Hello world world", "world", "there", None);
        assert_eq!(result, FormulaValue::String("Hello there there".to_string()));
    }
}
