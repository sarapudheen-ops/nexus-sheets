# Design Document: Project Planning and Management Features

## 1. System Architecture Overview

### 1.1 High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│              Frontend (React + TypeScript)                   │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │ Gantt Chart  │  │  Task List   │  │  Resource    │      │
│  │  (D3.js)     │  │  (Virtual)   │  │   View       │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │  Timeline    │  │  Reports &   │  │  Dashboard   │      │
│  │   Controls   │  │  Analytics   │  │   Widgets    │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────┬───────────────────────────────────┘
                          │ Tauri IPC
┌─────────────────────────▼───────────────────────────────────┐
│                Backend (Rust + Tauri)                        │
│  ┌──────────────────────────────────────────────────┐      │
│  │         Scheduling Engine (CPM/PERT)              │      │
│  │  ┌────────────┐  ┌────────────┐  ┌────────────┐ │      │
│  │  │ Critical   │  │ Dependency │  │  Calendar  │ │      │
│  │  │   Path     │  │   Graph    │  │   Engine   │ │      │
│  │  └────────────┘  └────────────┘  └────────────┘ │      │
│  └──────────────────────────────────────────────────┘      │
│  ┌──────────────────────────────────────────────────┐      │
│  │         Resource Management Engine                │      │
│  │  - Allocation  - Leveling  - Cost Calculation     │      │
│  └──────────────────────────────────────────────────┘      │
│  ┌──────────────────────────────────────────────────┐      │
│  │            Project Data Layer                     │      │
│  │  - Projects  - Tasks  - Resources  - Baselines   │      │
│  └──────────────────────────────────────────────────┘      │
│  ┌──────────────────────────────────────────────────┐      │
│  │         Import/Export Engine                      │      │
│  │  - MS Project  - Primavera  - CSV                 │      │
│  └──────────────────────────────────────────────────┘      │
└─────────────────────────────────────────────────────────────┘
```

### 1.2 Technology Stack

| Layer | Technology | Rationale |
|-------|-----------|-----------|
| Gantt Rendering | D3.js or DHTMLX Gantt | Rich visualization, interactive features |
| Timeline | Custom React + Canvas | High performance for large datasets |
| Scheduling | Rust (petgraph) | Graph algorithms for CPM, dependency resolution |
| Data Storage | Rust (serde) | Efficient serialization, type safety |
| Import/Export | Rust (xml-rs, csv) | Native file format support |

## 2. Core Data Models

### 2.1 Project Structure

```rust
struct Project {
    id: ProjectId,
    name: String,
    description: Option<String>,
    start_date: NaiveDate,
    finish_date: NaiveDate,
    status_date: Option<NaiveDate>,
    calendar_id: CalendarId,
    tasks: HashMap<TaskId, Task>,
    resources: HashMap<ResourceId, Resource>,
    baselines: Vec<Baseline>,
    custom_fields: HashMap<String, CustomFieldDef>,
}
```

### 2.2 Task Structure

```rust
struct Task {
    id: TaskId,
    wbs: String,
    name: String,
    duration: Duration,
    start_date: NaiveDate,
    finish_date: NaiveDate,
    constraint_type: ConstraintType,
    constraint_date: Option<NaiveDate>,
    percent_complete: f32,
    task_type: TaskType,
    parent_id: Option<TaskId>,
    children: Vec<TaskId>,
    predecessors: Vec<Dependency>,
    successors: Vec<Dependency>,
    resource_assignments: Vec<ResourceAssignment>,
    actual_start: Option<NaiveDate>,
    actual_finish: Option<NaiveDate>,
    baseline_start: Option<NaiveDate>,
    baseline_finish: Option<NaiveDate>,
    baseline_duration: Option<Duration>,
    early_start: NaiveDate,
    early_finish: NaiveDate,
    late_start: NaiveDate,
    late_finish: NaiveDate,
    total_float: Duration,
    free_float: Duration,
    is_critical: bool,
    is_milestone: bool,
    calendar_id: Option<CalendarId>,
    fixed_cost: f64,
    custom_fields: HashMap<String, CustomFieldValue>,
}

enum TaskType {
    FixedDuration,
    FixedUnits,
    FixedWork,
}

