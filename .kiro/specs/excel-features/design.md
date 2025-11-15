		# Design Document: Excel-Inspired Spreadsheet Application

## 1. System Architecture Overview

### 1.1 High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Frontend (React + TypeScript)             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │  Grid View   │  │   Charts     │  │  Formatting  │      │
│  │  (Virtualized)│  │  (D3.js)     │  │   Toolbar    │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
│  ┌──────────────────────────────────────────────────┐      │
│  │         Formula Bar & Cell Editor                 │      │
│  └──────────────────────────────────────────────────┘      │
└─────────────────────────┬───────────────────────────────────┘
                          │ Tauri IPC
┌─────────────────────────▼───────────────────────────────────┐
│                  Backend (Rust + Tauri)                      │
│  ┌──────────────────────────────────────────────────┐      │
│  │            Formula Engine Core                    │      │
│  │  ┌────────────┐  ┌────────────┐  ┌────────────┐ │      │
│  │  │   Parser   │→ │    AST     │→ │ Evaluator  │ │      │
│  │  │  (pest)    │  │   Builder  │  │            │ │      │
│  │  └────────────┘  └────────────┘  └────────────┘ │      │
│  └──────────────────────────────────────────────────┘      │
│  ┌──────────────────────────────────────────────────┐      │
│  │         Dependency Graph Engine                   │      │
│  │  - Topological Sort  - Cycle Detection            │      │
│  └──────────────────────────────────────────────────┘      │
│  ┌──────────────────────────────────────────────────┐      │
│  │            Data Storage Layer                     │      │
│  │  - Sparse HashMap  - Cell Metadata                │      │
│  └──────────────────────────────────────────────────┘      │
│  ┌──────────────────────────────────────────────────┐      │
│  │         Function Library (200+ functions)         │      │
│  └──────────────────────────────────────────────────┘      │
└─────────────────────────────────────────────────────────────┘
```

### 1.2 Technology Stack

| Layer | Technology | Rationale |
|-------|-----------|-----------|
| Desktop Framework | Tauri | Native performance, small bundle size |
| Backend Language | Rust | Memory safety, performance, concurrency |
| Frontend Framework | React + TypeScript | Component reusability, type safety |
| Grid Virtualization | @tanstack/react-virtual | Efficient rendering of large datasets |
| Formula Parser | pest (Rust) | High-performance PEG parser |
| Charts | D3.js or Chart.js | Rich visualization capabilities |
| File I/O | calamine (Rust) | Excel file parsing |
| State Management | Zustand or Jotai | Lightweight, performant |

## 2. Formula Engine Architecture

### 2.1 Parser Implementation (Rust + pest)

The formula engine uses the pest parser generator to transform Excel-compatible formula strings into an abstract syntax tree (AST). The grammar recognises arithmetic, comparison, logical operators, function calls, cell references, ranges, and literals while preserving absolute (`$A$1`) and mixed references. During parsing the lexer tokenises the input, the parser applies the PEG grammar, and the AST builder produces strongly typed nodes that downstream components can evaluate.

```rust
// Grammar structure (pest)
formula = { "=" ~ expression }
expression = { term ~ (add_op ~ term)* }
term = { factor ~ (mul_op ~ factor)* }
factor = { function_call | cell_ref | range_ref | number | string | "(" ~ expression ~ ")" }
function_call = { function_name ~ "(" ~ arg_list? ~ ")" }
cell_ref = { "$"? ~ column ~ "$"? ~ row }
range_ref = { cell_ref ~ ":" ~ cell_ref }
```

Key components:
- **Lexer**: Tokenises operators, literals, and identifiers.
- **Parser**: Applies the PEG grammar to build the AST.
- **AST Nodes**: Represent expressions, unary/binary operations, function calls, and references.

### 2.2 Dependency Graph

The dependency graph tracks relationships between cells so that recalculation work is limited to the impacted portion of the sheet. When a formula is parsed, the engine records both the cells it depends on and the cells that depend on it. Graph maintenance includes adding and removing edges as formulas change, detecting cycles, and maintaining a cached topological order to drive evaluation.

```rust
struct DependencyGraph {
    // Cell -> Cells it depends on
    dependencies: HashMap<CellId, HashSet<CellId>>,
    // Cell -> Cells that depend on it
    dependents: HashMap<CellId, HashSet<CellId>>,
    // Cached topological order
    topo_order: Vec<CellId>,
}
```

Operations:
- Add dependency edges when formulas reference other cells.
- Remove edges when formulas are cleared or edited.
- Detect cycles using DFS before accepting changes.
- Recompute topological order with Kahn’s algorithm when the graph changes.

### 2.3 Evaluator

The evaluator walks the AST, resolves cell and range references through the data store, and executes registered functions. Evaluation short-circuits when it encounters errors, and it honours Excel semantics for type coercion and blank cells. Function evaluation is delegated to the function registry so the engine remains extensible.

```rust
enum CellValue {
    Number(f64),
    String(String),
    Boolean(bool),
    Error(FormulaError),
    Empty,
}

impl Evaluator {
    fn evaluate(&self, ast: &AstNode, context: &EvalContext) -> CellValue;
    fn evaluate_function(&self, name: &str, args: &[CellValue]) -> CellValue;
    fn resolve_cell_ref(&self, cell_ref: &CellRef) -> CellValue;
    fn resolve_range(&self, range: &RangeRef) -> Vec<CellValue>;
}
```

### 2.4 Recalculation Strategy

The engine supports automatic, manual, and on-demand recalculation modes. Dirty flag propagation marks downstream dependents when a cell changes, incremental recalculation processes only flagged cells, and batch updates coalesce multiple edits before recomputing. Together these strategies keep large workbooks responsive while preserving consistency.

## 3. Data Storage Layer

### 3.1 Cell Storage

Sparse matrix implementation using HashMap for memory efficiency:

```rust
struct CellStore {
    cells: HashMap<CellId, Cell>,
    metadata: HashMap<CellId, CellMetadata>,
}

struct Cell {
    value: CellValue,
    formula: Option<String>,
    ast: Option<AstNode>,
}

