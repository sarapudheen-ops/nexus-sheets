# Implementation Plan

- [ ] 1. Implement core data models and storage
  - [ ] 1.1 Create Project, Task, and WBS structures
    - Define Project struct with id, name, dates, tasks, resources, baselines
    - Define Task struct with all scheduling fields (dates, duration, constraints, float, critical path)
    - Implement WBS code generation based on hierarchy
    - Add parent-child relationship management
    - _Requirements: 1.1, 1.4, 1.5, 1.8_
  
  - [ ] 1.2 Create Dependency structures
    - Define Dependency struct with predecessor, successor, type, and lag
    - Define DependencyType enum (FS, SS, FF, SF)
    - Implement dependency storage in tasks
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_
  
  - [ ] 1.3 Create Resource and ResourceAssignment structures
    - Define Resource struct with type, cost rates, max units, calendar
    - Define ResourceAssignment struct linking resources to tasks
    - Implement resource storage and assignment management
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5, 6.6_
  
  - [ ] 1.4 Create Calendar structures
    - Define Calendar struct with work weeks and exceptions
    - Define WorkWeek, WorkDay, and TimePeriod structures
    - Define CalendarException for holidays and special days
    - Implement calendar storage and retrieval
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.6_
  
  - [ ] 1.5 Create Baseline structures
    - Define Baseline struct with task snapshots
    - Define TaskBaseline with saved dates, duration, cost
    - Implement baseline storage and comparison logic
    - _Requirements: 9.1, 9.2, 9.3, 9.7_

- [ ] 2. Implement calendar engine
  - [ ] 2.1 Implement working time calculations
    - Create function to add working duration to a date
    - Create function to calculate working duration between dates
    - Handle work periods within days
    - _Requirements: 8.5_
  
  - [ ] 2.2 Implement calendar exception handling
    - Apply exceptions to override base calendar
    - Handle overlapping exceptions
    - _Requirements: 8.3_
  
  - [ ] 2.3 Implement resource calendar support
    - Allow resources to have custom calendars
    - Merge project and resource calendars for calculations
    - _Requirements: 8.4, 6.7_

- [ ] 3. Implement scheduling engine with CPM
  - [ ] 3.1 Create dependency graph using petgraph
    - Build directed graph from task dependencies
    - Implement topological sorting
    - _Requirements: 3.7_
  
  - [ ] 3.2 Implement circular dependency detection
    - Use DFS to detect cycles before adding dependencies
    - Return error when circular dependency is detected
    - _Requirements: 3.7_
  
  - [ ] 3.3 Implement forward pass (early dates)
    - Calculate early start dates based on predecessors
    - Calculate early finish dates using duration and calendar
    - Handle different dependency types (FS, SS, FF, SF)
    - Apply lag and lead time
    - _Requirements: 2.2, 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_
  
  - [ ] 3.4 Implement backward pass (late dates)
    - Calculate late finish dates based on successors
    - Calculate late start dates using duration and calendar
    - Handle different dependency types
    - _Requirements: 2.2, 4.7_
  
  - [ ] 3.5 Implement float calculations
    - Calculate total float (late start - early start)
    - Calculate free float (minimum successor early start - task early finish)
    - _Requirements: 4.3, 4.4_
  
  - [ ] 3.6 Implement critical path identification
    - Mark tasks with zero total float as critical
    - Identify near-critical paths with configurable threshold
    - _Requirements: 4.1, 4.2, 4.5, 4.6_
  
  - [ ] 3.7 Implement constraint handling
    - Support ASAP, ALAP, MSO, MFO, SNET, SNLT, FNET, FNLT constraints
    - Apply constraints during forward/backward pass
    - _Requirements: 2.4_
  
  - [ ] 3.8 Implement milestone support
    - Handle zero-duration tasks
    - Display milestones differently in calculations
    - _Requirements: 2.8_
  
  - [ ] 3.9 Implement schedule recalculation
    - Trigger recalculation when tasks or dependencies change
    - Implement incremental updates for performance
    - _Requirements: 2.7_

