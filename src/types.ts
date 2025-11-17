export interface Hyperlink {
  link_type: {
    Url?: string;
    Email?: string;
    CellReference?: string;
    SheetReference?: string;
  };
  display_text?: string;
  tooltip?: string;
}

export interface CellData {
  row: number;
  col: number;
  value: string;
  formula?: string;
  is_formula: boolean;
  format?: CellFormat;
  hyperlink?: Hyperlink;
  sparkline?: Sparkline;
}

export interface SheetMetadata {
  id: string;
  name: string;
  row_count: number;
  col_count: number;
  hidden?: boolean;  // Whether the sheet is hidden
  tab_color?: string; // Optional color for the sheet tab
}

export interface CellPosition {
  row: number;
  col: number;
}

// Formatting types
export type NumberFormat =
  | { General: null }
  | { Number: { decimals: number; thousands_sep: boolean } }
  | { Currency: { symbol: string; decimals: number } }
  | { Percentage: { decimals: number } }
  | { Scientific: { decimals: number } }
  | { Custom: string };

export interface TextFormat {
  font_family?: string;
  font_size?: number;
  color?: string;
  bold: boolean;
  italic: boolean;
  underline: boolean;
}

export type HorizontalAlignment = "Left" | "Center" | "Right" | "Justify";
export type VerticalAlignment = "Top" | "Middle" | "Bottom";

export interface Alignment {
  horizontal: HorizontalAlignment;
  vertical: VerticalAlignment;
}

export type LineStyle = "Solid" | "Dashed" | "Dotted" | "Double";

export interface BorderStyle {
  width: number;
  color: string;
  style: LineStyle;
}

export interface Borders {
  top?: BorderStyle;
  right?: BorderStyle;
  bottom?: BorderStyle;
  left?: BorderStyle;
}

export interface CellFormat {
  number_format?: NumberFormat;
  date_format?: string;
  text_format?: TextFormat;
  alignment?: Alignment;
  borders?: Borders;
  background?: string;
  wrap_text: boolean;
}

export interface MergedRange {
  start_row: number;
  start_col: number;
  end_row: number;
  end_col: number;
}

// Page setup types
export interface PageSetup {
  orientation: PageOrientation;
  size: PageSize;
  margins: Margins;
  header: HeaderFooter;
  footer: HeaderFooter;
  print_area: string | null;
  scaling: number;
  fit_to_pages_tall: number | null;
  fit_to_pages_wide: number | null;
  repeat_rows: string | null;
  repeat_cols: string | null;
}

export type PageOrientation = "Portrait" | "Landscape";

export type PageSize = 
  | "A3" 
  | "A4" 
  | "A5" 
  | "Letter" 
  | "Legal" 
  | "Tabloid"
  | { Custom: { width: number; height: number } };

export interface Margins {
  top: number;
  bottom: number;
  left: number;
  right: number;
}

export interface HeaderFooter {
  left_section: string;
  center_section: string;
  right_section: string;
  font_size: number | null;
  is_bold: boolean;
}

// Pivot table types
export interface PivotTable {
  id: string;
  name: string;
  source_range: string;
  row_fields: PivotField[];
  column_fields: PivotField[];
  value_fields: ValueField[];
  filter_fields: PivotField[];
  row_count: number;
  col_count: number;
  calculated_data: string[][];
  position: [number, number];
}

export interface PivotField {
  name: string;
  field_type: PivotFieldType;
  grouping_options: GroupingOptions;
  show_totals: boolean;
  sort_order: SortOrder;
}

export type PivotFieldType = "Row" | "Column" | "Value" | "Filter";

export type SortOrder = "Ascending" | "Descending";

export interface ValueField {
  source_column: string;
  aggregation_type: AggregationType;
  display_name: string;
  number_format?: string;
  show_as?: ShowAsType;
}

export type AggregationType =
  | "Sum"
  | "Count"
  | "Average"
  | "Min"
  | "Max"
  | "StdDev"
  | "Var"
  | "CountNumbers"
  | "RunningTotal";

export type ShowAsType =
  | "Normal"
  | "PercentOfRow"
  | "PercentOfColumn"
  | "PercentOfTotal"
  | "DifferenceFrom"
  | "PercentDifferenceFrom";

export interface GroupingOptions {
  date_grouping?: DateGrouping;
  number_grouping?: NumberGrouping;
  custom_grouping?: CustomGrouping;
}

