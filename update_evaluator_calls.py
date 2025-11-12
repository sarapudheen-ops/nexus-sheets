#!/usr/bin/env python3

# Read the functions.rs file
with open('/home/loki/nexus-sheets/src-tauri/src/formula/functions.rs', 'r') as f:
    content = f.read()

# Replace evaluator.evaluate calls with 2 arguments to 4 arguments
# Pattern: evaluator.evaluate(&args[X], cell_values)
# Replace with: evaluator.evaluate(&args[X], cell_values, None, None)

import re

# Replace calls with the pattern evaluator.evaluate(&args[X], cell_values)
content = re.sub(r'evaluator\.evaluate\((&args\[\d+\]), (cell_values)\)', 
                 r'evaluator.evaluate(\1, \2, None, None)', 
                 content)

# Replace calls with the pattern evaluator.evaluate(arg, cell_values)
content = re.sub(r'evaluator\.evaluate\((arg|args\[\d+\]), (cell_values)\)', 
                 r'evaluator.evaluate(\1, \2, None, None)', 
                 content)

# Write the file back
with open('/home/loki/nexus-sheets/src-tauri/src/formula/functions.rs', 'w') as f:
    f.write(content)

print("Functions.rs has been updated successfully")