enum ConstraintType {
    AsSoonAsPossible,
    AsLateAsPossible,
    MustStartOn,
    MustFinishOn,
    StartNoEarlierThan,
    StartNoLaterThan,
    FinishNoEarlierThan,
    FinishNoLaterThan,
}
```

### 2.3 Dependency Structure

```rust
struct Dependency {
    predecessor_id: TaskId,
    successor_id: TaskId,
    dependency_type: DependencyType,
    lag: Duration,
}

enum DependencyType {
    FinishToStart,   // FS
    StartToStart,    // SS
    FinishToFinish,  // FF
    StartToFinish,   // SF
}
```

### 2.4 Resource Structure

```rust
struct Resource {
    id: ResourceId,
    name: String,
    resource_type: ResourceType,
    email: Option<String>,
    cost_rate: f64,
    cost_per_use: f64,
    max_units: f32,
    calendar_id: CalendarId,
    assignments: Vec<TaskId>,
}

enum ResourceType {
    Labor,
    Material,
    Equipment,
}

struct ResourceAssignment {
    resource_id: ResourceId,
    task_id: TaskId,
    units: f32,
    cost: f64,
    work: Duration,
}
```

### 2.5 Calendar Structure

```rust
struct Calendar {
    id: CalendarId,
    name: String,
    base_calendar: Option<CalendarId>,
    work_weeks: Vec<WorkWeek>,
    exceptions: Vec<CalendarException>,
}

struct WorkWeek {
    name: String,
    start_date: Option<NaiveDate>,
    work_days: HashMap<Weekday, WorkDay>,
}

struct WorkDay {
    is_working: bool,
    work_periods: Vec<TimePeriod>,
}

struct TimePeriod {
    start: NaiveTime,
    end: NaiveTime,
}

struct CalendarException {
    name: String,
    start_date: NaiveDate,
    end_date: NaiveDate,
    is_working: bool,
    work_periods: Vec<TimePeriod>,
}
```

### 2.6 Baseline Structure

```rust
struct Baseline {
    id: BaselineId,
    name: String,
    created_date: NaiveDateTime,
    task_baselines: HashMap<TaskId, TaskBaseline>,
}

struct TaskBaseline {
    start_date: NaiveDate,
    finish_date: NaiveDate,
    duration: Duration,
    cost: f64,
    work: Duration,
}
```

## 3. Scheduling Engine Architecture

### 3.1 Critical Path Method (CPM) Implementation

The scheduling engine uses CPM to calculate task dates and identify the critical path.

```rust
struct SchedulingEngine {
    project: Project,
    dependency_graph: DiGraph<TaskId, Dependency>,
}

impl SchedulingEngine {
    fn calculate_schedule(&mut self) {
        self.forward_pass();
        self.backward_pass();
        self.calculate_float();
        self.identify_critical_path();
    }
    
    fn forward_pass(&mut self) {
        // Calculate early start and early finish dates
        let topo_order = toposort(&self.dependency_graph, None).unwrap();
        for task_id in topo_order {
            let task = self.project.tasks.get_mut(&task_id).unwrap();
            task.early_start = self.calculate_early_start(task_id);
            task.early_finish = self.calculate_early_finish(task_id);
        }
    }
    
    fn backward_pass(&mut self) {
        // Calculate late start and late finish dates
        let mut topo_order = toposort(&self.dependency_graph, None).unwrap();
        topo_order.reverse();
        for task_id in topo_order {
            let task = self.project.tasks.get_mut(&task_id).unwrap();
            task.late_finish = self.calculate_late_finish(task_id);
            task.late_start = self.calculate_late_start(task_id);
        }
    }
    
    fn calculate_float(&mut self) {
        for task in self.project.tasks.values_mut() {
            task.total_float = task.late_start - task.early_start;
            task.free_float = self.calculate_free_float(task.id);
        }
    }
    
    fn identify_critical_path(&mut self) {
        for task in self.project.tasks.values_mut() {
            task.is_critical = task.total_float.num_days() == 0;
        }
    }
}
```

### 3.2 Dependency Graph Management

```rust
impl SchedulingEngine {
    fn add_dependency(&mut self, dep: Dependency) -> Result<(), ScheduleError> {
        // Check for circular dependencies
        if self.would_create_cycle(&dep) {
            return Err(ScheduleError::CircularDependency);
        }
        
        self.dependency_graph.add_edge(
            dep.predecessor_id,
            dep.successor_id,
            dep
        );
        
        Ok(())
    }
    