struct CellMetadata {
    format: CellFormat,
    style: CellStyle,
    validation: Option<ValidationRule>,
    comment: Option<Comment>,
}
```

### 3.2 Sheet Structure

```rust
struct Sheet {
    id: SheetId,
    name: String,
    cells: CellStore,
    row_heights: HashMap<usize, f64>,
    column_widths: HashMap<usize, f64>,
    hidden_rows: HashSet<usize>,
    hidden_columns: HashSet<usize>,
    freeze_panes: Option<FreezePane>,
    protection: Option<SheetProtection>,
}
```

### 3.3 Workbook Structure

```rust
struct Workbook {
    sheets: Vec<Sheet>,
    active_sheet: usize,
    named_ranges: HashMap<String, NamedRange>,
    styles: StyleRegistry,
    undo_stack: Vec<Action>,
    redo_stack: Vec<Action>,
}
```

## 4. Function Library Architecture

### 4.1 Function Registry

```rust
type FunctionImpl = fn(&[CellValue]) -> Result<CellValue, FormulaError>;

struct FunctionRegistry {
    functions: HashMap<String, FunctionMetadata>,
}

struct FunctionMetadata {
    name: String,
    category: FunctionCategory,
    min_args: usize,
    max_args: Option<usize>,
    implementation: FunctionImpl,
}
```

### 4.2 Function Categories

Functions organized by category:
- Math: SUM, AVERAGE, MIN, MAX, ROUND, ABS, SQRT, POWER, etc.
- Statistical: MEDIAN, MODE, STDEV, VAR, PERCENTILE, QUARTILE, etc.
- Text: LEFT, RIGHT, MID, LEN, UPPER, LOWER, CONCATENATE, etc.
- Date/Time: DATE, TODAY, NOW, YEAR, MONTH, DAY, DATEDIF, etc.
- Lookup: VLOOKUP, HLOOKUP, INDEX, MATCH, XLOOKUP, etc.
- Logical: IF, AND, OR, NOT, IFERROR, SUMIF, COUNTIF, etc.
- Financial: PV, FV, NPV, PMT, IRR, RATE, etc.
- Database: DSUM, DAVERAGE, DCOUNT, DMAX, DMIN, DGET, etc.

### 4.3 Function Implementation Pattern

```rust
fn sum(args: &[CellValue]) -> Result<CellValue, FormulaError> {
    let mut total = 0.0;
    for arg in args {
        match arg {
            CellValue::Number(n) => total += n,
            CellValue::Error(e) => return Ok(CellValue::Error(e.clone())),
            _ => {} // Ignore non-numeric values
        }
    }
    Ok(CellValue::Number(total))
}
```

## 5. Frontend Architecture

### 5.1 Component Structure

```
App
├── Toolbar
│   ├── FileMenu
│   ├── FormatToolbar
│   └── FunctionBar
├── FormulaBar
├── Grid (Virtualized)
│   ├── ColumnHeaders
│   ├── RowHeaders
│   └── CellRenderer
├── SheetTabs
└── StatusBar
```

### 5.2 State Management

Using Zustand for global state:

```typescript
interface SpreadsheetState {
  workbook: Workbook;
  activeSheet: number;
  selectedCells: CellSelection;
  clipboard: ClipboardData;
  undoStack: Action[];
  redoStack: Action[];

  // Actions
  updateCell: (cellId: CellId, value: string) => void;
  setActiveSheet: (index: number) => void;
  selectCells: (selection: CellSelection) => void;
  undo: () => void;
  redo: () => void;
}
```

### 5.3 Grid Virtualization

Using @tanstack/react-virtual for efficient rendering:

```typescript
const Grid = () => {
  const rowVirtualizer = useVirtualizer({
    count: 1000000,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 25,
    overscan: 5,
  });

  const columnVirtualizer = useVirtualizer({
    horizontal: true,
    count: 16384,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 100,
    overscan: 3,
  });

  // Render only visible cells
};
```

### 5.4 Tauri IPC Commands

```rust
#[tauri::command]
fn evaluate_formula(formula: String, sheet_id: String) -> Result<CellValue, String>;

#[tauri::command]
fn update_cell(sheet_id: String, cell_id: String, value: String) -> Result<(), String>;

#[tauri::command]
fn get_cell_value(sheet_id: String, cell_id: String) -> Result<CellValue, String>;

#[tauri::command]
fn import_excel(path: String) -> Result<Workbook, String>;

#[tauri::command]
fn export_excel(workbook: Workbook, path: String) -> Result<(), String>;
```

## 6. Formatting System

### 6.1 Cell Format Structure

```rust
struct CellFormat {
    number_format: NumberFormat,
    date_format: Option<String>,
    text_format: TextFormat,
    alignment: Alignment,
    borders: Borders,
    background: Option<Color>,
}

enum NumberFormat {
    General,
    Number { decimals: u8, thousands_sep: bool },
    Currency { symbol: String, decimals: u8 },
    Percentage { decimals: u8 },
    Scientific { decimals: u8 },
    Custom(String),
}
```

### 6.2 Conditional Formatting

```rust
struct ConditionalFormat {
    rule: FormatRule,
    format: CellFormat,
    priority: u32,
    stop_if_true: bool,
}

enum FormatRule {
    CellValue { operator: ComparisonOp, value: CellValue },
    Formula(String),
    ColorScale { min: Color, mid: Option<Color>, max: Color },
    DataBar { color: Color, show_value: bool },
    IconSet { icons: IconSetType },
}
```

## 7. Charts and Visualization

### 7.1 Chart Architecture

```typescript
interface Chart {
  id: string;
  type: ChartType;
  dataRange: Range;
  options: ChartOptions;
  position: { x: number; y: number };
  size: { width: number; height: number };
}

enum ChartType {
  Column, Bar, Line, Pie, Scatter, Area, Donut
}