- [ ] 4. Implement resource management engine
  - [ ] 4.1 Implement resource workload calculation
    - Calculate daily/weekly workload for each resource
    - Sum units across all task assignments
    - Use calendar to determine working days
    - _Requirements: 7.1_
  
  - [ ] 4.2 Implement over-allocation detection
    - Compare workload to resource max units
    - Identify dates where resources are over-allocated
    - _Requirements: 7.2, 7.7_
  
  - [ ] 4.3 Implement resource leveling algorithm
    - Find tasks that can be delayed (have float)
    - Delay tasks to resolve over-allocations
    - Maintain task dependencies during leveling
    - _Requirements: 7.4, 7.5, 7.6_
  
  - [ ] 4.4 Implement cost calculations
    - Calculate task costs from resource assignments
    - Handle labor (hourly), material (per unit), equipment costs
    - Add fixed costs and cost per use
    - Roll up costs to summary tasks
    - _Requirements: 6.4, 11.1, 11.2, 11.4, 11.5_

- [ ] 5. Implement earned value management
  - [ ] 5.1 Implement PV calculation
    - Calculate planned value based on baseline schedule
    - Determine planned progress at status date
    - _Requirements: 12.1_
  
  - [ ] 5.2 Implement EV calculation
    - Calculate earned value based on percent complete
    - Use baseline costs
    - _Requirements: 12.2_
  
  - [ ] 5.3 Implement AC calculation
    - Sum actual costs from resource assignments
    - Include actual costs entered manually
    - _Requirements: 12.3, 11.3_
  
  - [ ] 5.4 Implement variance and index calculations
    - Calculate SV, CV, SPI, CPI
    - Calculate EAC, ETC using various methods
    - _Requirements: 12.4, 12.5, 12.6, 12.7, 12.8, 12.9_
  
  - [ ] 5.5 Create EVM reporting functions
    - Generate EVM metrics for reports
    - Create variance analysis
    - _Requirements: 12.10_

- [ ] 6. Implement progress tracking
  - [ ] 6.1 Add actual date fields to tasks
    - Store actual start and actual finish dates
    - Update task status based on actuals
    - _Requirements: 10.1_
  
  - [ ] 6.2 Implement percent complete tracking
    - Allow manual entry of percent complete
    - Support different calculation methods (duration %, physical %, units)
    - _Requirements: 10.2, 10.8_
  
  - [ ] 6.3 Implement remaining duration tracking
    - Calculate or allow manual entry of remaining duration
    - Update finish dates based on remaining duration
    - _Requirements: 10.3_
  
  - [ ] 6.4 Implement variance calculations
    - Calculate schedule variance (actual vs. planned dates)
    - Display variance in task views
    - _Requirements: 10.4_
  
  - [ ] 6.5 Implement status date handling
    - Set project status date (data date)
    - Use status date for progress calculations
    - _Requirements: 10.6_
  
  - [ ] 6.6 Calculate project completion percentage
    - Roll up task progress to project level
    - Support different rollup methods
    - _Requirements: 10.7_

- [ ] 7. Implement baseline management
  - Create baseline save functionality
  - Store baseline dates, durations, costs for all tasks
  - Support multiple baselines (primary, secondary, tertiary)
  - Implement baseline comparison logic
  - Calculate variance between current and baseline
  - Prevent baseline modification after creation
  - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5, 9.6, 9.7_

- [ ] 8. Implement Gantt chart visualization
  - [ ] 8.1 Set up D3.js Gantt chart component
    - Create React component with D3.js integration
    - Set up SVG canvas and coordinate system
    - Implement time scale (x-axis) with zoom levels
    - _Requirements: 5.6, 5.7_
  
  - [ ] 8.2 Render task bars
    - Draw horizontal bars for tasks based on dates
    - Use different colors for critical vs. non-critical tasks
    - Render milestones as diamond symbols
    - _Requirements: 5.1, 5.3, 5.4_
  
  - [ ] 8.3 Render progress indicators
    - Show filled portion of bars for percent complete
    - Display progress visually
    - _Requirements: 5.5, 10.5_
  
  - [ ] 8.4 Render dependency lines
    - Draw connecting lines between dependent tasks
    - Handle different dependency types visually
    - _Requirements: 5.2, 3.9_
  
  - [ ] 8.5 Render baseline bars
    - Display baseline bars alongside current schedule
    - Show variance visually
    - _Requirements: 9.4_
  
  - [ ] 8.6 Add today marker
    - Display vertical line for current date
    - _Requirements: 5.8_
  
  - [ ] 8.7 Implement drag-and-drop for task dates
    - Allow dragging task bars to change dates
    - Update task start/finish dates on drag
    - Recalculate schedule after drag
    - _Requirements: 5.9_
  
  - [ ] 8.8 Implement drag-and-drop for dependencies
    - Allow dragging from task to task to create dependencies
    - Show visual feedback during drag
    - _Requirements: 5.10_