    fn would_create_cycle(&self, dep: &Dependency) -> bool {
        // Use DFS to detect if adding this edge would create a cycle
        let mut visited = HashSet::new();
        self.dfs_cycle_check(dep.successor_id, dep.predecessor_id, &mut visited)
    }
}
```

### 3.3 Calendar-Aware Date Calculations

```rust
impl Calendar {
    fn add_working_duration(&self, start: NaiveDate, duration: Duration) -> NaiveDate {
        let mut current_date = start;
        let mut remaining_hours = duration.num_hours();
        
        while remaining_hours > 0 {
            if let Some(work_day) = self.get_work_day(current_date) {
                if work_day.is_working {
                    let hours_in_day = work_day.total_hours();
                    remaining_hours -= hours_in_day.min(remaining_hours);
                }
            }
            current_date = current_date.succ();
        }
        
        current_date
    }
    
    fn calculate_working_duration(&self, start: NaiveDate, end: NaiveDate) -> Duration {
        let mut current_date = start;
        let mut total_hours = 0;
        
        while current_date <= end {
            if let Some(work_day) = self.get_work_day(current_date) {
                if work_day.is_working {
                    total_hours += work_day.total_hours();
                }
            }
            current_date = current_date.succ();
        }
        
        Duration::hours(total_hours)
    }
}
```

## 4. Resource Management Engine

### 4.1 Resource Allocation Calculation

```rust
struct ResourceEngine {
    project: Project,
}

impl ResourceEngine {
    fn calculate_resource_workload(&self, resource_id: ResourceId) -> HashMap<NaiveDate, f32> {
        let mut workload = HashMap::new();
        
        for assignment in self.get_assignments(resource_id) {
            let task = self.project.tasks.get(&assignment.task_id).unwrap();
            let mut current_date = task.start_date;
            
            while current_date <= task.finish_date {
                *workload.entry(current_date).or_insert(0.0) += assignment.units;
                current_date = current_date.succ();
            }
        }
        
        workload
    }
    
    fn identify_overallocations(&self, resource_id: ResourceId) -> Vec<(NaiveDate, f32)> {
        let resource = self.project.resources.get(&resource_id).unwrap();
        let workload = self.calculate_resource_workload(resource_id);
        
        workload.into_iter()
            .filter(|(_, units)| *units > resource.max_units)
            .collect()
    }
}
```

### 4.2 Resource Leveling Algorithm

```rust
impl ResourceEngine {
    fn level_resources(&mut self) -> Result<(), LevelingError> {
        // Identify over-allocated resources
        let overallocations = self.find_all_overallocations();
        
        for (resource_id, dates) in overallocations {
            for date in dates {
                // Find tasks that can be delayed
                let tasks = self.get_tasks_on_date(resource_id, date);
                
                // Sort by total float (delay tasks with most float first)
                let mut tasks: Vec<_> = tasks.into_iter()
                    .map(|id| (id, self.project.tasks.get(&id).unwrap().total_float))
                    .collect();
                tasks.sort_by_key(|(_, float)| std::cmp::Reverse(*float));
                
                // Delay tasks until resource is no longer over-allocated
                for (task_id, _) in tasks {
                    if !self.is_overallocated(resource_id, date) {
                        break;
                    }
                    self.delay_task(task_id)?;
                }
            }
        }
        
        Ok(())
    }
}
```

### 4.3 Cost Calculation

```rust
impl ResourceEngine {
    fn calculate_task_cost(&self, task_id: TaskId) -> f64 {
        let task = self.project.tasks.get(&task_id).unwrap();
        let mut total_cost = task.fixed_cost;
        
        for assignment in &task.resource_assignments {
            let resource = self.project.resources.get(&assignment.resource_id).unwrap();
            
            match resource.resource_type {
                ResourceType::Labor => {
                    let work_hours = assignment.work.num_hours() as f64;
                    total_cost += work_hours * resource.cost_rate;
                }
                ResourceType::Material | ResourceType::Equipment => {
                    total_cost += assignment.units as f64 * resource.cost_rate;
                }
            }
            
            total_cost += resource.cost_per_use;
        }
        
        total_cost
    }
}
```

## 5. Earned Value Management

### 5.1 EVM Calculations

```rust
struct EVMEngine {
    project: Project,
}