interface ChartOptions {
  title?: string;
  xAxisLabel?: string;
  yAxisLabel?: string;
  legend?: LegendOptions;
  colors?: string[];
  stacked?: boolean;
}
```

### 7.2 Chart Rendering

Using Chart.js or D3.js:
- Data binding: Link chart to cell ranges
- Auto-update: Recalculate chart when source data changes
- Customization: Colors, labels, legends, axes
- Export: Save charts as images

### 7.3 Sparklines

```rust
struct Sparkline {
    data_range: RangeRef,
    sparkline_type: SparklineType,
    options: SparklineOptions,
}

enum SparklineType {
    Line,
    Column,
    WinLoss,
}
```

## 8. Data Validation

### 8.1 Validation Rules

```rust
enum ValidationRule {
    Number { min: Option<f64>, max: Option<f64> },
    TextLength { min: Option<usize>, max: Option<usize> },
    Date { min: Option<Date>, max: Option<Date> },
    List { values: Vec<String> },
    Custom { formula: String },
}

struct ValidationConfig {
    rule: ValidationRule,
    error_message: Option<String>,
    input_message: Option<String>,
    show_dropdown: bool,
}
```

## 9. Sorting and Filtering

### 9.1 Sort Implementation

```rust
struct SortConfig {
    columns: Vec<SortColumn>,
}

struct SortColumn {
    column_index: usize,
    ascending: bool,
    custom_order: Option<Vec<String>>,
}

fn sort_range(range: &Range, config: &SortConfig) -> Vec<Row>;
```

### 9.2 Filter Implementation

```rust
struct FilterConfig {
    column_filters: HashMap<usize, ColumnFilter>,
}

enum ColumnFilter {
    Text(TextFilter),
    Number(NumberFilter),
    Date(DateFilter),
    Custom(String), // Formula
}

struct AutoFilter {
    range: Range,
    config: FilterConfig,
    hidden_rows: HashSet<usize>,
}
```

## 10. Pivot Tables

### 10.1 Pivot Table Structure

```rust
struct PivotTable {
    source_range: Range,
    row_fields: Vec<PivotField>,
    column_fields: Vec<PivotField>,
    value_fields: Vec<ValueField>,
    filter_fields: Vec<FilterField>,
}

struct ValueField {
    source_column: usize,
    aggregation: AggregationType,
    name: String,
}

enum AggregationType {
    Sum, Count, Average, Min, Max, StdDev, Var
}
```

## 11. Import/Export

### 11.1 Excel Import/Export

Using calamine crate for reading Excel files:

```rust
fn import_xlsx(path: &Path) -> Result<Workbook, Error> {
    let mut workbook = open_workbook(path)?;
    // Parse sheets, cells, formulas, formatting
}

fn export_xlsx(workbook: &Workbook, path: &Path) -> Result<(), Error> {
    // Use rust_xlsxwriter or similar
    // Write sheets, cells, formulas, formatting
}
```

### 11.2 CSV Import/Export

```rust
fn import_csv(path: &Path, delimiter: char) -> Result<Sheet, Error>;
fn export_csv(sheet: &Sheet, path: &Path, delimiter: char) -> Result<(), Error>;
```

## 12. Undo/Redo System

### 12.1 Action Pattern

```rust
trait Action {
    fn execute(&self, workbook: &mut Workbook) -> Result<(), Error>;
    fn undo(&self, workbook: &mut Workbook) -> Result<(), Error>;
}

struct UpdateCellAction {
    cell_id: CellId,
    old_value: CellValue,
    new_value: CellValue,
}

struct UndoManager {
    undo_stack: Vec<Box<dyn Action>>,
    redo_stack: Vec<Box<dyn Action>>,
    max_history: usize,
}
```

## 13. Performance Optimization

### 13.1 Calculation Optimization

- Lazy evaluation: Calculate only when needed
- Memoization: Cache function results
- Parallel calculation: Use rayon for independent cells
- Incremental updates: Only recalculate affected cells

### 13.2 Rendering Optimization

- Virtualization: Render only visible cells
- Canvas rendering: Use canvas for large grids
- Debouncing: Batch UI updates
- Web Workers: Offload calculations

### 13.3 Memory Optimization

- Sparse storage: Only store non-empty cells
- String interning: Deduplicate repeated strings
- Lazy loading: Load sheets on demand
- Compression: Compress stored data

## 14. Error Handling

### 14.1 Formula Errors

```rust
enum FormulaError {
    DivByZero,      // #DIV/0!
    ValueError,     // #VALUE!
    RefError,       // #REF!
    NameError,      // #NAME?
    NumError,       // #NUM!
    NAError,        // #N/A
    CircularRef,    // #CIRC!
    SpillError,     // #SPILL!
}
```

### 14.2 Error Propagation

Errors propagate through formulas:
- If any argument is an error, function returns that error
- IFERROR and IFNA can catch and handle errors
- Error cells display error indicator in UI

## 15. Testing Strategy

### 15.1 Unit Tests

- Formula parser: Test grammar rules
- Evaluator: Test function implementations
- Dependency graph: Test cycle detection, topological sort
- Storage: Test CRUD operations

### 15.2 Integration Tests

- End-to-end formula evaluation
- Import/export round-trip
- Undo/redo operations
- Multi-sheet references

### 15.3 Performance Tests

- Large dataset handling (1M rows)
- Complex formula chains
- Recalculation performance
- Memory usage profiling

## 16. Accessibility

### 16.1 Keyboard Navigation

- Arrow keys: Cell navigation
- Tab/Shift+Tab: Horizontal navigation
- Enter/Shift+Enter: Vertical navigation
- Ctrl+Arrow: Jump to boundaries
- F2: Edit mode
- Escape: Cancel edit

### 16.2 Screen Reader Support

- ARIA labels for cells
- Announce cell values and formulas
- Announce selection changes
- Announce calculation status

### 16.3 Visual Accessibility

- High contrast themes
- Customizable font sizes
- Focus indicators
- Color-blind friendly palettes

## 17. Security Considerations

### 17.1 Sheet Protection

```rust
struct SheetProtection {
    password_hash: Option<String>,
    allowed_operations: HashSet<Operation>,
}

