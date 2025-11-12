#!/usr/bin/env python3

# Read the functions.rs file
with open('/home/loki/nexus-sheets/src-tauri/src/formula/functions.rs', 'r') as f:
    content = f.read()

# More specific replacement - only replace calls with exactly 2 arguments
import re

# Pattern for evaluator.evaluate with exactly 2 arguments (not 4)
# This pattern looks for evaluator.evaluate(XXX, YYY) where it's not already followed by two more arguments
pattern = r'evaluator\.evaluate\(((?:(?!\)).)*?), ((?:(?!\)).)*?)\)'

# We need to be more careful to avoid changing calls that already have 4 args
# Replace only those that don't already have 4 arguments
lines = content.split('\n')
new_lines = []

for line in lines:
    # Check if it has evaluator.evaluate with 2 arguments, but not already 4
    if 'evaluator.evaluate(' in line and line.count(',') == 2 and 'None, None' not in line:
        # This is likely a 2-argument call - replace it
        line = re.sub(r'evaluator\.evaluate\(([^,]*), ([^)]*)\)', 
                      r'evaluator.evaluate(\1, \2, None, None)', 
                      line)
    new_lines.append(line)

content = '\n'.join(new_lines)

# Write the file back
with open('/home/loki/nexus-sheets/src-tauri/src/formula/functions.rs', 'w') as f:
    f.write(content)

print("Functions.rs has been updated successfully")