impl EVMEngine {
    fn calculate_planned_value(&self, status_date: NaiveDate) -> f64 {
        let mut pv = 0.0;
        
        for task in self.project.tasks.values() {
            if let Some(baseline) = self.get_baseline(task.id) {
                let planned_progress = self.calculate_planned_progress(
                    baseline.start_date,
                    baseline.finish_date,
                    status_date
                );
                pv += baseline.cost * planned_progress;
            }
        }
        
        pv
    }
    
    fn calculate_earned_value(&self, status_date: NaiveDate) -> f64 {
        let mut ev = 0.0;
        
        for task in self.project.tasks.values() {
            if let Some(baseline) = self.get_baseline(task.id) {
                ev += baseline.cost * (task.percent_complete / 100.0);
            }
        }
        
        ev
    }
    
    fn calculate_actual_cost(&self, status_date: NaiveDate) -> f64 {
        let mut ac = 0.0;
        
        for task in self.project.tasks.values() {
            // Sum actual costs from resource assignments
            ac += self.calculate_actual_task_cost(task.id, status_date);
        }
        
        ac
    }
    
    fn calculate_metrics(&self, status_date: NaiveDate) -> EVMMetrics {
        let pv = self.calculate_planned_value(status_date);
        let ev = self.calculate_earned_value(status_date);
        let ac = self.calculate_actual_cost(status_date);
        
        EVMMetrics {
            pv,
            ev,
            ac,
            sv: ev - pv,
            cv: ev - ac,
            spi: if pv > 0.0 { ev / pv } else { 0.0 },
            cpi: if ac > 0.0 { ev / ac } else { 0.0 },
            eac: if ev > 0.0 { ac + (self.project_budget() - ev) } else { 0.0 },
        }
    }
}

struct EVMMetrics {
    pv: f64,  // Planned Value
    ev: f64,  // Earned Value
    ac: f64,  // Actual Cost
    sv: f64,  // Schedule Variance
    cv: f64,  // Cost Variance
    spi: f64, // Schedule Performance Index
    cpi: f64, // Cost Performance Index
    eac: f64, // Estimate at Completion
}
```

## 6. Frontend Architecture

### 6.1 Gantt Chart Component

Using D3.js for rendering:

```typescript
interface GanttChartProps {
  tasks: Task[];
  dependencies: Dependency[];
  timeScale: TimeScale;
  onTaskDrag: (taskId: string, newStart: Date, newFinish: Date) => void;
  onDependencyCreate: (from: string, to: string) => void;
}

const GanttChart: React.FC<GanttChartProps> = ({
  tasks,
  dependencies,
  timeScale,
  onTaskDrag,
  onDependencyCreate
}) => {
  const svgRef = useRef<SVGSVGElement>(null);
  
  useEffect(() => {
    const svg = d3.select(svgRef.current);
    
    // Create time scale
    const xScale = d3.scaleTime()
      .domain([minDate, maxDate])
      .range([0, width]);
    
    // Render task bars
    svg.selectAll('.task-bar')
      .data(tasks)
      .join('rect')
      .attr('class', d => d.isCritical ? 'task-bar critical' : 'task-bar')
      .attr('x', d => xScale(d.startDate))
      .attr('y', d => yScale(d.id))
      .attr('width', d => xScale(d.finishDate) - xScale(d.startDate))
      .attr('height', barHeight)
      .call(d3.drag()
        .on('drag', handleTaskDrag)
        .on('end', handleTaskDragEnd));
    
    // Render progress bars
    svg.selectAll('.progress-bar')
      .data(tasks)
      .join('rect')
      .attr('class', 'progress-bar')
      .attr('x', d => xScale(d.startDate))
      .attr('y', d => yScale(d.id))
      .attr('width', d => (xScale(d.finishDate) - xScale(d.startDate)) * d.percentComplete / 100)
      .attr('height', barHeight);
    
    // Render dependencies
    svg.selectAll('.dependency-line')
      .data(dependencies)
      .join('path')
      .attr('class', 'dependency-line')
      .attr('d', d => createDependencyPath(d));
    
  }, [tasks, dependencies, timeScale]);
  
  return <svg ref={svgRef} />;
};
```

### 6.2 Task List Component

```typescript
interface TaskListProps {
  tasks: Task[];
  columns: Column[];
  onTaskUpdate: (taskId: string, field: string, value: any) => void;
  onTaskIndent: (taskId: string) => void;
  onTaskOutdent: (taskId: string) => void;
}