enum Operation {
    SelectLockedCells,
    SelectUnlockedCells,
    FormatCells,
    InsertRows,
    DeleteRows,
    Sort,
    Filter,
}
```

### 17.2 Formula Security

- Sandbox formula execution
- Prevent infinite loops
- Limit recursion depth
- Validate external references

## 18. Extensibility

### 18.1 Plugin System

```rust
trait Plugin {
    fn name(&self) -> &str;
    fn register_functions(&self, registry: &mut FunctionRegistry);
    fn register_commands(&self, app: &mut App);
}
```

### 18.2 Custom Functions

```rust
// User-defined functions
fn register_udf(name: String, implementation: FunctionImpl);
```

## Summary
    acolumn: us source_   Field {
Valuet 

struc
}ilterField>,: Vec<Flter_fields    fi
lueField>, Vec<Vaelds:  value_fi
  d>,ielVec<PivotFmn_fields: lu
    cootField>,ds: Vec<Piv  row_fiel
  e,nge: Rangrace_ sourTable {
   vott Piust
struc`rure

``ct Stru Pivot Table# 10.1bles

##t Taivo
## 10. P``

`>,
}zeHashSet<usiden_rows: 
    hidlterConfig,nfig: Fi,
    co: Range{
    rangeoFilter t Aut

strucFormula
}g), // om(Strin    Custr),
lteDateFiDate(er),
    Filter(Number   NumbtFilter),
 ext(Tex
    Tter {lumnFil

enum Coer>,
}umnFiltColMap<usize, ters: Hashmn_fil{
    colunfig erCoiltst
struct F
```run
entatioplemr Im.2 Filte``

### 9ow>;
` -> Vec<Rfig): &SortConge, configrange: &Rant_range(

fn sor
}ng>>,rition<Vec<Stom_order: Opst    cu: bool,
   ascending,
 size: ucolumn_index  lumn {
  ruct SortCon>,
}

st<SortColumolumns: Vec
    config {uct SortC
str
```rustation
lementmp I.1 Sort 9##ing

#d Filter an Sorting`

## 9.``,
}
booldropdown:    show_<String>,
 onge: Optimessa  input_String>,
   Option<ge:error_messanRule,
    tioe: Valida{
    rulnfig tionCotruct Valida
}

