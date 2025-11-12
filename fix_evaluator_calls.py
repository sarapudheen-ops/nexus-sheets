#!/usr/bin/env python3
import re

# Read the functions.rs file
with open('/home/loki/nexus-sheets/src-tauri/src/formula/functions.rs', 'r') as f:
    content = f.read()

# This is the original file. Now I need to replace evaluator.evaluate calls with 2 arguments to use evaluate_with_named_ranges(None, None)
# Only evaluator.evaluate calls that have exactly 2 arguments

lines = content.split('\n')
new_lines = []

for line in lines:
    # Look for evaluator.evaluate with exactly 2 arguments (not already using evaluate_with_named_ranges)
    if ('evaluator.evaluate(' in line and 
        'evaluate_with_named_ranges' not in line and  
        line.count(',') == 1 and  # This means there's one comma, so 2 args total (arg1, arg2)
        'evaluator.evaluate(' in line.split('#')[0]):  # Not in a comment
        
        # Replace with evaluate_with_named_ranges
        line = re.sub(r'evaluator\.evaluate\(([^,]+), ([^)]+)\)', 
                      r'evaluator.evaluate_with_named_ranges(\1, \2, None, None)', 
                      line)
    new_lines.append(line)

content = '\n'.join(new_lines)

# Write the file back
with open('/home/loki/nexus-sheets/src-tauri/src/formula/functions.rs', 'w') as f:
    f.write(content)

print("Functions.rs has been updated successfully")