- [ ] 9. Implement task list view
  - [ ] 9.1 Create virtualized task list component
    - Use @tanstack/react-virtual for performance
    - Display hierarchical task structure
    - Support expand/collapse of task groups
    - _Requirements: 1.6_
  
  - [ ] 9.2 Implement task editing
    - Allow inline editing of task fields
    - Validate input and update backend
    - _Requirements: 1.3_
  
  - [ ] 9.3 Implement indent/outdent operations
    - Add buttons or keyboard shortcuts for indent/outdent
    - Update task hierarchy and WBS codes
    - _Requirements: 1.7_
  
  - [ ] 9.4 Display calculated fields
    - Show early/late dates, float, critical path indicator
    - Display costs and progress
    - _Requirements: 4.7_

- [ ] 10. Implement resource view
  - [ ] 10.1 Create resource list component
    - Display all resources with properties
    - Show resource assignments
    - _Requirements: 6.6_
  
  - [ ] 10.2 Create resource allocation graph
    - Display workload over time as bar chart or heatmap
    - Highlight over-allocated periods
    - _Requirements: 7.3, 7.7_
  
  - [ ] 10.3 Add resource editing
    - Allow creating, editing, deleting resources
    - Update resource properties (rates, units, calendar)
    - _Requirements: 6.1_

- [ ] 11. Implement filtering and grouping
  - [ ] 11.1 Create filter system
    - Support filtering by status, resource, date range, critical path
    - Apply filters to task list and Gantt chart
    - _Requirements: 13.1, 13.4_
  
  - [ ] 11.2 Create grouping system
    - Support grouping by WBS, resource, status, custom fields
    - Display grouped tasks with headers
    - _Requirements: 13.2_
  
  - [ ] 11.3 Implement filter persistence
    - Save and load filter sets
    - _Requirements: 13.3_
  
  - [ ] 11.4 Implement sorting
    - Support sorting by any column
    - Support multi-level sorting
    - Maintain hierarchy during sort
    - _Requirements: 13.5, 13.6, 13.7_

- [ ] 12. Implement custom fields
  - Create custom field definition system
  - Support text, number, date, dropdown, yes/no types
  - Add custom field values to tasks and resources
  - Support filtering, sorting, grouping by custom fields
  - Display custom fields in views
  - Support formulas in custom fields
  - _Requirements: 14.1, 14.2, 14.3, 14.4, 14.5, 14.6_

- [ ] 13. Implement reporting engine
  - [ ] 13.1 Create task report generator
    - Generate customizable task lists
    - Apply filters, sorting, grouping
    - _Requirements: 15.1_
  
  - [ ] 13.2 Create resource report generator
    - Generate resource usage reports
    - Show workload, costs, utilization
    - _Requirements: 15.2_
  
  - [ ] 13.3 Create cost report generator
    - Generate budget vs. actual cost reports
    - Show cost breakdown by task, resource, type
    - _Requirements: 15.3, 11.6_
  
  - [ ] 13.4 Create EVM report generator
    - Generate earned value reports with metrics
    - Show variance analysis and forecasts
    - _Requirements: 15.4_
  
  - [ ] 13.5 Create critical path report
    - List critical path tasks
    - Show float and dates
    - _Requirements: 15.5_
  
  - [ ] 13.6 Create milestone report
    - List milestones with dates and status
    - _Requirements: 15.6_
  
  - [ ] 13.7 Implement report export
    - Export reports to PDF, Excel, CSV
    - _Requirements: 15.7_
  
  - [ ] 13.8 Create dashboard views
    - Display key project metrics (schedule, cost, progress)
    - Show charts and graphs
    - _Requirements: 15.8_