const TaskList: React.FC<TaskListProps> = ({
  tasks,
  columns,
  onTaskUpdate,
  onTaskIndent,
  onTaskOutdent
}) => {
  const rowVirtualizer = useVirtualizer({
    count: tasks.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 30,
    overscan: 10,
  });
  
  return (
    <div ref={parentRef} className="task-list">
      {rowVirtualizer.getVirtualItems().map(virtualRow => {
        const task = tasks[virtualRow.index];
        return (
          <TaskRow
            key={task.id}
            task={task}
            columns={columns}
            onUpdate={onTaskUpdate}
            onIndent={onTaskIndent}
            onOutdent={onTaskOutdent}
          />
        );
      })}
    </div>
  );
};
```

### 6.3 Resource View Component

```typescript
interface ResourceViewProps {
  resources: Resource[];
  assignments: ResourceAssignment[];
  dateRange: [Date, Date];
}

const ResourceView: React.FC<ResourceViewProps> = ({
  resources,
  assignments,
  dateRange
}) => {
  const workloadData = useMemo(() => 
    calculateResourceWorkload(resources, assignments, dateRange),
    [resources, assignments, dateRange]
  );
  
  return (
    <div className="resource-view">
      {resources.map(resource => (
        <ResourceRow
          key={resource.id}
          resource={resource}
          workload={workloadData[resource.id]}
          overallocations={identifyOverallocations(resource, workloadData[resource.id])}
        />
      ))}
    </div>
  );
};
```

## 7. State Management

### 7.1 Project State Store

```typescript
interface ProjectState {
  currentProject: Project | null;
  projects: Project[];
  selectedTasks: string[];
  viewMode: ViewMode;
  timeScale: TimeScale;
  filters: FilterConfig;
  grouping: GroupConfig;
  
  // Actions
  loadProject: (projectId: string) => Promise<void>;
  updateTask: (taskId: string, updates: Partial<Task>) => void;
  addTask: (parentId: string | null, task: Partial<Task>) => void;
  deleteTask: (taskId: string) => void;
  addDependency: (dep: Dependency) => void;
  removeDependency: (predId: string, succId: string) => void;
  calculateSchedule: () => void;
  saveBaseline: (name: string) => void;
  levelResources: () => void;
  undo: () => void;
  redo: () => void;
}

enum ViewMode {
  Gantt,
  TaskList,
  ResourceView,
  Calendar,
  Dashboard,
}

enum TimeScale {
  Day,
  Week,
  Month,
  Quarter,
  Year,
}
```

## 8. Import/Export Architecture

### 8.1 Microsoft Project Import

```rust
struct MSProjectImporter {
    xml_parser: XmlParser,
}

impl MSProjectImporter {
    fn import(&self, path: &Path) -> Result<Project, ImportError> {
        let xml = self.xml_parser.parse_file(path)?;
        
        let mut project = Project::new();
        
        // Parse project properties
        project.name = self.extract_text(&xml, "//Project/Name")?;
        project.start_date = self.extract_date(&xml, "//Project/StartDate")?;
        
        // Parse calendars
        for cal_node in xml.select("//Calendar") {
            let calendar = self.parse_calendar(cal_node)?;
            project.add_calendar(calendar);
        }
        
        // Parse tasks
        for task_node in xml.select("//Task") {
            let task = self.parse_task(task_node)?;
            project.add_task(task);
        }
        
        // Parse resources
        for res_node in xml.select("//Resource") {
            let resource = self.parse_resource(res_node)?;
            project.add_resource(resource);
        }
        
        // Parse assignments
        for assign_node in xml.select("//Assignment") {
            let assignment = self.parse_assignment(assign_node)?;
            project.add_assignment(assignment);
        }
        
        Ok(project)
    }
}
```

### 8.2 Primavera P6 Import

```rust
struct PrimaveraImporter {
    xer_parser: XerParser,
}

