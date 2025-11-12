# Automated Development Tools for Nexus Sheets

This project includes automated tools to streamline your development workflow for debugging, building, and testing.

## Quick Start Options

### 1. Debug Automation (Development Mode)
For active development with hot reload:

**Via Command Palette:**
1. Open Kiro IDE
2. Press `Ctrl+Shift+P` (or `Cmd+Shift+P` on macOS)
3. Type "autodebug" and select the command
4. The debugging session will start automatically

**Via Terminal:**
```bash
# Run from project root
.kiro/automate-debug.sh
```

### 2. Build Automation (Production)
To create a production-ready application:

**Via Command Palette:**
1. Open Kiro IDE
2. Press `Ctrl+Shift+P` (or `Cmd+Shift+P` on macOS)
3. Type "autobuild" and select the command
4. The build process will start automatically

**Via Terminal:**
```bash
# Run from project root
.kiro/automate-build.sh
```

### 3. Combined Automation (All-in-One Tool)
Interactive tool for debug, build, or test:

**Via Command Palette:**
1. Open Kiro IDE
2. Press `Ctrl+Shift+P` (or `Cmd+Shift+P` on macOS)
3. Type "autoall" and select the command
4. Choose your preferred option from the menu

**Via Terminal:**
```bash
# Run from project root
.kiro/automate-combined.sh
```

## What Each Automation Does

### Debug Automation
1. **Dependency Check**: Verifies Node.js, npm, and Rust are installed
2. **Dependency Installation**: Runs `npm install` if needed
3. **TypeScript Check**: Verifies TypeScript compilation without errors
4. **Start Debug Session**: Launches the Tauri development server with hot reload
5. **Cleanup**: Handles cleanup when debugging ends

### Build Automation
1. **Dependency Check**: Verifies all required tools are installed
2. **Dependency Installation**: Runs `npm install` if needed
3. **TypeScript Check**: Verifies TypeScript compilation
4. **Run Tests**: Executes test suite (if available)
5. **Build Process**: Creates production builds for both frontend and desktop app
6. **Output**: Places built application in `src-tauri/target/release/bundle/`

### Combined Automation
Interactive menu with options for:
- Debug (full development setup)
- Build (production build)
- Test (run tests only)
- Quick Debug (skip dependency checks)

## Automation Components

- `.kiro/debug-automation.kiro` - Main automation configuration
- `.kiro/automate-debug.sh` - Shell script for debugging tasks
- `.kiro/automate-build.sh` - Shell script for building tasks
- `.kiro/automate-combined.sh` - Shell script for all-in-one tool
- `.kiro/commands/autodebug.kiro` - Kiro IDE command definition for debugging
- `.kiro/commands/autobuild.kiro` - Kiro IDE command definition for building
- `.kiro/commands/autoall.kiro` - Kiro IDE command definition for combined tool

## Output Locations

### After Building:
- **Frontend Output**: `dist/` directory
- **Desktop App**: `src-tauri/target/release/bundle/`
  - Windows: `.exe` file
  - macOS: `.app` file
  - Linux: `.AppImage` or `.deb` file

## Troubleshooting

### If dependencies fail to install:
- Make sure you have sufficient permissions
- Check your internet connection
- Verify Node.js, npm, and Rust are properly installed

### If TypeScript compilation fails:
- Check for syntax errors in your code
- Verify TypeScript configuration is correct
- Common issues: unused variables/functions, type mismatches, missing properties
- The automation will prevent debugging/building if TypeScript errors exist and provide helpful suggestions

### If the app doesn't start (debug mode):
- Check if port 5173 is available
- Look for any error messages in the terminal

### If the build fails:
- Ensure you have enough disk space
- Check that Rust and Tauri CLI are properly installed
- Verify all dependencies are installed

### Recent Fixes Applied:
- Fixed unused variable errors in Tabs.tsx (handleDragOver, handleDrop, index parameters)
- Added tab_color property to SheetMetadata type to support sheet tab coloring
- TypeScript compilation now strictly enforced before debugging/building
- Added port conflict detection and resolution for common development issues

### Advanced TypeScript Error Handling:
The automation scripts now provide:
- Detailed error information with common fixes
- Interactive options to see verbose error output
- Prevention of proceeding with broken code
- Helpful suggestions for common TypeScript issues

### Port Conflict Management:
Common issue: "Port 5173 is already in use" - now handled automatically:
- Scripts detect when port 5173 is in use
- Offer to kill existing processes automatically
- Provide clear options when conflicts occur

### TypeScript Cleanup Tool:
Run `.kiro/ts-cleanup-tool.sh` or the `tscleanup` command to:
- Scan for common TypeScript issues
- Find unused variables/functions
- Identify development notes (TODO, FIXME, etc.)
- Run detailed TypeScript checks
- Provide proactive suggestions to prevent errors

### Port Management Utility:
Run `.kiro/port-manager.sh` or the `portmanager` command to:
- Check port status: `portmanager check`
- Kill processes: `portmanager kill` 
- List processes: `portmanager list`
- Free up port: `portmanager free`
- Check all dev ports: `portmanager all`
- Provides interactive port management for development workflow

## Customization

You can modify any automation by editing:
- `.kiro/automate-debug.sh` - For debug customization
- `.kiro/automate-build.sh` - For build customization
- `.kiro/automate-combined.sh` - For combined tool customization
- Configuration files for changes to the Kiro IDE integration