- [ ] 14. Implement multi-project management
  - Support creating and managing multiple projects
  - Implement cross-project dependencies
  - Support resource sharing across projects
  - Calculate resource allocation across all projects
  - Create consolidated multi-project views
  - Support master project and subproject relationships
  - Roll up data from subprojects to master
  - _Requirements: 16.1, 16.2, 16.3, 16.4, 16.5, 16.6, 16.7_

- [ ] 15. Implement risk management
  - Create risk item structures with probability, impact, score
  - Associate risks with tasks
  - Support risk mitigation plans
  - Track risk status (open, mitigated, closed)
  - Create risk register view
  - Support risk categories and owners
  - _Requirements: 17.1, 17.2, 17.3, 17.4, 17.5, 17.6, 17.7_

- [ ] 16. Implement issue tracking
  - Create issue item structures with priority, status
  - Associate issues with tasks
  - Support issue assignment to resources
  - Implement issue status workflow
  - Support issue comments and history
  - Create issue log view
  - Support issue categories and severity
  - _Requirements: 18.1, 18.2, 18.3, 18.4, 18.5, 18.6, 18.7_

- [ ] 17. Implement what-if analysis
  - Create scenario copy functionality
  - Allow modifying scenarios independently
  - Implement scenario comparison views
  - Support schedule, cost, resource scenario analysis
  - Allow merging scenario changes to main project
  - _Requirements: 19.1, 19.2, 19.3, 19.4, 19.5_

- [ ] 18. Implement Microsoft Project import/export
  - [ ] 18.1 Implement MS Project XML import
    - Parse MS Project XML files
    - Extract projects, tasks, resources, calendars, assignments
    - Map MS Project fields to internal structures
    - _Requirements: 20.1, 20.7_
  
  - [ ] 18.2 Implement MS Project XML export
    - Generate MS Project XML format
    - Write projects, tasks, resources, calendars, assignments
    - _Requirements: 20.2, 20.7_

- [ ] 19. Implement Primavera P6 import/export
  - [ ] 19.1 Implement Primavera XER import
    - Parse XER file format (tab-delimited tables)
    - Extract projects, tasks, dependencies, resources
    - Map Primavera fields to internal structures
    - _Requirements: 20.3, 20.7_
  
  - [ ] 19.2 Implement Primavera XML import
    - Parse Primavera XML format
    - Extract project data
    - _Requirements: 20.3, 20.7_
  
  - [ ] 19.3 Implement Primavera XML export
    - Generate Primavera XML format
    - Write project data
    - _Requirements: 20.4, 20.7_

- [ ] 20. Implement CSV import/export
  - Implement CSV import for task data
  - Implement CSV export for task data
  - Support configurable column mapping
  - _Requirements: 20.5, 20.6_

- [ ] 21. Implement collaboration features
  - Implement task assignment with notifications
  - Add task comments and discussion threads
  - Support file attachments to tasks
  - Create activity log showing changes
  - Implement user permissions (view, edit, admin)
  - Support project sharing with team members
  - _Requirements: 21.1, 21.2, 21.3, 21.4, 21.5, 21.6_

- [ ] 22. Implement project templates
  - Create template save functionality
  - Create new projects from templates
  - Build template library with common project types
  - Preserve task structures, dependencies, resources in templates
  - Allow template customization before project creation
  - _Requirements: 22.1, 22.2, 22.3, 22.4, 22.5_

- [ ] 23. Implement printing and export
  - [ ] 23.1 Implement Gantt chart printing
    - Support customizable page layout
    - Handle multi-page printing with page breaks
    - _Requirements: 23.1, 23.4_
  
  - [ ] 23.2 Implement report printing
    - Print task lists and reports
    - _Requirements: 23.2_
  
  - [ ] 23.3 Implement Gantt chart image export
    - Export as PNG, SVG, PDF
    - _Requirements: 23.3_
  
  - [ ] 23.4 Add print preview
    - Show preview before printing
    - _Requirements: 23.5_
  
  - [ ] 23.5 Add custom headers and footers
    - Support custom text in headers/footers
    - _Requirements: 23.6_