export interface DateGrouping {
  group_by: DateGroupBy;
  start_date?: string;
  end_date?: string;
}

export type DateGroupBy =
  | "Years"
  | "Quarters"
  | "Months"
  | "Days"
  | "Hours"
  | "Minutes"
  | "Seconds";

export interface NumberGrouping {
  start: number;
  end: number;
  interval: number;
}

export interface CustomGrouping {
  groups: CustomGroup[];
}

export interface CustomGroup {
  name: string;
  values: string[];
}

// Goal Seek types
export interface GoalSeekParams {
  target_cell_row: number;
  target_cell_col: number;
  target_value: number;
  changing_cell_row: number;
  changing_cell_col: number;
}

export interface GoalSeekResult {
  achieved_value: number;
  iterations: number;
  success: boolean;
  error?: string;
}

// Data Table types
export interface DataTableParams {
  result_cell_row: number;
  result_cell_col: number;
  input_cell_row: number;
  input_cell_col: number;
  input_values: number[];
  input_type: DataTableInputType;
}

export type DataTableInputType = "RowInput" | "ColumnInput" | {
  TwoVariable: {
    input_cell2_row: number;
    input_cell2_col: number;
    input_values2: number[];
  };
};

export interface DataTableResult {
  results: number[][]; // 2D results for 2-var tables, 1D for 1-var
  success: boolean;
  error?: string;
}

// Scenario Manager types
export interface ScenarioCell {
  row: number;
  col: number;
  value: string;
}

export interface Scenario {
  name: string;
  changing_cells: ScenarioCell[];
  comment?: string;
  hidden: boolean;
}

export interface ScenarioSummary {
  name: string;
  changing_cells: ScenarioCell[];
  results: ScenarioCell[]; // Results of interest
}

export interface ScenarioResult {
  success: boolean;
  message?: string;
  error?: string;
}

// Statistical Analysis Types
export interface DescriptiveStatistics {
  count: number;
  sum: number;
  mean: number;
  median: number;
  mode?: number;
  min: number;
  max: number;
  range: number;
  variance: number;
  std_dev: number;
  sample_values: number[];
}

export interface CorrelationResult {
  correlation_matrix: number[][]; 
  success: boolean;
  error?: string;
}

export interface CovarianceResult {
  covariance_matrix: number[][]; 
  success: boolean;
  error?: string;
}

export interface RegressionResult {
  slope: number;
  intercept: number;
  r_squared: number;
  standard_error: number;
  coefficients: number[];
  p_values: number[];
  success: boolean;
  error?: string;
}

// Conditional formatting types
export type ComparisonOperator =
  | "Equal"
  | "NotEqual"
  | "GreaterThan"
  | "LessThan"
  | "GreaterThanOrEqual"
  | "LessThanOrEqual"
  | "Between"
  | "NotBetween";

export type IconSetType =
  | "ThreeArrows"
  | "ThreeTrafficLights"
  | "FourArrows"
  | "FiveArrows"
  | "ThreeStars"
  | "FiveQuarters";

export type FormatRule =
  | {
      CellValue: {
        operator: ComparisonOperator;
        value: string;
        value2?: string;
      };
    }
  | { Formula: string }
  | {
      ColorScale: {
        min_color: string;
        mid_color?: string;
        max_color: string;
        min_value?: number;
        mid_value?: number;
        max_value?: number;
      };
    }
  | {
      DataBar: {
        color: string;
        show_value: boolean;
        min_value?: number;
        max_value?: number;
      };
    }
  | {
      IconSet: {
        icon_type: IconSetType;
        show_value: boolean;
        reverse_order: boolean;
      };
    };

export interface ConditionalFormat {
  range: string;
  rule: FormatRule;
  format?: CellFormat;
  priority: number;
  stop_if_true: boolean;
}

export interface ConditionalFormatResult {
  format?: CellFormat;
  color_scale_color?: string;
  data_bar_percentage?: number;
  icon_index?: number;
}

// Data validation types
export type ValidationRule =
  | { Number: { min?: number; max?: number } }
  | { TextLength: { min?: number; max?: number } }
  | { Date: { min?: string; max?: string } }
  | { List: { values: string[] } }
  | { Custom: { formula: string } };

export interface ValidationConfig {
  rule: ValidationRule;
  error_message?: string;
  input_message?: string;
  show_dropdown: boolean;
}

