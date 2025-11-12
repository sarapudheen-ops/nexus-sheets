#!/usr/bin/env python3

# Read the evaluator.rs file
with open('/home/loki/nexus-sheets/src-tauri/src/formula/evaluator.rs', 'r') as f:
    content = f.read()

# Replace the specific NameError with NamedRange handling
old_code = """                }
                
                Err(FormulaError::NameError)
            }
"""

new_code = """                }
                
                // For now, treat all other identifiers as potential named ranges
                // In a more sophisticated implementation, we'd check if it's a known function first
                let ident_name = name.clone();
                self.advance();
                Ok(ExprNode::NamedRange(ident_name))
            }
"""

# Make the replacement
content = content.replace(old_code, new_code)

# Write the file back
with open('/home/loki/nexus-sheets/src-tauri/src/formula/evaluator.rs', 'w') as f:
    f.write(content)

print("Evaluator.rs has been updated successfully")