- [ ] 24. Implement undo/redo for project operations
  - Create Action trait for project operations
  - Implement undo/redo stacks
  - Support undo for all project modifications
  - Maintain history of at least 100 actions
  - Add keyboard shortcuts (Ctrl+Z, Ctrl+Y)
  - Clear redo history on new changes
  - _Requirements: 25.1, 25.2, 25.3, 25.4, 25.5_

- [ ] 25. Implement performance optimizations
  - [ ] 25.1 Optimize scheduling calculations
    - Use incremental updates instead of full recalculation
    - Cache calculated values (float, critical path)
    - Use parallel processing for independent tasks
    - _Requirements: 24.2_
  
  - [ ] 25.2 Optimize Gantt chart rendering
    - Use virtualization for large task lists
    - Render only visible time range
    - Use canvas for better performance with many tasks
    - _Requirements: 24.3_
  
  - [ ] 25.3 Implement lazy loading
    - Load task details on demand
    - Lazy load subprojects
    - _Requirements: 24.4_
  
  - [ ] 25.4 Add progress indicators
    - Show progress for long-running operations
    - Keep UI responsive during calculations
    - _Requirements: 24.5_
  
  - [ ] 25.5 Test with large projects
    - Verify performance with 10,000 tasks
    - Ensure calculations complete within 2 seconds
    - Ensure rendering completes within 1 second
    - _Requirements: 24.1, 24.2, 24.3_

- [ ] 26. Implement Tauri IPC commands
  - [ ] 26.1 Create project management commands
    - create_project, load_project, save_project, delete_project
    - _Requirements: 1.1_
  
  - [ ] 26.2 Create task management commands
    - add_task, update_task, delete_task, indent_task, outdent_task
    - _Requirements: 1.3, 1.7_
  
  - [ ] 26.3 Create dependency management commands
    - add_dependency, remove_dependency
    - _Requirements: 3.8_
  
  - [ ] 26.4 Create scheduling commands
    - calculate_schedule, recalculate_schedule
    - _Requirements: 2.7_
  
  - [ ] 26.5 Create resource management commands
    - add_resource, update_resource, delete_resource, assign_resource
    - _Requirements: 6.1, 6.2_
  
  - [ ] 26.6 Create baseline commands
    - save_baseline, compare_baseline
    - _Requirements: 9.1, 9.5_
  
  - [ ] 26.7 Create leveling commands
    - level_resources
    - _Requirements: 7.4_
  
  - [ ] 26.8 Create import/export commands
    - import_ms_project, export_ms_project, import_primavera, export_primavera
    - _Requirements: 20.1, 20.2, 20.3, 20.4_

- [ ] 27. Implement state management
  - Create ProjectState store with Zustand
  - Define actions for all project operations
  - Integrate store with React components
  - Handle state persistence
  - Sync state with backend
  - _Requirements: All UI-related requirements_

- [ ] 28. Create project dashboard
  - Display project overview (dates, progress, cost)
  - Show schedule performance metrics (SPI, critical path)
  - Show cost performance metrics (CPI, variance)
  - Display resource utilization summary
  - Show upcoming milestones
  - Display recent activity
  - _Requirements: 15.8_

- [ ] 29. Implement keyboard shortcuts
  - Add shortcuts for common operations (new task, delete, indent, outdent)
  - Add shortcuts for navigation (up, down, expand, collapse)
  - Add shortcuts for undo/redo
  - Add shortcuts for save, print
  - _Requirements: 25.4_

- [ ] 30. Wire all components together
  - Connect frontend components to Tauri backend commands
  - Ensure all features work end-to-end
  - Handle error cases gracefully
  - Add loading states for async operations
  - Test integration between spreadsheet and project planning features
  - _Requirements: All requirements_