impl PrimaveraImporter {
    fn import(&self, path: &Path) -> Result<Project, ImportError> {
        let xer_data = self.xer_parser.parse_file(path)?;
        
        let mut project = Project::new();
        
        // Parse PROJECT table
        for record in xer_data.get_table("PROJECT") {
            project.name = record.get("proj_short_name")?;
            project.start_date = record.get_date("plan_start_date")?;
        }
        
        // Parse CALENDAR table
        for record in xer_data.get_table("CALENDAR") {
            let calendar = self.parse_calendar_record(record)?;
            project.add_calendar(calendar);
        }
        
        // Parse TASK table
        for record in xer_data.get_table("TASK") {
            let task = self.parse_task_record(record)?;
            project.add_task(task);
        }
        
        // Parse TASKPRED table (dependencies)
        for record in xer_data.get_table("TASKPRED") {
            let dependency = self.parse_dependency_record(record)?;
            project.add_dependency(dependency);
        }
        
        Ok(project)
    }
}
```

## 9. Reporting Engine

### 9.1 Report Generation

```rust
struct ReportEngine {
    project: Project,
}

impl ReportEngine {
    fn generate_task_report(&self, config: ReportConfig) -> Report {
        let mut tasks: Vec<_> = self.project.tasks.values().collect();
        
        // Apply filters
        tasks.retain(|t| config.filter.matches(t));
        
        // Apply sorting
        tasks.sort_by(|a, b| config.sort.compare(a, b));
        
        // Apply grouping
        let groups = config.grouping.group_tasks(tasks);
        
        Report {
            title: config.title,
            groups,
            columns: config.columns,
        }
    }
    
    fn generate_resource_report(&self) -> ResourceReport {
        let mut data = Vec::new();
        
        for resource in self.project.resources.values() {
            let workload = self.calculate_workload(resource.id);
            let cost = self.calculate_resource_cost(resource.id);
            
            data.push(ResourceReportRow {
                name: resource.name.clone(),
                type_: resource.resource_type,
                total_work: workload,
                total_cost: cost,
                utilization: self.calculate_utilization(resource.id),
            });
        }
        
        ResourceReport { data }
    }
    
    fn generate_evm_report(&self, status_date: NaiveDate) -> EVMReport {
        let evm_engine = EVMEngine::new(&self.project);
        let metrics = evm_engine.calculate_metrics(status_date);
        
        EVMReport {
            status_date,
            metrics,
            variance_analysis: self.analyze_variances(&metrics),
            forecast: self.forecast_completion(&metrics),
        }
    }
}
```

## 10. Performance Optimization

### 10.1 Lazy Loading and Virtualization

- Use virtual scrolling for task lists (only render visible rows)
- Lazy load task details on demand
- Cache calculated values (critical path, float, costs)
- Use Web Workers for heavy calculations

### 10.2 Incremental Updates

```rust
impl SchedulingEngine {
    fn incremental_schedule_update(&mut self, changed_tasks: &[TaskId]) {
        // Mark affected tasks as dirty
        let mut dirty_tasks = HashSet::new();
        for task_id in changed_tasks {
            self.mark_descendants_dirty(*task_id, &mut dirty_tasks);
        }
        
        // Recalculate only dirty tasks
        for task_id in dirty_tasks {
            self.recalculate_task(task_id);
        }
    }
}
```

## 11. Testing Strategy

### 11.1 Unit Tests

- Scheduling algorithms (CPM, float calculation)
- Calendar calculations (working days, duration)
- Resource allocation and leveling
- EVM calculations
- Import/export parsers

### 11.2 Integration Tests

- End-to-end project creation and scheduling
- Dependency management with schedule updates
- Resource leveling with schedule changes
- Baseline comparison and variance
- Import/export round-trip

### 11.3 Performance Tests

- 10,000 task project scheduling time
- Gantt chart rendering with 1,000 visible tasks
- Resource allocation calculation for 100 resources
- Memory usage with large projects

## Summary

This design provides a comprehensive architecture for project planning and management features including:

- Robust data models for projects, tasks, resources, and calendars
- CPM-based scheduling engine with critical path analysis
- Resource management with allocation tracking and leveling
- Earned value management for performance measurement
- Interactive Gantt chart with D3.js
- Import/export support for MS Project and Primavera
- Comprehensive reporting and analytics
- Performance optimizations for large projects
- Integration with existing spreadsheet application

The design leverages Rust for performance-critical scheduling and calculation logic, while using React and D3.js for rich interactive visualizations.