// Sorting types
export interface SortColumn {
  column_index: number;
  ascending: boolean;
  custom_order?: string[] | null;
}

export interface SortConfig {
  columns: SortColumn[];
}

// Filtering types
export type TextFilter =
  | { Contains: string }
  | { NotContains: string }
  | { BeginsWith: string }
  | { EndsWith: string }
  | { Equals: string }
  | { NotEquals: string };

export type NumberFilter =
  | { Equals: number }
  | { NotEquals: number }
  | { GreaterThan: number }
  | { LessThan: number }
  | { GreaterThanOrEqual: number }
  | { LessThanOrEqual: number }
  | { Between: [number, number] }
  | { Top10: number }
  | { Bottom10: number };

export type DateFilter =
  | { Before: string }
  | { After: string }
  | { Between: [string, string] }
  | { Equals: string }
  | "ThisMonth"
  | "LastMonth"
  | "ThisQuarter"
  | "LastQuarter"
  | "ThisYear"
  | "LastYear";

export type ColumnFilter =
  | { Text: TextFilter }
  | { Number: NumberFilter }
  | { Date: DateFilter }
  | { Custom: string }
  | { MultiSelect: string[] };

export interface FilterConfig {
  column_filters: Record<number, ColumnFilter>;
}

export interface AutoFilter {
  range: string;
  config: FilterConfig;
}

// Chart types
export type ChartType = "Column" | "Bar" | "Line" | "Pie" | "Scatter" | "Area" | "Donut";

export type LegendPosition = "Top" | "Bottom" | "Left" | "Right";

export interface LegendOptions {
  show: boolean;
  position: LegendPosition;
}

export interface ChartOptions {
  title?: string;
  x_axis_label?: string;
  y_axis_label?: string;
  legend?: LegendOptions;
  colors?: string[];
  stacked: boolean;
}

export interface ChartPosition {
  x: number;
  y: number;
}

export interface ChartSize {
  width: number;
  height: number;
}

export interface Chart {
  id: string;
  chart_type: ChartType;
  data_range: string;
  options: ChartOptions;
  position: ChartPosition;
  size: ChartSize;
}

export interface ChartDataset {
  label: string;
  data: number[];
}

export interface ChartData {
  labels: string[];
  datasets: ChartDataset[];
}

// Named range types
export type NamedRangeScope = "Workbook" | { Sheet: string };

export interface NamedRange {
  name: string;
  range: string;
  scope: NamedRangeScope;
}

// Clipboard types
export interface ClipboardData {
  sheet_id: string;
  start_row: number;
  start_col: number;
  end_row: number;
  end_col: number;
  cells: CellData[];
  is_cut: boolean;
}

export type PasteSpecialType = 
  | "All"
  | "Values"
  | "Formulas"
  | "Formats";

export type PasteOperation =
  | "None"
  | "Add"
  | "Subtract"
  | "Multiply"
  | "Divide";

export interface PasteOptions {
  paste_type: PasteSpecialType;
  operation: PasteOperation;
  transpose: boolean;
  skip_blanks: boolean;
}

// Comment types
export interface Comment {
  author: string;
  timestamp: string;
  content: string;
}

// Freeze panes types
export interface FreezePane {
  row: number;
  column: number;
}

// Sparkline types
export interface Sparkline {
  data_range: string;
  sparkline_type: "Line" | "Column" | "WinLoss";
  options: SparklineOptions;
}

export interface SparklineOptions {
  line_color: string;
  fill_color?: string;
  negative_color?: string;
  high_point_color?: string;
  low_point_color?: string;
  show_markers: boolean;
  axis_color?: string;
}

// Selection types
export interface CellRange {
  startRow: number;
  startCol: number;
  endRow: number;
  endCol: number;
}

export type CellSelection = 
  | { type: 'single'; cell: { row: number; col: number } }
  | { type: 'range'; range: CellRange }
  | { type: 'multi'; ranges: CellRange[] }
  | { type: 'row'; rows: number[] }
  | { type: 'column'; columns: number[] }
  | { type: 'all' };

export interface CellInfo {
  value: string;
  formula?: string;
  isFormula: boolean;
  format?: CellFormat;
  conditionalFormat?: ConditionalFormatResult;
  validation?: ValidationConfig;
  comment?: Comment;
  hyperlink?: Hyperlink;
  sparkline?: Sparkline;
  locked?: boolean;
}