s: String },{ formulastom  Cu },
   String> Vec<ues:st { val   Li },
 Option<Date>e>, max: tion<Dat: Opin    Date { m,
<usize> }ion>, max: Opton<usize Opti min:th {ng    TextLe
},ion<f64> , max: Opton<f64>n: Optier { mi{
    NumbnRule iodatValirust
enum ``n Rules

`io 8.1 Validattion

### Data Valida## 8.

ss,
}
```inLoumn,
    W ColLine,
      pe {
 parklineTy}

enum S,
ptionslineOSparkions: optype,
    : SparklineTrkline_typef,
    spaRe Rangeata_range:ine {
    dklSparstruct ust
nes

```rparkli 7.3 S
###mages
ts as ive char Export: Sas, axes
-ndlabels, lege Colors, ion:- Customizat
ngeschace data urwhen solate chart calcuupdate: Re
- Auto-anges cell r to: Link charta binding- DatD3.js:
hart.js or 

Using C RenderingChart### 7.2 
```

ean;
}ked?: bool
  stacring[];rs?: stns;
  coloegendOptio Llegend?:string;
  l?: xisLabe  yAng;
el?: stri
  xAxisLab string;le?: {
  titptionsrface ChartO

inte}ea, Donut
r, ArtteScane, Pie,  LiBar,umn, 
  Col {Type Chartenum
}

};: number  heightmber;h: nudt{ wize: si };
  mber nuy:: number; osition: { xions;
  pOptart Chons:tie;
  opangtaRange: R da;
 ChartType
  type: string;
  id:  Chart {ce
interfapt``typescri
`tecture
Archi1 Chart 7.on

### alizatid Visu an Charts 7.}
```

##pe },
nSetTy icons: IcoconSet {    Ibool },
_value: owr: Color, sh{ coloDataBar   
   },max: ColorColor>, ion<d: Optn: Color, mi miColorScale {   ,
 mula(String)   For},
 ellValue Op, value: CarisonComp: ratorue { ope  CellVal
  tRule {
enum Forma: bool,
}
_if_truetopu32,
    sy:     prioritmat,
 CellFormat:  fortRule,
  e: Forma rulmat {
   nditionalForstruct Co


```rustFormattingl iona.2 Condit
### 6

}
```om(String),,
    Custmals: u8 }ific { decint
    Scies: u8 },ecimal{ de ag Percent,
   cimals: u8 } String, de { symbol:   Currencyool },
 p: bhousands_seu8, tecimals:  dumber { Nal,
    Generat {
   mberForm

enum Nuolor>,
} Option<Cound:gr
    backers,s: Bordorderment,
    bignt: Al    alignmenextFormat,
at: Trmxt_fo   te
 n<String>,at: Optioform    date_Format,
Number_format:  number {
   ellFormatt
struct C

```ruscture Format Stru.1 Cellm

### 6ing Syste Formatt6.

## g>;
```rinesult<(), St R) ->ring Stok, path:Workbokbook: wort_excel(porexommand]
fn auri::c#[t

ring>;, Stult<Workbook> Restring) -cel(path: Sn import_exand]
fauri::commng>;

#[ttrialue, Slt<CellVg) -> Resuid: Strining, cell_heet_id: Strell_value(s
fn get_c:command]i:

#[taur, String>;sult<()> Reing) -Strg, value: Strin_id: lltring, ce Seet_id:l(shn update_celommand]
furi::c

#[ta>;ing StrValue,<Cell> Result) -ng Striet_id:ing, shea: Strformula(rmulaluate_fo evand]
fn:comm
#[tauri:rust```mands

ComPC uri I### 5.4 Ta};
```

le cells
nly visib Render o
  
  // });rscan: 3,
 ove
    > 100, =teSize: ()   estimant,
 f.curre=> parentRent: () crollEleme,
    getSt: 16384 coun    true,
orizontal:  h  lizer({
irtuauseVlizer = irtuat columnVons
  
  c);: 5,
  }  overscan  
5, 2) =>mateSize: (
    estiurrent,Ref.carent: () => prollElement
    getSc0000,  count: 100izer({
  ual useVirtrtualizer =rowVi const ) => {
  = (
const Gridypescript
```tdering:
icient renor effirtual feact-vtanstack/r
Using @ation
id VirtualizGr

### 5.3 }
```d;
voi => edo: () void;
  r=>o: ()   und void;
ection) =>ellSion: Cellect: (selectCellssevoid;
  umber) =>  n (index:heet:  setActiveS
void;> g) =e: strinId, valucellId: CellteCell: (ions
  upda  
  // Actction[];
ack: AredoSt  ction[];
ndoStack: Aa;
  uipboardDatrd: Cl;
  clipboaonellSelectiedCells: Cselect   number;
Sheet:k;
  activeWorkbook:  workboo
 e {sheetStatface Spreadterpt
in``typescri state:

`or global Zustand f
Usingt
nagementate Ma## 5.2 S
```

#sBartubs
└── StaSheetTaderer
├── ── CellReners
│   └├── RowHeadaders
│   nHe├── Columized)
│   Virtual
├── Grid (rmulaBarr
├── FoBaunctionr
│   └── FlbaormatToo│   ├── FFileMenu

│   ├── oolbar
App
├── T
```re
 StructunentCompo## 5.1 re

#itecturontend Arch

## 5. F``)
}
`tal)umber(toalue::N Ok(CellV  
 }   }
    
     eric valuese non-numIgnor {} //      _ =>,
       .clone()))Error(ellValue::(Ce=> return Okrror(e) ellValue::E      C      al += n,
> tot(n) =::NumberuellVal   Ce         arg {
ch     mat  n args {
     for arg i 0.0;
 t total =et mu {
    lor>rrue, FormulaEt<CellVale]) -> Resullu: &[CellVa(argsst
fn sum``ru
`on Pattern
ntatimplemection I3 Func.

### 4., et DGETAX, DMIN, DME, DCOUNT,AVERAG DSUM, Dbase:Data etc.
- TE,IRR, RAV, PMT, , FV, NPnancial: PV- Fi
F, etc.MIF, COUNTIERROR, SU OR, NOT, IFAND,l: IF, ca Logi
-LOOKUP, etc. X MATCH,P, INDEX,LOOKUVLOOKUP, Hookup: c.
- L DATEDIF, etY,MONTH, DANOW, YEAR, ODAY, E, T/Time: DATDateetc.
- ENATE, CONCATPER, LOWER, UP, LEN, ID, MHTLEFT, RIG.
- Text: UARTILE, etcLE, QR, PERCENTIEV, VA, STDODEN, Mal: MEDIAtic.
- StatisR, etcOWE SQRT, P, ABS,, MAX, ROUNDMINVERAGE, ath: SUM, A
- My:egor catrganized by
Functions o
tegoriesion Ca4.2 Funct``

### nImpl,
}
` Functiomentation:    implee>,
tion<usizrgs: Op   max_ae,
  usizin_args:gory,
    mCatectionegory: Fun    cat: String,
{
    nameionMetadata ncttruct Fu
}

sata>,etadFunctionMap<String, ions: HashM    funct{
ry ionRegistuct FuncttrError>;

sormulaCellValue, F -> Result<lue])fn(&[CellVaionImpl =  Functpetyt
us

```rstrygiion Re# 4.1 Functe

##tecturrchirary An Libnctio
## 4. Fu
}
```
Action>,tack: Vec<
    redo_sec<Action>,ndo_stack: Vtry,
    ueRegiss: Styl  styleange>,
  medRng, NashMap<Stris: Had_range   name
 eet: usize,ctive_sh   aheet>,
 heets: Vec<S
    sbook {struct Workrust
ure

```tructk S3.3 Workboo

### >,
}
```tProtectionn<Sheeion: Optio
    protectne>,eezePa<Fr Optiones:freeze_pan   ,
 ize>hSet<usns: Hasen_colum
    hiddet<usize>, HashSidden_rows:64>,
    hize, f: HashMap<uswidths column_64>,
   <usize, fMap Hashrow_heights:   llStore,
 ls: Cecel   
 me: String,,
    na SheetIdd: {
    i Sheetust
struct```rure

truct 3.2 Sheet S###```


t>,
}<Commen: Optionmment,
    coRule>lidationon<Va: Optiidational
    v CellStyle, style:
   Format,ellrmat: C  fo  
