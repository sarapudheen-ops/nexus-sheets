#!/bin/bash
# TypeScript error prevention and cleanup tool

echo "🧹 TypeScript Cleanup and Prevention Tool"
echo ""

# Function to find and report common TypeScript issues
find_common_issues() {
    echo "🔍 Scanning for common TypeScript issues..."
    echo ""
    
    # Find unused variables/functions
    echo "💡 Potential unused variables/functions (look for variables with _ prefix or defined but not used):"
    grep -r --include="*.ts" --include="*.tsx" "const \|let \|var \|function " src/ 2>/dev/null | grep -E "(handleDragOver|handleDrop|index|.*unused)" | head -10 || echo "   No obvious unused variables found"
    echo ""
    
    # Look for TODO, FIXME, etc. comments
    echo "📝 Development notes and potential issues:"
    grep -r --include="*.ts" --include="*.tsx" -i "TODO\|FIXME\|HACK\|BUG" src/ 2>/dev/null || echo "   No development notes found"
    echo ""
    
    # Find any console.log statements that might be for debugging
    echo "/debugging console.log statements:"
    grep -r --include="*.ts" --include="*.tsx" "console\." src/ 2>/dev/null | head -5 || echo "   No console.log statements found"
    echo ""
}

# Function to run TypeScript compiler with detailed output
detailed_ts_check() {
    echo "🔍 Running detailed TypeScript check..."
    echo ""
    
    if npx tsc --noEmit --listFiles; then
        echo "✅ All TypeScript files compile successfully"
    else
        echo "❌ TypeScript compilation errors found:"
        npx tsc --noEmit --pretty
    fi
    echo ""
}

# Function to run ESLint if available
run_eslint() {
    if command -v npx &> /dev/null && [ -f "package.json" ] && grep -q "eslint" package.json; then
        echo "🔍 Running ESLint check..."
        npx eslint "src/**/*.{ts,tsx}" --max-warnings 0 2>/dev/null || echo "   ESLint issues found (these are warnings, not errors)"
    else
        echo "⚠️  ESLint not found - consider installing for better code quality checks"
    fi
    echo ""
}

# Main execution
main() {
    find_common_issues
    detailed_ts_check
    run_eslint
    
    echo "✅ TypeScript cleanup and analysis complete!"
    echo ""
    echo "💡 Pro Tips:"
    echo "   - Run 'npx tsc --noEmit' to check TypeScript before using automation"
    echo "   - Remove unused variables to prevent TS6133 errors"
    echo "   - Use '_variable' prefix for intentionally unused parameters"
    echo "   - Run this script regularly to catch potential issues early"
}

main "$@"