llMetadata {ruct Ce

sttNode>,
}<As ast: Option   ,
<String>la: Option,
    formu: CellValue value {
   ct Celltru
s>,
}
CellMetadataCellId, shMap<ta: Haada metell>,
   lId, Celp<CashMa  cells: Hore {
  ellStt Ct
struc`rus
``fficiency:
mory eor mep fsing HashMamentation urix imple matrsege

SpaoraCell St.1 
### 3ge Layer
rata Sto## 3. Da
alculation
re recanges befo multiple chroupdates: Gupch cells
- Batirty ulate d Only recalcalculation:remental rec- Inc as dirty
 cellsk affectedn: Maratio flag propagon:
- Dirtytimizatid

Opequesteis re en cell valuly whte oncula Calmand:3. On-delation
recalcu triggers ual: UserManchange
2. on any immediately late : Recalcu1. Automatics:
odeion mecalculat
Three rgy
tion Strateulacalc## 2.4 Re

#;
}
```e><CellValueRef) -> Vece: &Rang rangange(&self,lve_r
    fn reso CellValue;f) -> &CellReef:cell_rself, _cell_ref(&resolve  fn ;
  CellValuelue]) -> lVas: &[Cel, argstrelf, name: &_function(&ste fn evalualue;
   llVa -> CevalContext) &Entext: cotNode,As ast: &elf,(&ste evalua
    fnvaluator {l E
}

imp Empty,r),
   (FormulaErro   Erroran(bool),
 ole    Bong),
 String(Stri4),
   mber(f6  Nulue {
  ellVat
enum C`russults.

``rees  and computes the ASTersavor trevaluat

The atorlu2.3 Evaer

### ion ordr calculatrithm foahn's algort: Kcal sogiTopolotection
- cycle deFS-based cles: Dcyct - Detehanged
deleted or cmula is hen forcy: Wdependenl
- Remove her cels anot reference formulacy: Whend dependenions:
- Ad
Operat
```
>,
}Id<Celler: Vec_ordtopo    l order
ologicaed topch
    // Cat<CellId>>,hSe<CellId, Has HashMappendents:
    de itt depend on> Cells tha/ Cell -
    />,et<CellId>ashS HhMap<CellId,dencies: Haspende
    ends ons it depCell -> Cellh {
    // pendencyGrapt
struct De

```rusalculation.nt recle efficienablls to ecetween onships bes relatiracky graph t dependench

TheGrapendency ## 2.2 Dep

#iteralRef, LRef, Rangeall, CellctionCyOp, Fun, UnarnaryOpsion, Bi ExpresNodes:
- AST ntursive desceusing rec AST uildsser: Bls
- Parteralis, reference, ionsators, functto operes input in TokenizLexer:s:
- onent
Key comp
ef }
``` ~ cell_r ":"ef ~cell_re_ref = { w }
rang"$"? ~ ro~ column  { "$"? ~ f =l_recel")" }
t? ~ ~ arg_lis(" ~ "ction_name funll = { function_ca")" }
ession ~ "(" ~ expr string | mber |nge_ref | nul_ref | rall | celcaction_funr = { toacor)* }
fp ~ fact ~ (mul_o { factorerm =m)* }
ter(add_op ~ t{ term ~ n = essio}
exprn sio=" ~ expres = { "ormula (pest)
fucturerammar str`rust
// G
``T).
Tree (ASx ntabstract Sy an Ags intomula strint for to conver PEG parsers pest usearser pThe formula
T
he formula parser uses pest PEG parser to convert formula strings into an Abstract Syntax Tree (AST).

```rust
// Grammar structure (pest)
formula = { "=" ~ expression }
expression = { term ~ (add_op ~ term)* }
term = { factor ~ (mul_op ~ factor)* }
factor = { function_call | cell_ref | range_ref | number | string | "(" ~ expression ~ ")" }
function_call = { function_name ~ "(" ~ arg_list? ~ ")" }
cell_ref = { "$"? ~ column ~ "$"? ~ row }
range_ref = { cell_ref ~ ":" ~ cell_ref }
```

Key components:
- Lexer: Tokenizes input into operators, functions, references, literals
- Parser: Builds AST using recursive descent
- AST Nodes: Expression, BinaryOp, UnaryOp, FunctionCall, CellRef, RangeRef, Literal

### 2.2 Dependency Graph

The dependency graph tracks relationships between cells to enable efficient recalculation.

```rust
struct DependencyGraph {
    // Cell -> Cells it depends on
    dependencies: HashMap<CellId, HashSet<CellId>>,
    // Cell -> Cells that depend on it
    dependents: HashMap<CellId, HashSet<CellId>>,
    // Cached topological order
    topo_order: Vec<CellId>,
}
```

Operations:
- Add dependency: When formula references another cell
- Remove dependency: When formula is deleted or changed
- Detect cycles: DFS-based cycle detection
- Topological sort: Kahn's algorithm for calculation order

### 2.3 Evaluator

The evaluator traverses the AST and computes results.

```rust
enum CellValue {
    Number(f64),
    String(String),
    Boolean(bool),
    Error(FormulaError),
    Empty,
}

impl Evaluator {
    fn evaluate(&self, ast: &AstNode, context: &EvalContext) -> CellValue;
    fn evaluate_function(&self, name: &str, args: &[CellValue]) -> CellValue;
    fn resolve_cell_ref(&self, cell_ref: &CellRef) -> CellValue;
    fn resolve_range(&self, range: &RangeRef) -> Vec<CellValue>;
}
```

### 2.4 Recalculation Strategy

Three recalculation modes:
1. Automatic: Recalculate immediately on any change
2. Manual: User triggers recalculation
3. On-demand: Calculate only when cell value is requested

Optimization:
- Dirty flag propagation: Mark affected cells as dirty
- Incremental recalculation: Only recalculate dirty cells
- Batch updates: Group multiple changes before recalculation

## 3. Data Storage Layer

### 3.1 Cell Storage

Sparse matrix implementation using HashMap for memory efficiency:

```rust
struct CellStore {
    cells: HashMap<CellId, Cell>,
    metadata: HashMap<CellId, CellMetadata>,
}

struct Cell {
    value: CellValue,
    formula: Option<String>,
    ast: Option<AstNode>,
}

struct CellMetadata {
    format: CellFormat,
    style: CellStyle,
    validation: Option<ValidationRule>,
    comment: Option<Comment>,
}
```

### 3.2 Sheet Structure

```rust
struct Sheet {
    id: SheetId,
    name: String,
    cells: CellStore,
    row_heights: HashMap<usize, f64>,
    column_widths: HashMap<usize, f64>,
    hidden_rows: HashSet<usize>,
    hidden_columns: HashSet<usize>,
    freeze_panes: Option<FreezePane>,
    protection: Option<SheetProtection>,
}
```

### 3.3 Workbook Structure

```rust
struct Workbook {
    sheets: Vec<Sheet>,
    active_sheet: usize,
    named_ranges: HashMap<String, NamedRange>,
    styles: StyleRegistry,
    undo_stack: Vec<Action>,
    redo_stack: Vec<Action>,
}
```

## 4. Function Library Architecture

### 4.1 Function Registry

```rust
type FunctionImpl = fn(&[CellValue]) -> Result<CellValue, FormulaError>;

struct FunctionRegistry {
    functions: HashMap<String, FunctionMetadata>,
}

struct FunctionMetadata {
    name: String,
    category: FunctionCategory,
    min_args: usize,
    max_args: Option<usize>,
    implementation: FunctionImpl,
}
```

### 4.2 Function Categories

Functions organized by category:
- Math: SUM, AVERAGE, MIN, MAX, ROUND, ABS, SQRT, POWER, etc.
- Statistical: MEDIAN, MODE, STDEV, VAR, PERCENTILE, QUARTILE, etc.
- Text: LEFT, RIGHT, MID, LEN, UPPER, LOWER, CONCATENATE, etc.
- Date/Time: DATE, TODAY, NOW, YEAR, MONTH, DAY, DATEDIF, etc.
- Lookup: VLOOKUP, HLOOKUP, INDEX, MATCH, XLOOKUP, etc.
- Logical: IF, AND, OR, NOT, IFERROR, SUMIF, COUNTIF, etc.
- Financial: PV, FV, NPV, PMT, IRR, RATE, etc.
- Database: DSUM, DAVERAGE, DCOUNT, DMAX, DMIN, DGET, etc.

### 4.3 Function Implementation Pattern

```rust
fn sum(args: &[CellValue]) -> Result<CellValue, FormulaError> {
    let mut total = 0.0;
    for arg in args {
        match arg {
            CellValue::Number(n) => total += n,
            CellValue::Error(e) => return Ok(CellValue::Error(e.clone())),
            _ => {} // Ignore non-numeric values
        }
    }
    Ok(CellValue::Number(total))
}
```

## 5. Frontend Architecture

### 5.1 Component Structure

```
App
├── Toolbar
│   ├── FileMenu
│   ├── FormatToolbar
│   └── FunctionBar
├── FormulaBar
├── Grid (Virtualized)
│   ├── ColumnHeaders
│   ├── RowHeaders
│   └── CellRenderer
├── SheetTabs
└── StatusBar
```

### 5.2 State Management

Using Zustand for global state:

```typescript
interface SpreadsheetState {
  workbook: Workbook;
  activeSheet: number;
  selectedCells: CellSelection;
  clipboard: ClipboardData;
  undoStack: Action[];
  redoStack: Action[];
  
  // Actions
  updateCell: (cellId: CellId, value: string) => void;
  setActiveSheet: (index: number) => void;
  selectCells: (selection: CellSelection) => void;
  undo: () => void;
  redo: () => void;
}
```

### 5.3 Grid Virtualization

Using @tanstack/react-virtual for efficient rendering:

```typescript
const Grid = () => {
  const rowVirtualizer = useVirtualizer({
    count: 1000000,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 25,
    overscan: 5,
  });
  
  const columnVirtualizer = useVirtualizer({
    horizontal: true,
    count: 16384,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 100,
    overscan: 3,
  });
  
  // Render only visible cells
};
```

### 5.4 Tauri IPC Commands

```rust
#[tauri::command]
fn evaluate_formula(formula: String, sheet_id: String) -> Result<CellValue, String>;

#[tauri::command]
fn update_cell(sheet_id: String, cell_id: String, value: String) -> Result<(), String>;

#[tauri::command]
fn get_cell_value(sheet_id: String, cell_id: String) -> Result<CellValue, String>;

#[tauri::command]
fn import_excel(path: String) -> Result<Workbook, String>;

#[tauri::command]
fn export_excel(workbook: Workbook, path: String) -> Result<(), String>;
```

## 6. Formatting System

### 6.1 Cell Format Structure

```rust
struct CellFormat {
    number_format: NumberFormat,
    date_format: Option<String>,
    text_format: TextFormat,
    alignment: Alignment,
    borders: Borders,
    background: Option<Color>,
}

enum NumberFormat {
    General,
    Number { decimals: u8, thousands_sep: bool },
    Currency { symbol: String, decimals: u8 },
    Percentage { decimals: u8 },
    Scientific { decimals: u8 },
    Custom(String),
}
```

### 6.2 Conditional Formatting

```rust
struct ConditionalFormat {
    rule: FormatRule,
    format: CellFormat,
    priority: u32,
    stop_if_true: bool,
}

enum FormatRule {
    CellValue { operator: ComparisonOp, value: CellValue },
    Formula(String),
    ColorScale { min: Color, mid: Option<Color>, max: Color },
    DataBar { color: Color, show_value: bool },
    IconSet { icons: IconSetType },
}
```

## 7. Charts and Visualization

### 7.1 Chart Architecture

```typescript
interface Chart {
  id: string;
  type: ChartType;
  dataRange: Range;
  options: ChartOptions;
  position: { x: number; y: number };
  size: { width: number; height: number };
}

enum ChartType {
  Column, Bar, Line, Pie, Scatter, Area, Donut
}

interface ChartOptions {
  title?: string;
  xAxisLabel?: string;
  yAxisLabel?: string;
  legend?: LegendOptions;
  colors?: string[];
  stacked?: boolean;
}
```

### 7.2 Chart Rendering

Using Chart.js or D3.js:
- Data binding: Link chart to cell ranges
- Auto-update: Recalculate chart when source data changes
- Customization: Colors, labels, legends, axes
- Export: Save charts as images

### 7.3 Sparklines

```rust
struct Sparkline {
    data_range: RangeRef,
    sparkline_type: SparklineType,
    options: SparklineOptions,
}

enum SparklineType {
    Line,
    Column,
    WinLoss,
}
```

## 8. Data Validation

### 8.1 Validation Rules

```rust
enum ValidationRule {
    Number { min: Option<f64>, max: Option<f64> },
    TextLength { min: Option<usize>, max: Option<usize> },
    Date { min: Option<Date>, max: Option<Date> },
    List { values: Vec<String> },
    Custom { formula: String },
}

struct ValidationConfig {
    rule: ValidationRule,
    error_message: Option<String>,
    input_message: Option<String>,
    show_dropdown: bool,
}
```

## 9. Sorting and Filtering

### 9.1 Sort Implementation

```rust
struct SortConfig {
    columns: Vec<SortColumn>,
}

struct SortColumn {
    column_index: usize,
    ascending: bool,
    custom_order: Option<Vec<String>>,
}

fn sort_range(range: &Range, config: &SortConfig) -> Vec<Row>;
```

### 9.2 Filter Implementation

```rust
struct FilterConfig {
    column_filters: HashMap<usize, ColumnFilter>,
}

enum ColumnFilter {
    Text(TextFilter),
    Number(NumberFilter),
    Date(DateFilter),
    Custom(String), // Formula
}

struct AutoFilter {
    range: Range,
    config: FilterConfig,
    hidden_rows: HashSet<usize>,
}
```

## 10. Pivot Tables

### 10.1 Pivot Table Structure

```rust
struct PivotTable {
    source_range: Range,
    row_fields: Vec<PivotField>,
    column_fields: Vec<PivotField>,
    value_fields: Vec<ValueField>,
    filter_fields: Vec<FilterField>,
}

struct ValueField {
    source_column: usize,
    aggregation: AggregationType,
    name: String,
}

enum AggregationType {
    Sum, Count, Average, Min, Max, StdDev, Var
}
```

## 11. Import/Export

### 11.1 Excel Import/Export

Using calamine crate for reading Excel files:

```rust
fn import_xlsx(path: &Path) -> Result<Workbook, Error> {
    let mut workbook = open_workbook(path)?;
    // Parse sheets, cells, formulas, formatting
}

fn export_xlsx(workbook: &Workbook, path: &Path) -> Result<(), Error> {
    // Use rust_xlsxwriter or similar
    // Write sheets, cells, formulas, formatting
}
```

### 11.2 CSV Import/Export

```rust
fn import_csv(path: &Path, delimiter: char) -> Result<Sheet, Error>;
fn export_csv(sheet: &Sheet, path: &Path, delimiter: char) -> Result<(), Error>;
```

## 12. Undo/Redo System

### 12.1 Action Pattern

```rust
trait Action {
    fn execute(&self, workbook: &mut Workbook) -> Result<(), Error>;
    fn undo(&self, workbook: &mut Workbook) -> Result<(), Error>;
}

struct UpdateCellAction {
    cell_id: CellId,
    old_value: CellValue,
    new_value: CellValue,
}

struct UndoManager {
    undo_stack: Vec<Box<dyn Action>>,
    redo_stack: Vec<Box<dyn Action>>,
    max_history: usize,
}
```

## 13. Performance Optimization

### 13.1 Calculation Optimization

- Lazy evaluation: Calculate only when needed
- Memoization: Cache function results
- Parallel calculation: Use rayon for independent cells
- Incremental updates: Only recalculate affected cells

### 13.2 Rendering Optimization

- Virtualization: Render only visible cells
- Canvas rendering: Use canvas for large grids
- Debouncing: Batch UI updates
- Web Workers: Offload calculations

### 13.3 Memory Optimization

- Sparse storage: Only store non-empty cells
- String interning: Deduplicate repeated strings
- Lazy loading: Load sheets on demand
- Compression: Compress stored data

## 14. Error Handling

### 14.1 Formula Errors

```rust
enum FormulaError {
    DivByZero,      // #DIV/0!
    ValueError,     // #VALUE!
    RefError,       // #REF!
    NameError,      // #NAME?
    NumError,       // #NUM!
    NAError,        // #N/A
    CircularRef,    // #CIRC!
    SpillError,     // #SPILL!
}
```

### 14.2 Error Propagation

Errors propagate through formulas:
- If any argument is an error, function returns that error
- IFERROR and IFNA can catch and handle errors
- Error cells display error indicator in UI

## 15. Testing Strategy

### 15.1 Unit Tests

- Formula parser: Test grammar rules
- Evaluator: Test function implementations
- Dependency graph: Test cycle detection, topological sort
- Storage: Test CRUD operations

### 15.2 Integration Tests

- End-to-end formula evaluation
- Import/export round-trip
- Undo/redo operations
- Multi-sheet references

### 15.3 Performance Tests

- Large dataset handling (1M rows)
- Complex formula chains
- Recalculation performance
- Memory usage profiling

## 16. Accessibility

### 16.1 Keyboard Navigation

- Arrow keys: Cell navigation
- Tab/Shift+Tab: Horizontal navigation
- Enter/Shift+Enter: Vertical navigation
- Ctrl+Arrow: Jump to boundaries
- F2: Edit mode
- Escape: Cancel edit

### 16.2 Screen Reader Support

- ARIA labels for cells
- Announce cell values and formulas
- Announce selection changes
- Announce calculation status

### 16.3 Visual Accessibility

- High contrast themes
- Customizable font sizes
- Focus indicators
- Color-blind friendly palettes

## 17. Security Considerations

### 17.1 Sheet Protection

```rust
struct SheetProtection {
    password_hash: Option<String>,
    allowed_operations: HashSet<Operation>,
}

enum Operation {
    SelectLockedCells,
    SelectUnlockedCells,
    FormatCells,
    InsertRows,
    DeleteRows,
    Sort,
    Filter,
}
```

### 17.2 Formula Security

- Sandbox formula execution
- Prevent infinite loops
- Limit recursion depth
- Validate external references

## 18. Extensibility

### 18.1 Plugin System

```rust
trait Plugin {
    fn name(&self) -> &str;
    fn register_functions(&self, registry: &mut FunctionRegistry);
    fn register_commands(&self, app: &mut App);
}
```

### 18.2 Custom Functions

```rust
// User-defined functions
fn register_udf(name: String, implementation: FunctionImpl);
```

## Summary

This design provides a comprehensive architecture for building an Excel-inspired spreadsheet application with:

- High-performance formula engine using Rust and pest parser
- Efficient data storage with sparse matrix implementation
- Smart dependency tracking and recalculation
- Rich function library with 200+ Excel-compatible functions
- Modern React frontend with virtualized grid rendering
- Full formatting, charting, and visualization capabilities
- Import/export support for Excel and CSV formats
- Robust undo/redo system
- Performance optimizations for large datasets
- Accessibility compliance
- Extensible plugin architecture

The design leverages Tauri for native performance while maintaining a modern web-based UI, providing the best of both worlds.
