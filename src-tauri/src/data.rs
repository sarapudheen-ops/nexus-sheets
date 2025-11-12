#![allow(dead_code)]
use crate::formula::dependency::DependencyGraph;
use crate::formula::evaluator::ExprNode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

use std::collections::BTreeMap;

// Using BTreeMap instead of HashMap for better memory density and iteration order
pub type CellMap = BTreeMap<(usize, usize), Cell>;

// Cell formatting structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellFormat {
    pub number_format: Option<NumberFormat>,
    pub date_format: Option<String>,
    pub text_format: Option<TextFormat>,
    pub alignment: Option<Alignment>,
    pub borders: Option<Borders>,
    pub background: Option<String>, // Color as hex string
    pub wrap_text: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NumberFormat {
    General,
    Number { decimals: u8, thousands_sep: bool },
    Currency { symbol: String, decimals: u8 },
    Percentage { decimals: u8 },
    Scientific { decimals: u8 },
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextFormat {
    pub font_family: Option<String>,
    pub font_size: Option<u8>,
    pub color: Option<String>, // Color as hex string
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alignment {
    pub horizontal: HorizontalAlignment,
    pub vertical: VerticalAlignment,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HorizontalAlignment {
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VerticalAlignment {
    Top,
    Middle,
    Bottom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Borders {
    pub top: Option<BorderStyle>,
    pub right: Option<BorderStyle>,
    pub bottom: Option<BorderStyle>,
    pub left: Option<BorderStyle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BorderStyle {
    pub width: u8,
    pub color: String, // Color as hex string
    pub style: LineStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LineStyle {
    Solid,
    Dashed,
    Dotted,
    Double,
}

// Data validation structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationRule {
    Number {
        min: Option<f64>,
        max: Option<f64>,
    },
    TextLength {
        min: Option<usize>,
        max: Option<usize>,
    },
    Date {
        min: Option<String>,
        max: Option<String>,
    }, // ISO date strings
    List {
        values: Vec<String>,
    },
    Custom {
        formula: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationConfig {
    pub rule: ValidationRule,
    pub error_message: Option<String>,
    pub input_message: Option<String>,
    pub show_dropdown: bool,
}

// Cell comment structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub author: String,
    pub timestamp: String, // ISO timestamp
    pub content: String,
}

// Hyperlink type enum
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HyperlinkType {
    Url(String),            // Web URL
    Email(String),          // Email address
    CellReference(String),  // Cell reference like "Sheet2!A1"
    SheetReference(String), // Sheet reference like "Sheet2"
}

// Hyperlink structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hyperlink {
    pub link_type: HyperlinkType,
    pub display_text: Option<String>,
    pub tooltip: Option<String>,
}

// Enhanced hyperlink structures for UI with styling
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperlinkWithStyling {
    pub url: String,               // Actual URL to navigate to
    pub display_text: String,      // Text to display in the cell
    pub tooltip: String,           // Tooltip text when hovering
    pub styling: HyperlinkStyling, // Styling information
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyperlinkStyling {
    pub color: String,    // Link color (e.g., "#0000FF" for blue)
    pub underline: bool,  // Whether the link is underlined
    pub is_visited: bool, // Whether the link has been visited
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellHyperlinkLocation {
    pub row: usize,
    pub col: usize,
    pub url: String,
    pub display_text: String,
}

// Sparkline structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SparklineType {
    Line,
    Column,
    WinLoss,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SparklineOptions {
    pub line_color: String,
    pub fill_color: Option<String>,
    pub negative_color: Option<String>,
    pub high_point_color: Option<String>,
    pub low_point_color: Option<String>,
    pub show_markers: bool,
    pub axis_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sparkline {
    pub data_range: String,
    pub sparkline_type: SparklineType,
    pub options: SparklineOptions,
}

// Cell metadata structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellMetadata {
    pub format: Option<CellFormat>,
    pub style: Option<CellStyle>,
    pub validation: Option<ValidationConfig>,
    pub comment: Option<Comment>,
    pub hyperlink: Option<Hyperlink>,
    pub sparkline: Option<Sparkline>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellStyle {
    pub locked: bool,
    pub hidden: bool,
}

impl Default for CellStyle {
    fn default() -> Self {
        CellStyle {
            locked: false, // By default, cells are unlocked
            hidden: false,
        }
    }
}

impl Default for CellMetadata {
    fn default() -> Self {
        CellMetadata {
            format: None,
            style: Some(CellStyle::default()), // Default style with locked=false
            validation: None,
            comment: None,
            hyperlink: None,
            sparkline: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cell {
    /// The raw input value (formula string if starts with =, or plain value)
    pub raw_value: String,
    /// The computed/displayed value
    pub display_value: String,
    /// Parsed AST if this is a formula
    #[serde(skip)]
    #[allow(dead_code)]
    pub ast: Option<ExprNode>,
    /// Whether this cell contains a formula
    pub is_formula: bool,
    /// Cell metadata (formatting, validation, comments, etc.)
    pub metadata: CellMetadata,
}

impl Cell {
    pub fn new_value(value: String) -> Self {
        Cell {
            display_value: value.clone(),
            raw_value: value,
            ast: None,
            is_formula: false,
            metadata: CellMetadata::default(),
        }
    }

    pub fn new_formula(formula: String, ast: ExprNode, computed_value: String) -> Self {
        Cell {
            raw_value: formula,
            display_value: computed_value,
            ast: Some(ast),
            is_formula: true,
            metadata: CellMetadata::default(),
        }
    }
}

// Freeze panes structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FreezePane {
    pub row: usize,
    pub column: usize,
}

// Merged cell range structure
#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq, Hash)]
pub struct MergedRange {
    pub start_row: usize,
    pub start_col: usize,
    pub end_row: usize,
    pub end_col: usize,
}

// Page setup structures for printing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageSetup {
    pub orientation: PageOrientation,
    pub size: PageSize,
    pub margins: Margins,
    pub header: HeaderFooter,
    pub footer: HeaderFooter,
    pub print_area: Option<String>,     // Range like "A1:D10"
    pub scaling: f64,                   // Scaling factor (1.0 = 100%)
    pub fit_to_pages_tall: Option<u32>, // Fit to pages (none = automatic)
    pub fit_to_pages_wide: Option<u32>, // Fit to pages (none = automatic)
    pub repeat_rows: Option<String>,    // Rows to repeat on each page (e.g., "$1:$1")
    pub repeat_cols: Option<String>,    // Columns to repeat on each page (e.g., "$A:$A")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PageOrientation {
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PageSize {
    A3,
    A4,
    A5,
    Letter,
    Legal,
    Tabloid,
    Custom { width: f64, height: f64 }, // dimensions in inches
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Margins {
    pub top: f64,    // inches
    pub bottom: f64, // inches
    pub left: f64,   // inches
    pub right: f64,  // inches
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderFooter {
    pub left_section: String,   // Content for left section
    pub center_section: String, // Content for center section
    pub right_section: String,  // Content for right section
    pub font_size: Option<u8>,  // Font size for header/footer text
    pub is_bold: bool,          // Whether header/footer text is bold
}

impl Default for PageSetup {
    fn default() -> Self {
        PageSetup {
            orientation: PageOrientation::Portrait,
            size: PageSize::A4,
            margins: Margins {
                top: 0.75,    // inches
                bottom: 0.75, // inches
                left: 0.7,    // inches
                right: 0.7,   // inches
            },
            header: HeaderFooter {
                left_section: "".to_string(),
                center_section: "&[Tab]".to_string(), // Current sheet name
                right_section: "&[Page] of &[Pages]".to_string(), // Page numbers
                font_size: None,
                is_bold: false,
            },
            footer: HeaderFooter {
                left_section: "".to_string(),
                center_section: "".to_string(),
                right_section: "".to_string(),
                font_size: None,
                is_bold: false,
            },
            print_area: None,
            scaling: 1.0,            // 100% scaling
            fit_to_pages_tall: None, // Automatic
            fit_to_pages_wide: None, // Automatic
            repeat_rows: None,
            repeat_cols: None,
        }
    }
}

// Goal Seek structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalSeekParams {
    pub target_cell_row: usize,
    pub target_cell_col: usize,
    pub target_value: f64,
    pub changing_cell_row: usize,
    pub changing_cell_col: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalSeekResult {
    pub achieved_value: f64,
    pub iterations: u32,
    pub success: bool,
    pub error: Option<String>,
}

// Data Table structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataTableParams {
    pub result_cell_row: usize,
    pub result_cell_col: usize,
    pub input_cell_row: usize,
    pub input_cell_col: usize,
    pub input_values: Vec<f64>,
    pub input_type: DataTableInputType, // Row input or column input
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DataTableInputType {
    RowInput,
    ColumnInput,
    TwoVariable {
        input_cell2_row: usize,
        input_cell2_col: usize,
        input_values2: Vec<f64>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataTableResult {
    pub results: Vec<Vec<f64>>, // 2D results for 2-var tables, 1D for 1-var
    pub success: bool,
    pub error: Option<String>,
}

// Scenario Manager structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub name: String,
    pub changing_cells: Vec<ScenarioCell>,
    pub comment: Option<String>,
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioCell {
    pub row: usize,
    pub col: usize,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioSummary {
    pub name: String,
    pub changing_cells: Vec<ScenarioCell>,
    pub results: Vec<ScenarioCell>, // Results of interest
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioResult {
    pub success: bool,
    pub message: Option<String>,
    pub error: Option<String>,
}

// Statistical Analysis Structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DescriptiveStatistics {
    pub count: usize,
    pub sum: f64,
    pub mean: f64,
    pub median: f64,
    pub mode: Option<f64>,
    pub min: f64,
    pub max: f64,
    pub range: f64,
    pub variance: f64,
    pub std_dev: f64,
    pub sample_values: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationResult {
    pub correlation_matrix: Vec<Vec<f64>>, // 2D matrix representing correlations
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CovarianceResult {
    pub covariance_matrix: Vec<Vec<f64>>, // 2D matrix representing covariances
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegressionResult {
    pub slope: f64,
    pub intercept: f64,
    pub r_squared: f64,
    pub standard_error: f64,
    pub coefficients: Vec<f64>, // For multiple regression
    pub p_values: Vec<f64>,     // For significance testing
    pub success: bool,
    pub error: Option<String>,
}

// Conditional formatting structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComparisonOperator {
    Equal,
    NotEqual,
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,
    Between,
    NotBetween,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IconSetType {
    ThreeArrows,
    ThreeTrafficLights,
    FourArrows,
    FiveArrows,
    ThreeStars,
    FiveQuarters,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FormatRule {
    /// Cell value comparison (e.g., greater than 100)
    CellValue {
        operator: ComparisonOperator,
        value: String,          // Can be a number, text, or cell reference
        value2: Option<String>, // For Between/NotBetween operators
    },
    /// Formula-based rule (e.g., =MOD(ROW(),2)=0 for alternating rows)
    Formula(String),
    /// Color scale with 2 or 3 colors
    ColorScale {
        min_color: String,         // Hex color
        mid_color: Option<String>, // Optional middle color for 3-color scale
        max_color: String,         // Hex color
        min_value: Option<f64>,    // Optional min value, otherwise uses data min
        mid_value: Option<f64>,    // Optional mid value
        max_value: Option<f64>,    // Optional max value, otherwise uses data max
    },
    /// Data bar within cells
    DataBar {
        color: String,    // Hex color
        show_value: bool, // Whether to show the cell value alongside the bar
        min_value: Option<f64>,
        max_value: Option<f64>,
    },
    /// Icon set (arrows, traffic lights, etc.)
    IconSet {
        icon_type: IconSetType,
        show_value: bool,    // Whether to show the cell value alongside the icon
        reverse_order: bool, // Reverse the icon order
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConditionalFormat {
    /// The range this conditional format applies to (e.g., "A1:B10")
    pub range: String,
    /// The formatting rule
    pub rule: FormatRule,
    /// The format to apply when the rule matches (for CellValue and Formula rules)
    pub format: Option<CellFormat>,
    /// Priority (lower number = higher priority)
    pub priority: u32,
    /// Stop evaluating further rules if this one matches
    pub stop_if_true: bool,
}

// Sheet protection structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetProtection {
    pub password_hash: Option<String>,
    pub allowed_operations: std::collections::HashSet<Operation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq, Hash)]
pub enum Operation {
    SelectLockedCells,
    SelectUnlockedCells,
    FormatCells,
    FormatColumns,
    FormatRows,
    InsertColumns,
    InsertRows,
    InsertHyperlinks,
    DeleteColumns,
    DeleteRows,
    Sort,
    Filter,
    UseAutoFilter,
    UsePivotTables,
    EditObjects,
    EditScenarios,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sheet {
    pub id: String,
    pub name: String,
    pub cells: CellMap,
    pub row_count: usize,
    pub col_count: usize,
    pub row_heights: HashMap<usize, f64>,
    pub column_widths: HashMap<usize, f64>,
    pub hidden_rows: std::collections::HashSet<usize>,
    pub hidden_columns: std::collections::HashSet<usize>,
    pub freeze_panes: Option<FreezePane>,
    pub protection: Option<SheetProtection>,
    pub merged_ranges: Vec<MergedRange>,
    pub conditional_formats: Vec<ConditionalFormat>,
    pub auto_filter: Option<AutoFilter>,
    pub filtered_rows: std::collections::HashSet<usize>,
    pub charts: Vec<Chart>,
    pub tab_color: Option<String>, // Hex color string for the sheet tab
    pub page_setup: PageSetup,
    pub loaded: bool,              // Track if sheet data is fully loaded in memory
    pub file_path: Option<String>, // Path to the sheet's data file when not loaded
    pub pivot_tables: Vec<PivotTable>, // Pivot tables on this sheet
    pub spill_ranges: std::collections::HashMap<(usize, usize), SpillRange>, // Track spill ranges (key is the source cell)
}

// Result of evaluating a conditional format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConditionalFormatResult {
    pub format: Option<CellFormat>,
    pub color_scale_color: Option<String>,
    pub data_bar_percentage: Option<f64>,
    pub icon_index: Option<usize>,
}

impl Sheet {
    pub fn new(id: String, name: String) -> Self {
        Sheet {
            id,
            name,
            cells: CellMap::new(), // Changed to use CellMap type alias
            row_count: 1000,
            col_count: 26,
            row_heights: HashMap::new(),
            column_widths: HashMap::new(),
            hidden_rows: std::collections::HashSet::new(),
            hidden_columns: std::collections::HashSet::new(),
            freeze_panes: None,
            protection: None,
            merged_ranges: Vec::new(),
            conditional_formats: Vec::new(),
            auto_filter: None,
            filtered_rows: std::collections::HashSet::new(),
            charts: Vec::new(),
            tab_color: None,
            page_setup: PageSetup::default(),
            loaded: true,             // Initially loaded when created
            file_path: None,          // No file path until saved
            pivot_tables: Vec::new(), // Initialize empty pivot tables
            spill_ranges: std::collections::HashMap::new(), // Initialize empty spill ranges
        }
    }

    /// Validate cell input against validation rules
    pub fn validate_cell_input(&self, row: usize, col: usize, value: &str) -> Result<(), String> {
        // Get the cell's validation config
        let validation = match self.get_cell(row, col) {
            Some(cell) => match &cell.metadata.validation {
                Some(v) => v,
                None => return Ok(()), // No validation rules
            },
            None => return Ok(()), // Cell doesn't exist, no validation
        };

        // Validate based on the rule type
        match &validation.rule {
            ValidationRule::Number { min, max } => {
                let num = value.parse::<f64>().map_err(|_| {
                    validation
                        .error_message
                        .clone()
                        .unwrap_or_else(|| "Value must be a number".to_string())
                })?;

                if let Some(min_val) = min {
                    if num < *min_val {
                        return Err(validation
                            .error_message
                            .clone()
                            .unwrap_or_else(|| format!("Value must be at least {}", min_val)));
                    }
                }

                if let Some(max_val) = max {
                    if num > *max_val {
                        return Err(validation
                            .error_message
                            .clone()
                            .unwrap_or_else(|| format!("Value must be at most {}", max_val)));
                    }
                }

                Ok(())
            }
            ValidationRule::TextLength { min, max } => {
                let len = value.len();

                if let Some(min_len) = min {
                    if len < *min_len {
                        return Err(validation.error_message.clone().unwrap_or_else(|| {
                            format!("Text must be at least {} characters", min_len)
                        }));
                    }
                }

                if let Some(max_len) = max {
                    if len > *max_len {
                        return Err(validation.error_message.clone().unwrap_or_else(|| {
                            format!("Text must be at most {} characters", max_len)
                        }));
                    }
                }

                Ok(())
            }
            ValidationRule::Date { min, max } => {
                // Simple date validation - check if value is a valid ISO date string
                // In a real implementation, you'd use a proper date parsing library
                if value.is_empty() {
                    return Err(validation
                        .error_message
                        .clone()
                        .unwrap_or_else(|| "Value must be a valid date".to_string()));
                }

                // Basic format check (YYYY-MM-DD)
                let parts: Vec<&str> = value.split('-').collect();
                if parts.len() != 3 {
                    return Err(validation
                        .error_message
                        .clone()
                        .unwrap_or_else(|| "Date must be in YYYY-MM-DD format".to_string()));
                }

                // Check if parts are valid numbers
                let _year = parts[0].parse::<i32>().map_err(|_| {
                    validation
                        .error_message
                        .clone()
                        .unwrap_or_else(|| "Invalid year".to_string())
                })?;
                let _month = parts[1].parse::<u32>().map_err(|_| {
                    validation
                        .error_message
                        .clone()
                        .unwrap_or_else(|| "Invalid month".to_string())
                })?;
                let _day = parts[2].parse::<u32>().map_err(|_| {
                    validation
                        .error_message
                        .clone()
                        .unwrap_or_else(|| "Invalid day".to_string())
                })?;

                // Check range if specified
                if let Some(min_date) = min {
                    if value < min_date.as_str() {
                        return Err(validation
                            .error_message
                            .clone()
                            .unwrap_or_else(|| format!("Date must be on or after {}", min_date)));
                    }
                }

                if let Some(max_date) = max {
                    if value > max_date.as_str() {
                        return Err(validation
                            .error_message
                            .clone()
                            .unwrap_or_else(|| format!("Date must be on or before {}", max_date)));
                    }
                }

                Ok(())
            }
            ValidationRule::List { values } => {
                if !values.contains(&value.to_string()) {
                    return Err(validation
                        .error_message
                        .clone()
                        .unwrap_or_else(|| "Value must be from the list".to_string()));
                }
                Ok(())
            }
            ValidationRule::Custom { formula: _ } => {
                // TODO: Integrate with formula engine to evaluate custom validation formula
                // For now, accept all values
                Ok(())
            }
        }
    }

    pub fn get_cell(&self, row: usize, col: usize) -> Option<&Cell> {
        self.cells.get(&(row, col))
    }

    pub fn set_cell(&mut self, row: usize, col: usize, cell: Cell) {
        if cell.raw_value.is_empty() {
            self.cells.remove(&(row, col));
        } else {
            self.cells.insert((row, col), cell);
        }
    }

    pub fn get_cell_display_value(&self, row: usize, col: usize) -> String {
        self.cells
            .get(&(row, col))
            .map(|cell| cell.display_value.clone())
            .unwrap_or_default()
    }

    pub fn get_cell_raw_value(&self, row: usize, col: usize) -> String {
        self.cells
            .get(&(row, col))
            .map(|cell| cell.raw_value.clone())
            .unwrap_or_default()
    }

    /// Evaluate conditional formats for a specific cell
    pub fn evaluate_conditional_formats(
        &self,
        row: usize,
        col: usize,
    ) -> Option<ConditionalFormatResult> {
        // Get the cell value
        let cell_value = self.get_cell_display_value(row, col);

        // Sort conditional formats by priority (lower number = higher priority)
        let mut sorted_formats = self.conditional_formats.clone();
        sorted_formats.sort_by_key(|cf| cf.priority);

        // Evaluate each conditional format
        for cf in sorted_formats {
            // Check if this cell is in the range
            if !self.is_cell_in_range(row, col, &cf.range) {
                continue;
            }

            // Evaluate the rule
            let result = self.evaluate_format_rule(&cf.rule, row, col, &cell_value);

            if let Some(result) = result {
                // If stop_if_true is set and rule matched, stop evaluating
                if cf.stop_if_true {
                    return Some(result);
                }

                // For CellValue and Formula rules, return the format
                if result.format.is_some() {
                    return Some(result);
                }

                // For ColorScale, DataBar, IconSet, return the computed result
                if result.color_scale_color.is_some()
                    || result.data_bar_percentage.is_some()
                    || result.icon_index.is_some()
                {
                    return Some(result);
                }
            }
        }

        None
    }

    /// Check if a cell is within a range string (e.g., "A1:B10")
    pub fn is_cell_in_range(&self, row: usize, col: usize, range_str: &str) -> bool {
        // Parse range string (simplified - assumes format like "A1:B10")
        if let Some((start, end)) = range_str.split_once(':') {
            if let (Some((start_col, start_row)), Some((end_col, end_row))) =
                (Self::parse_cell_ref(start), Self::parse_cell_ref(end))
            {
                return row >= start_row && row <= end_row && col >= start_col && col <= end_col;
            }
        }
        false
    }

    /// Evaluate a specific format rule
    fn evaluate_format_rule(
        &self,
        rule: &FormatRule,
        row: usize,
        col: usize,
        cell_value: &str,
    ) -> Option<ConditionalFormatResult> {
        match rule {
            FormatRule::CellValue {
                operator,
                value,
                value2,
            } => self.evaluate_cell_value_rule(operator, value, value2.as_deref(), cell_value),
            FormatRule::Formula(formula) => self.evaluate_formula_rule(formula, row, col),
            FormatRule::ColorScale {
                min_color,
                mid_color,
                max_color,
                min_value,
                mid_value,
                max_value,
            } => self.evaluate_color_scale(
                row,
                col,
                min_color,
                mid_color.as_deref(),
                max_color,
                *min_value,
                *mid_value,
                *max_value,
            ),
            FormatRule::DataBar {
                color,
                show_value,
                min_value,
                max_value,
            } => self.evaluate_data_bar(row, col, color, *show_value, *min_value, *max_value),
            FormatRule::IconSet {
                icon_type,
                show_value,
                reverse_order,
            } => self.evaluate_icon_set(row, col, icon_type, *show_value, *reverse_order),
        }
    }

    /// Evaluate cell value comparison rule
    fn evaluate_cell_value_rule(
        &self,
        operator: &ComparisonOperator,
        value: &str,
        value2: Option<&str>,
        cell_value: &str,
    ) -> Option<ConditionalFormatResult> {
        // Try to parse as numbers
        let cell_num = cell_value.parse::<f64>().ok();
        let compare_num = value.parse::<f64>().ok();

        let matches = match operator {
            ComparisonOperator::Equal => {
                if let (Some(a), Some(b)) = (cell_num, compare_num) {
                    (a - b).abs() < f64::EPSILON
                } else {
                    cell_value == value
                }
            }
            ComparisonOperator::NotEqual => {
                if let (Some(a), Some(b)) = (cell_num, compare_num) {
                    (a - b).abs() >= f64::EPSILON
                } else {
                    cell_value != value
                }
            }
            ComparisonOperator::GreaterThan => {
                if let (Some(a), Some(b)) = (cell_num, compare_num) {
                    a > b
                } else {
                    cell_value > value
                }
            }
            ComparisonOperator::LessThan => {
                if let (Some(a), Some(b)) = (cell_num, compare_num) {
                    a < b
                } else {
                    cell_value < value
                }
            }
            ComparisonOperator::GreaterThanOrEqual => {
                if let (Some(a), Some(b)) = (cell_num, compare_num) {
                    a >= b
                } else {
                    cell_value >= value
                }
            }
            ComparisonOperator::LessThanOrEqual => {
                if let (Some(a), Some(b)) = (cell_num, compare_num) {
                    a <= b
                } else {
                    cell_value <= value
                }
            }
            ComparisonOperator::Between => {
                if let (Some(a), Some(b), Some(c)) = (
                    cell_num,
                    compare_num,
                    value2.and_then(|v| v.parse::<f64>().ok()),
                ) {
                    a >= b && a <= c
                } else {
                    false
                }
            }
            ComparisonOperator::NotBetween => {
                if let (Some(a), Some(b), Some(c)) = (
                    cell_num,
                    compare_num,
                    value2.and_then(|v| v.parse::<f64>().ok()),
                ) {
                    a < b || a > c
                } else {
                    false
                }
            }
        };

        if matches {
            Some(ConditionalFormatResult {
                format: None, // Will be filled by the caller with cf.format
                color_scale_color: None,
                data_bar_percentage: None,
                icon_index: None,
            })
        } else {
            None
        }
    }

    /// Evaluate formula-based rule (simplified - would need full formula engine integration)
    fn evaluate_formula_rule(
        &self,
        _formula: &str,
        _row: usize,
        _col: usize,
    ) -> Option<ConditionalFormatResult> {
        // TODO: Integrate with formula engine to evaluate the formula
        // For now, return None (not implemented)
        None
    }

    /// Evaluate color scale rule
    fn evaluate_color_scale(
        &self,
        row: usize,
        col: usize,
        min_color: &str,
        mid_color: Option<&str>,
        max_color: &str,
        min_value: Option<f64>,
        mid_value: Option<f64>,
        max_value: Option<f64>,
    ) -> Option<ConditionalFormatResult> {
        // Get cell value as number
        let cell_value = self.get_cell_display_value(row, col);
        let cell_num = cell_value.parse::<f64>().ok()?;

        // Determine min/max from data if not specified
        let (data_min, data_max) = self.get_range_min_max();
        let min = min_value.unwrap_or(data_min);
        let max = max_value.unwrap_or(data_max);

        // Calculate color based on value position
        let color = if let Some(mid_color) = mid_color {
            // 3-color scale
            let mid = mid_value.unwrap_or((min + max) / 2.0);
            if cell_num <= mid {
                // Interpolate between min and mid
                let ratio = if mid > min {
                    (cell_num - min) / (mid - min)
                } else {
                    0.0
                };
                Self::interpolate_color(min_color, mid_color, ratio)
            } else {
                // Interpolate between mid and max
                let ratio = if max > mid {
                    (cell_num - mid) / (max - mid)
                } else {
                    0.0
                };
                Self::interpolate_color(mid_color, max_color, ratio)
            }
        } else {
            // 2-color scale
            let ratio = if max > min {
                (cell_num - min) / (max - min)
            } else {
                0.0
            };
            Self::interpolate_color(min_color, max_color, ratio)
        };

        Some(ConditionalFormatResult {
            format: None,
            color_scale_color: Some(color),
            data_bar_percentage: None,
            icon_index: None,
        })
    }

    /// Evaluate data bar rule
    fn evaluate_data_bar(
        &self,
        row: usize,
        col: usize,
        _color: &str,
        _show_value: bool,
        min_value: Option<f64>,
        max_value: Option<f64>,
    ) -> Option<ConditionalFormatResult> {
        // Get cell value as number
        let cell_value = self.get_cell_display_value(row, col);
        let cell_num = cell_value.parse::<f64>().ok()?;

        // Determine min/max from data if not specified
        let (data_min, data_max) = self.get_range_min_max();
        let min = min_value.unwrap_or(data_min);
        let max = max_value.unwrap_or(data_max);

        // Calculate percentage
        let percentage = if max > min {
            ((cell_num - min) / (max - min) * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };

        Some(ConditionalFormatResult {
            format: None,
            color_scale_color: None,
            data_bar_percentage: Some(percentage),
            icon_index: None,
        })
    }

    /// Evaluate icon set rule
    fn evaluate_icon_set(
        &self,
        row: usize,
        col: usize,
        icon_type: &IconSetType,
        _show_value: bool,
        reverse_order: bool,
    ) -> Option<ConditionalFormatResult> {
        // Get cell value as number
        let cell_value = self.get_cell_display_value(row, col);
        let cell_num = cell_value.parse::<f64>().ok()?;

        // Determine min/max from data
        let (data_min, data_max) = self.get_range_min_max();

        // Calculate which icon to show based on value position
        let icon_count = match icon_type {
            IconSetType::ThreeArrows
            | IconSetType::ThreeTrafficLights
            | IconSetType::ThreeStars => 3,
            IconSetType::FourArrows => 4,
            IconSetType::FiveArrows | IconSetType::FiveQuarters => 5,
        };

        let ratio = if data_max > data_min {
            (cell_num - data_min) / (data_max - data_min)
        } else {
            0.5
        };

        let mut icon_index = (ratio * icon_count as f64).floor() as usize;
        if icon_index >= icon_count {
            icon_index = icon_count - 1;
        }

        // Reverse if needed
        if reverse_order {
            icon_index = icon_count - 1 - icon_index;
        }

        Some(ConditionalFormatResult {
            format: None,
            color_scale_color: None,
            data_bar_percentage: None,
            icon_index: Some(icon_index),
        })
    }

    /// Get min and max numeric values from all cells (simplified)
    fn get_range_min_max(&self) -> (f64, f64) {
        let mut min = f64::MAX;
        let mut max = f64::MIN;

        for cell in self.cells.values() {
            if let Ok(num) = cell.display_value.parse::<f64>() {
                if num < min {
                    min = num;
                }
                if num > max {
                    max = num;
                }
            }
        }

        if min == f64::MAX || max == f64::MIN {
            (0.0, 100.0) // Default range
        } else {
            (min, max)
        }
    }

    /// Interpolate between two hex colors
    fn interpolate_color(color1: &str, color2: &str, ratio: f64) -> String {
        // Parse hex colors (assuming format #RRGGBB)
        let c1 = Self::parse_hex_color(color1).unwrap_or((0, 0, 0));
        let c2 = Self::parse_hex_color(color2).unwrap_or((255, 255, 255));

        let ratio = ratio.clamp(0.0, 1.0);

        let r = (c1.0 as f64 + (c2.0 as f64 - c1.0 as f64) * ratio) as u8;
        let g = (c1.1 as f64 + (c2.1 as f64 - c1.1 as f64) * ratio) as u8;
        let b = (c1.2 as f64 + (c2.2 as f64 - c1.2 as f64) * ratio) as u8;

        format!("#{:02X}{:02X}{:02X}", r, g, b)
    }

    /// Parse hex color string to RGB tuple
    fn parse_hex_color(color: &str) -> Option<(u8, u8, u8)> {
        let color = color.trim_start_matches('#');
        if color.len() == 6 {
            let r = u8::from_str_radix(&color[0..2], 16).ok()?;
            let g = u8::from_str_radix(&color[2..4], 16).ok()?;
            let b = u8::from_str_radix(&color[4..6], 16).ok()?;
            Some((r, g, b))
        } else {
            None
        }
    }

    /// Find cells matching search criteria
    pub fn find_cells(
        &self,
        search_text: &str,
        search_in_values: bool,
        search_in_formulas: bool,
        case_sensitive: bool,
        whole_word: bool,
        use_regex: bool,
    ) -> Vec<(usize, usize)> {
        let mut results = Vec::new();

        // Compile regex if needed
        let regex = if use_regex {
            match regex::Regex::new(search_text) {
                Ok(r) => Some(r),
                Err(_) => return results, // Invalid regex, return empty results
            }
        } else {
            None
        };

        // Search each cell
        for ((row, col), cell) in &self.cells {
            // Determine what to search in
            let mut should_check = false;
            let mut texts_to_search = Vec::new();

            if search_in_values {
                texts_to_search.push(&cell.display_value);
                should_check = true;
            }

            if search_in_formulas && cell.is_formula {
                texts_to_search.push(&cell.raw_value);
                should_check = true;
            }

            if !should_check {
                continue;
            }

            // Check if any of the texts match
            let matches = texts_to_search.iter().any(|text| {
                if let Some(ref re) = regex {
                    // Regex search
                    re.is_match(text)
                } else if whole_word {
                    // Whole word matching
                    Self::matches_whole_word_static(text, search_text, case_sensitive)
                } else {
                    // Simple substring search
                    if case_sensitive {
                        text.contains(search_text)
                    } else {
                        text.to_lowercase().contains(&search_text.to_lowercase())
                    }
                }
            });

            if matches {
                results.push((*row, *col));
            }
        }

        results
    }

    /// Check if query matches as a whole word in text (static version for Sheet)
    fn matches_whole_word_static(text: &str, query: &str, case_sensitive: bool) -> bool {
        let text_to_search = if case_sensitive {
            text.to_string()
        } else {
            text.to_lowercase()
        };

        let query_to_find = if case_sensitive {
            query.to_string()
        } else {
            query.to_lowercase()
        };

        // Split text into words and check for exact match
        text_to_search
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word == query_to_find)
    }

    /// Sort a range of cells based on the sort configuration
    pub fn sort_range(&mut self, range_str: &str, config: &SortConfig) -> Result<(), String> {
        // Parse the range
        let (start_row, start_col, end_row, end_col) = self.parse_range(range_str)?;

        // Collect all rows in the range
        let mut rows: Vec<(usize, Vec<Option<Cell>>)> = Vec::new();

        for row in start_row..=end_row {
            let mut row_cells = Vec::new();
            for col in start_col..=end_col {
                row_cells.push(self.cells.get(&(row, col)).cloned());
            }
            rows.push((row, row_cells));
        }

        // Sort the rows based on the configuration
        rows.sort_by(|a, b| {
            for sort_col in &config.columns {
                let col_idx = sort_col.column_index.saturating_sub(start_col);

                if col_idx >= a.1.len() || col_idx >= b.1.len() {
                    continue;
                }

                let cell_a = &a.1[col_idx];
                let cell_b = &b.1[col_idx];

                let cmp = if let Some(custom_order) = &sort_col.custom_order {
                    // Use custom order
                    let val_a = cell_a
                        .as_ref()
                        .map(|c| c.display_value.as_str())
                        .unwrap_or("");
                    let val_b = cell_b
                        .as_ref()
                        .map(|c| c.display_value.as_str())
                        .unwrap_or("");

                    let pos_a = custom_order.iter().position(|v| v == val_a);
                    let pos_b = custom_order.iter().position(|v| v == val_b);

                    match (pos_a, pos_b) {
                        (Some(a), Some(b)) => a.cmp(&b),
                        (Some(_), None) => std::cmp::Ordering::Less,
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (None, None) => val_a.cmp(val_b),
                    }
                } else {
                    // Natural sort: try numeric first, then string
                    let val_a = cell_a
                        .as_ref()
                        .map(|c| c.display_value.as_str())
                        .unwrap_or("");
                    let val_b = cell_b
                        .as_ref()
                        .map(|c| c.display_value.as_str())
                        .unwrap_or("");

                    // Try to parse as numbers
                    match (val_a.parse::<f64>(), val_b.parse::<f64>()) {
                        (Ok(num_a), Ok(num_b)) => {
                            // Both are numbers
                            num_a
                                .partial_cmp(&num_b)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        }
                        (Ok(_), Err(_)) => std::cmp::Ordering::Less, // Numbers come before text
                        (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
                        (Err(_), Err(_)) => val_a.cmp(val_b), // Both are text
                    }
                };

                let final_cmp = if sort_col.ascending {
                    cmp
                } else {
                    cmp.reverse()
                };

                if final_cmp != std::cmp::Ordering::Equal {
                    return final_cmp;
                }
            }

            std::cmp::Ordering::Equal
        });

        // Clear the range
        for row in start_row..=end_row {
            for col in start_col..=end_col {
                self.cells.remove(&(row, col));
            }
        }

        // Write sorted data back
        for (idx, (_, row_cells)) in rows.iter().enumerate() {
            let target_row = start_row + idx;
            for (col_idx, cell_opt) in row_cells.iter().enumerate() {
                let target_col = start_col + col_idx;
                if let Some(cell) = cell_opt {
                    self.cells.insert((target_row, target_col), cell.clone());
                }
            }
        }

        Ok(())
    }

    /// Apply filters to the sheet
    pub fn apply_filter(&mut self, auto_filter: AutoFilter) -> Result<(), String> {
        // Parse the filter range
        let (start_row, start_col, end_row, end_col) = self.parse_range(&auto_filter.range)?;

        // Clear existing filtered rows
        self.filtered_rows.clear();

        // Evaluate each row (skip header row)
        for row in (start_row + 1)..=end_row {
            let mut row_matches = true;

            // Check each column filter
            for (col_offset, filter) in &auto_filter.config.column_filters {
                let col = start_col + col_offset;
                if col > end_col {
                    continue;
                }

                let cell_value = self.get_cell_display_value(row, col);

                if !self.evaluate_filter(filter, &cell_value) {
                    row_matches = false;
                    break;
                }
            }

            // If row doesn't match, add to filtered_rows (hidden)
            if !row_matches {
                self.filtered_rows.insert(row);
            }
        }

        self.auto_filter = Some(auto_filter);
        Ok(())
    }

    /// Clear all filters
    pub fn clear_filter(&mut self) -> Result<(), String> {
        self.filtered_rows.clear();
        self.auto_filter = None;
        Ok(())
    }

    /// Evaluate a filter against a cell value
    fn evaluate_filter(&self, filter: &ColumnFilter, cell_value: &str) -> bool {
        match filter {
            ColumnFilter::Text(text_filter) => self.evaluate_text_filter(text_filter, cell_value),
            ColumnFilter::Number(number_filter) => {
                self.evaluate_number_filter(number_filter, cell_value)
            }
            ColumnFilter::Date(date_filter) => self.evaluate_date_filter(date_filter, cell_value),
            ColumnFilter::Custom(_formula) => {
                // TODO: Integrate with formula engine
                true
            }
            ColumnFilter::MultiSelect(values) => values.contains(&cell_value.to_string()),
        }
    }

    /// Evaluate text filter
    fn evaluate_text_filter(&self, filter: &TextFilter, cell_value: &str) -> bool {
        match filter {
            TextFilter::Contains(s) => cell_value.contains(s),
            TextFilter::NotContains(s) => !cell_value.contains(s),
            TextFilter::BeginsWith(s) => cell_value.starts_with(s),
            TextFilter::EndsWith(s) => cell_value.ends_with(s),
            TextFilter::Equals(s) => cell_value == s,
            TextFilter::NotEquals(s) => cell_value != s,
        }
    }

    /// Evaluate number filter
    fn evaluate_number_filter(&self, filter: &NumberFilter, cell_value: &str) -> bool {
        let cell_num = match cell_value.parse::<f64>() {
            Ok(n) => n,
            Err(_) => return false, // Not a number, doesn't match
        };

        match filter {
            NumberFilter::Equals(n) => (cell_num - n).abs() < f64::EPSILON,
            NumberFilter::NotEquals(n) => (cell_num - n).abs() >= f64::EPSILON,
            NumberFilter::GreaterThan(n) => cell_num > *n,
            NumberFilter::LessThan(n) => cell_num < *n,
            NumberFilter::GreaterThanOrEqual(n) => cell_num >= *n,
            NumberFilter::LessThanOrEqual(n) => cell_num <= *n,
            NumberFilter::Between(min, max) => cell_num >= *min && cell_num <= *max,
            NumberFilter::Top10(_n) => {
                // TODO: Implement top N filtering (requires collecting all values)
                true
            }
            NumberFilter::Bottom10(_n) => {
                // TODO: Implement bottom N filtering (requires collecting all values)
                true
            }
        }
    }

    /// Evaluate date filter
    fn evaluate_date_filter(&self, filter: &DateFilter, cell_value: &str) -> bool {
        match filter {
            DateFilter::Before(date) => cell_value < date.as_str(),
            DateFilter::After(date) => cell_value > date.as_str(),
            DateFilter::Between(start, end) => {
                cell_value >= start.as_str() && cell_value <= end.as_str()
            }
            DateFilter::Equals(date) => cell_value == date.as_str(),
            DateFilter::ThisMonth
            | DateFilter::LastMonth
            | DateFilter::ThisQuarter
            | DateFilter::LastQuarter
            | DateFilter::ThisYear
            | DateFilter::LastYear => {
                // TODO: Implement relative date filtering
                true
            }
        }
    }
}

// Sorting structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortColumn {
    pub column_index: usize,
    pub ascending: bool,
    pub custom_order: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortConfig {
    pub columns: Vec<SortColumn>,
}

// Filtering structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TextFilter {
    Contains(String),
    NotContains(String),
    BeginsWith(String),
    EndsWith(String),
    Equals(String),
    NotEquals(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NumberFilter {
    Equals(f64),
    NotEquals(f64),
    GreaterThan(f64),
    LessThan(f64),
    GreaterThanOrEqual(f64),
    LessThanOrEqual(f64),
    Between(f64, f64),
    Top10(usize),
    Bottom10(usize),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DateFilter {
    Before(String), // ISO date string
    After(String),
    Between(String, String),
    Equals(String),
    ThisMonth,
    LastMonth,
    ThisQuarter,
    LastQuarter,
    ThisYear,
    LastYear,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ColumnFilter {
    Text(TextFilter),
    Number(NumberFilter),
    Date(DateFilter),
    Custom(String),           // Formula
    MultiSelect(Vec<String>), // Selected values
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterConfig {
    pub column_filters: HashMap<usize, ColumnFilter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoFilter {
    pub range: String, // e.g., "A1:D100"
    pub config: FilterConfig,
}

// Named range structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamedRange {
    pub name: String,
    pub range: String, // e.g., "A1:B10" or "Sheet1!A1:B10"
    pub scope: NamedRangeScope,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NamedRangeScope {
    Workbook,
    Sheet(String), // Sheet ID
}

// Chart structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChartType {
    Column,
    Bar,
    Line,
    Pie,
    Scatter,
    Area,
    Donut,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartOptions {
    pub title: Option<String>,
    pub x_axis_label: Option<String>,
    pub y_axis_label: Option<String>,
    pub legend: Option<LegendOptions>,
    pub colors: Option<Vec<String>>, // Hex color strings
    pub stacked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegendOptions {
    pub show: bool,
    pub position: LegendPosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LegendPosition {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chart {
    pub id: String,
    pub chart_type: ChartType,
    pub data_range: String, // e.g., "A1:B10"
    pub options: ChartOptions,
    pub position: ChartPosition,
    pub size: ChartSize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartPosition {
    pub x: f64, // Pixels from left
    pub y: f64, // Pixels from top
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartSize {
    pub width: f64,  // Pixels
    pub height: f64, // Pixels
}

impl Default for ChartOptions {
    fn default() -> Self {
        ChartOptions {
            title: None,
            x_axis_label: None,
            y_axis_label: None,
            legend: Some(LegendOptions {
                show: true,
                position: LegendPosition::Right,
            }),
            colors: None,
            stacked: false,
        }
    }
}

// Action trait for undo/redo
pub trait Action: Send + Sync {
    fn execute(&self, workbook: &mut Workbook) -> Result<(), String>;
    fn undo(&self, workbook: &mut Workbook) -> Result<(), String>;
    fn description(&self) -> String;
}

// UpdateCellAction for cell value changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCellAction {
    pub sheet_id: String,
    pub row: usize,
    pub col: usize,
    pub old_cell: Option<Cell>,
    pub new_cell: Option<Cell>,
}

impl Action for UpdateCellAction {
    fn execute(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        if let Some(ref cell) = self.new_cell {
            sheet.set_cell(self.row, self.col, cell.clone());
        } else {
            sheet.cells.remove(&(self.row, self.col));
        }

        Ok(())
    }

    fn undo(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        if let Some(ref cell) = self.old_cell {
            sheet.set_cell(self.row, self.col, cell.clone());
        } else {
            sheet.cells.remove(&(self.row, self.col));
        }

        Ok(())
    }

    fn description(&self) -> String {
        format!("Update cell {}:{}", self.row, self.col)
    }
}

// FormatCellAction for cell formatting changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatCellAction {
    pub sheet_id: String,
    pub row: usize,
    pub col: usize,
    pub old_metadata: CellMetadata,
    pub new_metadata: CellMetadata,
}

impl Action for FormatCellAction {
    fn execute(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        if let Some(cell) = sheet.cells.get_mut(&(self.row, self.col)) {
            cell.metadata = self.new_metadata.clone();
        }

        Ok(())
    }

    fn undo(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        if let Some(cell) = sheet.cells.get_mut(&(self.row, self.col)) {
            cell.metadata = self.old_metadata.clone();
        }

        Ok(())
    }

    fn description(&self) -> String {
        format!("Format cell {}:{}", self.row, self.col)
    }
}

// InsertRowAction for row insertion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsertRowAction {
    pub sheet_id: String,
    pub row: usize,
    pub count: usize,
}

impl Action for InsertRowAction {
    fn execute(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        // Shift all cells at or after the insertion point down
        let cells_to_move: Vec<((usize, usize), Cell)> = sheet
            .cells
            .iter()
            .filter(|((r, _), _)| *r >= self.row)
            .map(|((r, c), cell)| ((*r, *c), cell.clone()))
            .collect();

        // Remove old positions
        for ((r, c), _) in &cells_to_move {
            if *r >= self.row {
                sheet.cells.remove(&(*r, *c));
            }
        }

        // Insert at new positions
        for ((r, c), cell) in cells_to_move {
            sheet.cells.insert((r + self.count, c), cell);
        }

        sheet.row_count += self.count;

        Ok(())
    }

    fn undo(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        // Shift all cells back up
        let cells_to_move: Vec<((usize, usize), Cell)> = sheet
            .cells
            .iter()
            .filter(|((r, _), _)| *r >= self.row + self.count)
            .map(|((r, c), cell)| ((*r, *c), cell.clone()))
            .collect();

        // Remove cells in the inserted rows
        for r in self.row..(self.row + self.count) {
            let keys_to_remove: Vec<_> = sheet
                .cells
                .keys()
                .filter(|(row, _)| *row == r)
                .cloned()
                .collect();
            for key in keys_to_remove {
                sheet.cells.remove(&key);
            }
        }

        // Remove old positions
        for ((r, c), _) in &cells_to_move {
            sheet.cells.remove(&(*r, *c));
        }

        // Insert at new positions
        for ((r, c), cell) in cells_to_move {
            if r >= self.count {
                sheet.cells.insert((r - self.count, c), cell);
            }
        }

        sheet.row_count -= self.count;

        Ok(())
    }

    fn description(&self) -> String {
        format!("Insert {} row(s) at row {}", self.count, self.row)
    }
}

// DeleteRowAction for row deletion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteRowAction {
    pub sheet_id: String,
    pub row: usize,
    pub count: usize,
    pub deleted_cells: Vec<((usize, usize), Cell)>,
}

impl Action for DeleteRowAction {
    fn execute(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        // Collect cells to move
        let cells_to_move: Vec<((usize, usize), Cell)> = sheet
            .cells
            .iter()
            .filter(|((r, _), _)| *r >= self.row + self.count)
            .map(|((r, c), cell)| ((*r, *c), cell.clone()))
            .collect();

        // Remove cells in the deleted rows and cells after
        for r in self.row..(self.row + self.count) {
            let keys_to_remove: Vec<_> = sheet
                .cells
                .keys()
                .filter(|(row, _)| *row == r)
                .cloned()
                .collect();
            for key in keys_to_remove {
                sheet.cells.remove(&key);
            }
        }

        for ((r, c), _) in &cells_to_move {
            sheet.cells.remove(&(*r, *c));
        }

        // Insert at new positions
        for ((r, c), cell) in cells_to_move {
            if r >= self.count {
                sheet.cells.insert((r - self.count, c), cell);
            }
        }

        sheet.row_count = sheet.row_count.saturating_sub(self.count);

        Ok(())
    }

    fn undo(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        // Shift cells back down
        let cells_to_move: Vec<((usize, usize), Cell)> = sheet
            .cells
            .iter()
            .filter(|((r, _), _)| *r >= self.row)
            .map(|((r, c), cell)| ((*r, *c), cell.clone()))
            .collect();

        // Remove old positions
        for ((r, c), _) in &cells_to_move {
            sheet.cells.remove(&(*r, *c));
        }

        // Insert at new positions
        for ((r, c), cell) in cells_to_move {
            sheet.cells.insert((r + self.count, c), cell);
        }

        // Restore deleted cells
        for ((r, c), cell) in &self.deleted_cells {
            sheet.cells.insert((*r, *c), cell.clone());
        }

        sheet.row_count += self.count;

        Ok(())
    }

    fn description(&self) -> String {
        format!("Delete {} row(s) at row {}", self.count, self.row)
    }
}

// InsertColumnAction for column insertion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsertColumnAction {
    pub sheet_id: String,
    pub col: usize,
    pub count: usize,
}

impl Action for InsertColumnAction {
    fn execute(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        // Shift all cells at or after the insertion point right
        let cells_to_move: Vec<((usize, usize), Cell)> = sheet
            .cells
            .iter()
            .filter(|((_, c), _)| *c >= self.col)
            .map(|((r, c), cell)| ((*r, *c), cell.clone()))
            .collect();

        // Remove old positions
        for ((r, c), _) in &cells_to_move {
            if *c >= self.col {
                sheet.cells.remove(&(*r, *c));
            }
        }

        // Insert at new positions
        for ((r, c), cell) in cells_to_move {
            sheet.cells.insert((r, c + self.count), cell);
        }

        sheet.col_count += self.count;

        Ok(())
    }

    fn undo(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        // Shift all cells back left
        let cells_to_move: Vec<((usize, usize), Cell)> = sheet
            .cells
            .iter()
            .filter(|((_, c), _)| *c >= self.col + self.count)
            .map(|((r, c), cell)| ((*r, *c), cell.clone()))
            .collect();

        // Remove cells in the inserted columns
        for c in self.col..(self.col + self.count) {
            let keys_to_remove: Vec<_> = sheet
                .cells
                .keys()
                .filter(|(_, col)| *col == c)
                .cloned()
                .collect();
            for key in keys_to_remove {
                sheet.cells.remove(&key);
            }
        }

        // Remove old positions
        for ((r, c), _) in &cells_to_move {
            sheet.cells.remove(&(*r, *c));
        }

        // Insert at new positions
        for ((r, c), cell) in cells_to_move {
            if c >= self.count {
                sheet.cells.insert((r, c - self.count), cell);
            }
        }

        sheet.col_count -= self.count;

        Ok(())
    }

    fn description(&self) -> String {
        format!("Insert {} column(s) at column {}", self.count, self.col)
    }
}

// DeleteColumnAction for column deletion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteColumnAction {
    pub sheet_id: String,
    pub col: usize,
    pub count: usize,
    pub deleted_cells: Vec<((usize, usize), Cell)>,
}

impl Action for DeleteColumnAction {
    fn execute(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        // Collect cells to move
        let cells_to_move: Vec<((usize, usize), Cell)> = sheet
            .cells
            .iter()
            .filter(|((_, c), _)| *c >= self.col + self.count)
            .map(|((r, c), cell)| ((*r, *c), cell.clone()))
            .collect();

        // Remove cells in the deleted columns and cells after
        for c in self.col..(self.col + self.count) {
            let keys_to_remove: Vec<_> = sheet
                .cells
                .keys()
                .filter(|(_, col)| *col == c)
                .cloned()
                .collect();
            for key in keys_to_remove {
                sheet.cells.remove(&key);
            }
        }

        for ((r, c), _) in &cells_to_move {
            sheet.cells.remove(&(*r, *c));
        }

        // Insert at new positions
        for ((r, c), cell) in cells_to_move {
            if c >= self.count {
                sheet.cells.insert((r, c - self.count), cell);
            }
        }

        sheet.col_count = sheet.col_count.saturating_sub(self.count);

        Ok(())
    }

    fn undo(&self, workbook: &mut Workbook) -> Result<(), String> {
        let sheet = workbook
            .get_sheet_by_id_mut(&self.sheet_id)
            .ok_or_else(|| "Sheet not found".to_string())?;

        // Shift cells back right
        let cells_to_move: Vec<((usize, usize), Cell)> = sheet
            .cells
            .iter()
            .filter(|((_, c), _)| *c >= self.col)
            .map(|((r, c), cell)| ((*r, *c), cell.clone()))
            .collect();

        // Remove old positions
        for ((r, c), _) in &cells_to_move {
            sheet.cells.remove(&(*r, *c));
        }

        // Insert at new positions
        for ((r, c), cell) in cells_to_move {
            sheet.cells.insert((r, c + self.count), cell);
        }

        // Restore deleted cells
        for ((r, c), cell) in &self.deleted_cells {
            sheet.cells.insert((*r, *c), cell.clone());
        }

        sheet.col_count += self.count;

        Ok(())
    }

    fn description(&self) -> String {
        format!("Delete {} column(s) at column {}", self.count, self.col)
    }
}

// ActionType enum to store concrete action types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionType {
    UpdateCell(UpdateCellAction),
    FormatCell(FormatCellAction),
    InsertRow(InsertRowAction),
    DeleteRow(DeleteRowAction),
    InsertColumn(InsertColumnAction),
    DeleteColumn(DeleteColumnAction),
}

impl ActionType {
    pub fn execute(&self, workbook: &mut Workbook) -> Result<(), String> {
        match self {
            ActionType::UpdateCell(action) => action.execute(workbook),
            ActionType::FormatCell(action) => action.execute(workbook),
            ActionType::InsertRow(action) => action.execute(workbook),
            ActionType::DeleteRow(action) => action.execute(workbook),
            ActionType::InsertColumn(action) => action.execute(workbook),
            ActionType::DeleteColumn(action) => action.execute(workbook),
        }
    }

    pub fn undo(&self, workbook: &mut Workbook) -> Result<(), String> {
        match self {
            ActionType::UpdateCell(action) => action.undo(workbook),
            ActionType::FormatCell(action) => action.undo(workbook),
            ActionType::InsertRow(action) => action.undo(workbook),
            ActionType::DeleteRow(action) => action.undo(workbook),
            ActionType::InsertColumn(action) => action.undo(workbook),
            ActionType::DeleteColumn(action) => action.undo(workbook),
        }
    }

    pub fn description(&self) -> String {
        match self {
            ActionType::UpdateCell(action) => action.description(),
            ActionType::FormatCell(action) => action.description(),
            ActionType::InsertRow(action) => action.description(),
            ActionType::DeleteRow(action) => action.description(),
            ActionType::InsertColumn(action) => action.description(),
            ActionType::DeleteColumn(action) => action.description(),
        }
    }
}

// Search options structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub use_regex: bool,
    pub search_formulas: bool, // Search in formulas vs display values
    pub search_scope: SearchScope,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SearchScope {
    CurrentSheet,
    AllSheets,
}

impl Default for SearchOptions {
    fn default() -> Self {
        SearchOptions {
            case_sensitive: false,
            whole_word: false,
            use_regex: false,
            search_formulas: false,
            search_scope: SearchScope::CurrentSheet,
        }
    }
}

// Search result structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub sheet_id: String,
    pub sheet_name: String,
    pub row: usize,
    pub col: usize,
    pub value: String,
    pub formula: Option<String>,
}

// Clipboard structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardData {
    pub sheet_id: String,
    pub start_row: usize,
    pub start_col: usize,
    pub end_row: usize,
    pub end_col: usize,
    pub cells: Vec<ClipboardCell>,
    pub is_cut: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardCell {
    pub row: usize,
    pub col: usize,
    pub cell: Cell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PasteSpecialType {
    All,
    Values,
    Formulas,
    Formats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PasteOperation {
    None,
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasteOptions {
    pub paste_type: PasteSpecialType,
    pub operation: PasteOperation,
    pub transpose: bool,
    pub skip_blanks: bool,
}

// Workbook structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
    pub active_sheet: usize,
    pub named_ranges: HashMap<String, NamedRange>,
    pub undo_stack: Vec<ActionType>,
    pub redo_stack: Vec<ActionType>,
    pub hidden_sheets: std::collections::HashSet<String>,
}

impl Workbook {
    pub fn new() -> Self {
        let default_sheet = Sheet::new("sheet1".to_string(), "Sheet 1".to_string());
        Workbook {
            sheets: vec![default_sheet],
            active_sheet: 0,
            named_ranges: HashMap::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            hidden_sheets: std::collections::HashSet::new(),
        }
    }

    pub fn get_sheet(&self, index: usize) -> Option<&Sheet> {
        self.sheets.get(index)
    }

    pub fn get_sheet_mut(&mut self, index: usize) -> Option<&mut Sheet> {
        self.sheets.get_mut(index)
    }

    pub fn get_sheet_by_id(&self, id: &str) -> Option<&Sheet> {
        self.sheets.iter().find(|s| s.id == id)
    }

    pub fn get_sheet_by_id_mut(&mut self, id: &str) -> Option<&mut Sheet> {
        self.sheets.iter_mut().find(|s| s.id == id)
    }

    pub fn add_sheet(&mut self, sheet: Sheet) {
        self.sheets.push(sheet);
    }

    pub fn remove_sheet(&mut self, index: usize) -> Option<Sheet> {
        if index < self.sheets.len() && self.sheets.len() > 1 {
            Some(self.sheets.remove(index))
        } else {
            None
        }
    }

    /// Find cells matching the search query
    pub fn find_cells(
        &self,
        query: &str,
        options: &SearchOptions,
        current_sheet_id: Option<&str>,
    ) -> Vec<SearchResult> {
        let mut results = Vec::new();

        // Determine which sheets to search
        let sheets_to_search: Vec<&Sheet> = match options.search_scope {
            SearchScope::CurrentSheet => {
                if let Some(sheet_id) = current_sheet_id {
                    self.sheets.iter().filter(|s| s.id == sheet_id).collect()
                } else {
                    vec![self.sheets.get(self.active_sheet).unwrap()]
                }
            }
            SearchScope::AllSheets => self.sheets.iter().collect(),
        };

        // Compile regex if needed
        let regex = if options.use_regex {
            match regex::Regex::new(query) {
                Ok(r) => Some(r),
                Err(_) => return results, // Invalid regex, return empty results
            }
        } else {
            None
        };

        // Search each sheet
        for sheet in sheets_to_search {
            for ((row, col), cell) in &sheet.cells {
                // Determine what to search in
                let search_text = if options.search_formulas && cell.is_formula {
                    &cell.raw_value
                } else {
                    &cell.display_value
                };

                // Check if this cell matches
                let matches = if let Some(ref re) = regex {
                    // Regex search
                    re.is_match(search_text)
                } else if options.whole_word {
                    // Whole word matching
                    Self::matches_whole_word(search_text, query, options.case_sensitive)
                } else {
                    // Simple substring search
                    if options.case_sensitive {
                        search_text.contains(query)
                    } else {
                        search_text.to_lowercase().contains(&query.to_lowercase())
                    }
                };

                if matches {
                    results.push(SearchResult {
                        sheet_id: sheet.id.clone(),
                        sheet_name: sheet.name.clone(),
                        row: *row,
                        col: *col,
                        value: cell.display_value.clone(),
                        formula: if cell.is_formula {
                            Some(cell.raw_value.clone())
                        } else {
                            None
                        },
                    });
                }
            }
        }

        results
    }

    /// Check if query matches as a whole word in text
    fn matches_whole_word(text: &str, query: &str, case_sensitive: bool) -> bool {
        let text_to_search = if case_sensitive {
            text.to_string()
        } else {
            text.to_lowercase()
        };

        let query_to_find = if case_sensitive {
            query.to_string()
        } else {
            query.to_lowercase()
        };

        // Split text into words and check for exact match
        text_to_search
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word == query_to_find)
    }

    /// Find cells matching search criteria across all sheets
    pub fn find_in_all_sheets(
        &self,
        search_text: &str,
        search_in_values: bool,
        search_in_formulas: bool,
        case_sensitive: bool,
        whole_word: bool,
        use_regex: bool,
    ) -> Vec<(String, usize, usize)> {
        let mut results = Vec::new();

        for sheet in &self.sheets {
            let matches = sheet.find_cells(
                search_text,
                search_in_values,
                search_in_formulas,
                case_sensitive,
                whole_word,
                use_regex,
            );

            for (row, col) in matches {
                results.push((sheet.id.clone(), row, col));
            }
        }

        results
    }

    /// Calculate approximate memory usage in bytes
    pub fn memory_usage(&self) -> usize {
        let mut total = 0;

        // Calculate memory for sheets
        for sheet in &self.sheets {
            total += sheet.memory_usage();
        }

        // Add memory for named ranges
        total += std::mem::size_of::<Vec<NamedRange>>() * self.named_ranges.len();
        for (name, range) in &self.named_ranges {
            total += name.len() + std::mem::size_of_val(range);
        }

        // Add memory for undo/redo stacks
        total += std::mem::size_of::<ActionType>() * self.undo_stack.len();
        total += std::mem::size_of::<ActionType>() * self.redo_stack.len();

        total
    }
}

impl Sheet {
    /// Calculate approximate memory usage in bytes for this sheet
    pub fn memory_usage(&self) -> usize {
        let mut total = 0;

        // Calculate memory for cells (BTreeMap + Cell objects)
        total += std::mem::size_of::<(usize, usize)>() * self.cells.len();
        total += std::mem::size_of::<Cell>() * self.cells.len();
        for (_, cell) in &self.cells {
            // Add memory for string values
            total += cell.raw_value.len() + cell.display_value.len();
            // Add memory for AST if it exists
            if cell.ast.is_some() {
                total += std::mem::size_of::<ExprNode>();
            }
        }

        // Add memory for other collections
        total += std::mem::size_of::<f64>() * self.row_heights.len();
        total += std::mem::size_of::<f64>() * self.column_widths.len();
        total += std::mem::size_of::<usize>() * self.hidden_rows.len();
        total += std::mem::size_of::<usize>() * self.hidden_columns.len();

        // Add memory for merged ranges and conditional formats
        total += std::mem::size_of::<MergedRange>() * self.merged_ranges.len();
        total += std::mem::size_of::<ConditionalFormat>() * self.conditional_formats.len();

        // Add memory for charts if any
        total += std::mem::size_of::<crate::data::Chart>() * self.charts.len();

        // Add memory for new lazy loading fields
        if let Some(path) = &self.file_path {
            total += path.len();
        }

        // Add memory for pivot tables
        total += std::mem::size_of::<PivotTable>() * self.pivot_tables.len();
        for pivot_table in &self.pivot_tables {
            total += pivot_table.name.len();
            total += pivot_table.source_range.len();

            // Add memory for pivot fields
            total += std::mem::size_of::<PivotField>() * pivot_table.row_fields.len();
            for field in &pivot_table.row_fields {
                total += field.name.len();
            }

            total += std::mem::size_of::<PivotField>() * pivot_table.column_fields.len();
            for field in &pivot_table.column_fields {
                total += field.name.len();
            }

            total += std::mem::size_of::<ValueField>() * pivot_table.value_fields.len();
            for field in &pivot_table.value_fields {
                total += field.source_column.len();
                total += field.display_name.len();
                if let Some(format) = &field.number_format {
                    total += format.len();
                }
            }

            total += std::mem::size_of::<PivotField>() * pivot_table.filter_fields.len();
            for field in &pivot_table.filter_fields {
                total += field.name.len();
            }

            // Add memory for calculated data
            for row in &pivot_table.calculated_data {
                for cell in row {
                    total += cell.len();
                }
            }
        }

        // Add memory for spill ranges
        total += std::mem::size_of::<SpillRange>() * self.spill_ranges.len();
        for (_, spill_range) in &self.spill_ranges {
            if let Some(error) = &spill_range.error {
                total += error.len();
            }
        }

        total
    }
}

impl Sheet {
    /// Create a new pivot table in the sheet
    pub fn create_pivot_table(&mut self, pivot_table: PivotTable) -> Result<(), String> {
        // Validate the source range exists
        if pivot_table.source_range.is_empty() {
            return Err("Source range cannot be empty".to_string());
        }

        // Check if pivot table with same ID already exists
        for existing_pivot in &self.pivot_tables {
            if existing_pivot.id == pivot_table.id {
                return Err("Pivot table with this ID already exists".to_string());
            }
        }

        // Add the pivot table to the sheet
        self.pivot_tables.push(pivot_table);

        Ok(())
    }

    /// Get a pivot table by ID
    pub fn get_pivot_table(&self, id: &str) -> Option<&PivotTable> {
        self.pivot_tables.iter().find(|pt| pt.id == id)
    }

    /// Get mutable reference to a pivot table by ID
    pub fn get_pivot_table_mut(&mut self, id: &str) -> Option<&mut PivotTable> {
        self.pivot_tables.iter_mut().find(|pt| pt.id == id)
    }

    /// Update an existing pivot table
    pub fn update_pivot_table(&mut self, pivot_table: PivotTable) -> Result<(), String> {
        // Find the pivot table with the same ID
        if let Some(existing) = self
            .pivot_tables
            .iter_mut()
            .find(|pt| pt.id == pivot_table.id)
        {
            *existing = pivot_table;
            Ok(())
        } else {
            Err("Pivot table not found".to_string())
        }
    }

    /// Delete a pivot table by ID
    pub fn delete_pivot_table(&mut self, id: &str) -> Result<(), String> {
        let initial_len = self.pivot_tables.len();
        self.pivot_tables.retain(|pt| pt.id != id);

        if self.pivot_tables.len() == initial_len {
            Err("Pivot table not found".to_string())
        } else {
            Ok(())
        }
    }

    /// Refresh (recalculate) a pivot table from its source data
    pub fn refresh_pivot_table(&mut self, id: &str, source_sheet: &Sheet) -> Result<(), String> {
        // Take a copy of the source range first to avoid holding a mutable borrow while calling &self methods
        let source_range = {
            let pt = self
                .get_pivot_table_mut(id)
                .ok_or_else(|| "Pivot table not found".to_string())?;
            pt.source_range.clone()
        };

        // Parse the source range without holding the mutable borrow to pivot_table
        let (start_row, start_col, end_row, end_col) = self
            .parse_range(&source_range)
            .map_err(|e| format!("Invalid source range: {}", e))?;

        // Extract source data
        let mut source_data = Vec::new();
        let mut headers = Vec::new();

        // Get headers from the first row
        if start_row < source_sheet.row_count {
            for col in start_col..=end_col {
                let cell_value = source_sheet.get_cell_display_value(start_row, col);
                headers.push(cell_value);
            }
        }

        // Get data rows
        for row in (start_row + 1)..=end_row {
            if row < source_sheet.row_count {
                let mut data_row = Vec::new();
                for col in start_col..=end_col {
                    let cell_value = source_sheet.get_cell_display_value(row, col);
                    data_row.push(cell_value);
                }
                if !data_row.is_empty() {
                    source_data.push(data_row);
                }
            }
        }

        if headers.is_empty() {
            return Err("No headers found in source range".to_string());
        }

        // Get reference to pivot table fields to use while building data
        let pivot_fields = if let Some(pt) = self.get_pivot_table(id) {
            (
                pt.row_fields.clone(),
                pt.column_fields.clone(),
                pt.value_fields.clone(),
                pt.filter_fields.clone(),
            )
        } else {
            return Err("Pivot table not found".to_string());
        };

        // Build the pivot table using the headers and data
        let calculated_data = self.build_pivot_table_data(
            &headers,
            &source_data,
            &pivot_fields.0,
            &pivot_fields.1,
            &pivot_fields.2,
            &pivot_fields.3,
        )?;

        // Update the pivot table with new calculated data
        if let Some(pivot_table) = self.get_pivot_table_mut(id) {
            pivot_table.calculated_data = calculated_data;
            pivot_table.row_count = source_data.len();
            pivot_table.col_count = headers.len();
            Ok(())
        } else {
            Err("Pivot table not found".to_string())
        }
    }

    /// Build pivot table data from source data and field configurations
    fn build_pivot_table_data(
        &self,
        headers: &[String],
        data: &[Vec<String>],
        _row_fields: &[PivotField],
        _column_fields: &[PivotField],
        value_fields: &[ValueField],
        filter_fields: &[PivotField],
    ) -> Result<Vec<Vec<String>>, String> {
        // First, apply filters if any
        let filtered_data = data.to_vec();
        for filter_field in filter_fields {
            let col_idx = headers.iter().position(|h| h == &filter_field.name);
            if let Some(_col_idx) = col_idx {
                // For simplicity, we'll implement basic filtering
                // In a full implementation, you'd handle the specific filter logic
                // For now, we'll just return the data as-is
            }
        }

        // Create a result table
        // This is a simplified implementation - a full pivot table engine would be much more complex
        let mut result = Vec::new();

        // Add header row with value field names
        let mut header_row = vec!["Row Labels".to_string()]; // First column is always row labels
        for value_field in value_fields {
            header_row.push(value_field.display_name.clone());
        }
        result.push(header_row);

        // For this simplified version, just add the first few rows of data
        for (i, row_data) in filtered_data.iter().take(10).enumerate() {
            // Limit for demo
            let mut result_row = vec![format!("Row {}", i + 1)]; // Row label
            for value_field in value_fields {
                // Find the source column index
                if let Some(col_idx) = headers.iter().position(|h| h == &value_field.source_column)
                {
                    if col_idx < row_data.len() {
                        // For a real implementation, we'd apply the aggregation function
                        // For now, just use the value from the source column
                        result_row.push(row_data[col_idx].clone());
                    } else {
                        result_row.push("N/A".to_string());
                    }
                } else {
                    result_row.push("Column not found".to_string());
                }
            }
            result.push(result_row);
        }

        Ok(result)
    }

    /// Parse a range string like "A1:D10" into (start_row, start_col, end_row, end_col)
    fn parse_range(&self, range_str: &str) -> Result<(usize, usize, usize, usize), String> {
        let parts: Vec<&str> = range_str.split(':').collect();
        if parts.len() != 2 {
            return Err("Invalid range format".to_string());
        }

        let start = Self::parse_cell_ref(parts[0])
            .ok_or_else(|| "Invalid start cell reference".to_string())?;
        let end = Self::parse_cell_ref(parts[1])
            .ok_or_else(|| "Invalid end cell reference".to_string())?;

        Ok((start.1, start.0, end.1, end.0))
    }

    /// Parse a cell reference like "A1" into (col, row)
    fn parse_cell_ref(cell_ref: &str) -> Option<(usize, usize)> {
        let cell_ref = cell_ref.trim();

        // Handle absolute references by removing $ signs
        let cell_ref = cell_ref.replace("$", "");

        let mut col_str = String::new();
        let mut row_str = String::new();
        let mut in_row = false;

        for ch in cell_ref.chars() {
            if ch.is_ascii_alphabetic() && !in_row {
                col_str.push(ch.to_ascii_uppercase());
            } else if ch.is_numeric() {
                in_row = true;
                row_str.push(ch);
            } else {
                return None;
            }
        }

        if col_str.is_empty() || row_str.is_empty() {
            return None;
        }

        let col = crate::formula::dependency::letter_to_col(&col_str).ok()?;
        let row = row_str.parse::<usize>().ok()?;

        // Convert from 1-based to 0-based
        if row == 0 {
            None
        } else {
            Some((col, row - 1))
        }
    }

    /// Check if a range has spill overlap with any existing spill ranges
    pub fn has_spill_conflict(
        &self,
        start_row: usize,
        end_row: usize,
        start_col: usize,
        end_col: usize,
    ) -> bool {
        for (_, spill_range) in &self.spill_ranges {
            if !(end_row < spill_range.start_row
                || start_row > spill_range.end_row
                || end_col < spill_range.start_col
                || start_col > spill_range.end_col)
            {
                return true; // There is an overlap
            }
        }
        false
    }

    /// Clear spill range for a source cell
    pub fn clear_spill_range(&mut self, source_row: usize, source_col: usize) {
        self.spill_ranges
            .retain(|_, spill_range| spill_range.source_cell != (source_row, source_col));
    }

    /// Set spill range for a source cell
    pub fn set_spill_range(
        &mut self,
        source_row: usize,
        source_col: usize,
        start_row: usize,
        start_col: usize,
        end_row: usize,
        end_col: usize,
    ) {
        let spill_range = SpillRange {
            start_row,
            start_col,
            end_row,
            end_col,
            source_cell: (source_row, source_col),
            error: None,
        };
        self.spill_ranges
            .insert((source_row, source_col), spill_range);
    }

    /// Clear spilled cells (all cells except the source)
    pub fn clear_spilled_cells(&mut self, source_row: usize, source_col: usize) {
        if let Some(spill_range) = self.spill_ranges.get(&(source_row, source_col)) {
            // Remove all cells in the spill range except the source cell
            let mut keys_to_remove = Vec::new();
            for ((row, col), _) in &self.cells {
                if *row >= spill_range.start_row
                    && *row <= spill_range.end_row
                    && *col >= spill_range.start_col
                    && *col <= spill_range.end_col
                    && (*row, *col) != (source_row, source_col)
                {
                    keys_to_remove.push((*row, *col));
                }
            }

            for key in keys_to_remove {
                self.cells.remove(&key);
            }
        }
    }

    /// Get all spill ranges in the sheet
    pub fn get_spill_ranges(&self) -> Vec<SpillRange> {
        self.spill_ranges.values().cloned().collect()
    }

    /// Get a specific spill range by source cell
    pub fn get_spill_range(&self, source_row: usize, source_col: usize) -> Option<SpillRange> {
        self.spill_ranges.get(&(source_row, source_col)).cloned()
    }
}

// UndoManager to handle action history
pub struct UndoManager {
    max_history: usize,
}

impl UndoManager {
    pub fn new(max_history: usize) -> Self {
        UndoManager { max_history }
    }

    pub fn execute_action(
        &self,
        workbook: &mut Workbook,
        action: ActionType,
    ) -> Result<(), String> {
        action.execute(workbook)?;

        // Clear redo stack when new action is performed
        workbook.redo_stack.clear();

        // Add to undo stack
        workbook.undo_stack.push(action);

        // Limit history size
        if workbook.undo_stack.len() > self.max_history {
            workbook.undo_stack.remove(0);
        }

        Ok(())
    }

    pub fn undo(&self, workbook: &mut Workbook) -> Result<String, String> {
        let action = workbook
            .undo_stack
            .pop()
            .ok_or_else(|| "Nothing to undo".to_string())?;

        let description = action.description();
        action.undo(workbook)?;

        workbook.redo_stack.push(action);

        Ok(description)
    }

    pub fn redo(&self, workbook: &mut Workbook) -> Result<String, String> {
        let action = workbook
            .redo_stack
            .pop()
            .ok_or_else(|| "Nothing to redo".to_string())?;

        let description = action.description();
        action.execute(workbook)?;

        workbook.undo_stack.push(action);

        Ok(description)
    }

    pub fn can_undo(&self, workbook: &Workbook) -> bool {
        !workbook.undo_stack.is_empty()
    }

    pub fn can_redo(&self, workbook: &Workbook) -> bool {
        !workbook.redo_stack.is_empty()
    }
}

// Pivot table structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotTable {
    pub id: String,
    pub name: String,
    pub source_range: String, // e.g., "Sheet1!A1:D100"
    pub row_fields: Vec<PivotField>,
    pub column_fields: Vec<PivotField>,
    pub value_fields: Vec<ValueField>,
    pub filter_fields: Vec<PivotField>,
    pub row_count: usize,                  // Number of data rows in source
    pub col_count: usize,                  // Number of data columns in source
    pub calculated_data: Vec<Vec<String>>, // Cached calculation results
    pub position: (usize, usize),          // Top-left cell position where pivot table is displayed
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotField {
    pub name: String,               // Column name in source data
    pub field_type: PivotFieldType, // Type of field (row, column, value, filter)
    pub grouping_options: GroupingOptions,
    pub show_totals: bool,     // Whether to show subtotals
    pub sort_order: SortOrder, // Sort order (ascending/descending)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PivotFieldType {
    Row,
    Column,
    Value,
    Filter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SortOrder {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueField {
    pub source_column: String, // Source column name
    pub aggregation_type: AggregationType,
    pub display_name: String,          // Display name for the value field
    pub number_format: Option<String>, // Optional number format
    pub show_as: Option<ShowAsType>,   // How to show the value (e.g., % of total)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AggregationType {
    Sum,
    Count,
    Average,
    Min,
    Max,
    StdDev,
    Var,
    CountNumbers,
    RunningTotal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ShowAsType {
    Normal,                // Standard aggregation
    PercentOfRow,          // % of row total
    PercentOfColumn,       // % of column total
    PercentOfTotal,        // % of grand total
    DifferenceFrom,        // Difference from another field
    PercentDifferenceFrom, // % difference from another field
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupingOptions {
    pub date_grouping: Option<DateGrouping>,
    pub number_grouping: Option<NumberGrouping>,
    pub custom_grouping: Option<CustomGrouping>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateGrouping {
    pub group_by: DateGroupBy,
    pub start_date: Option<String>, // ISO date string
    pub end_date: Option<String>,   // ISO date string
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DateGroupBy {
    Years,
    Quarters,
    Months,
    Days,
    Hours,
    Minutes,
    Seconds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumberGrouping {
    pub start: f64,
    pub end: f64,
    pub interval: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomGrouping {
    pub groups: Vec<CustomGroup>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomGroup {
    pub name: String,
    pub values: Vec<String>, // Values that belong to this group
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpillRange {
    pub start_row: usize,
    pub start_col: usize,
    pub end_row: usize,
    pub end_col: usize,
    pub source_cell: (usize, usize), // The cell that created the spill
    pub error: Option<String>,       // If there's an error with the spill
}

// Basic string interner to reduce memory for repeated strings
#[derive(Debug)]
pub struct StringInterner {
    strings: std::collections::HashMap<String, u32>,
    interned_strings: std::collections::HashMap<u32, String>,
    next_id: u32,
}

impl StringInterner {
    pub fn new() -> Self {
        StringInterner {
            strings: std::collections::HashMap::new(),
            interned_strings: std::collections::HashMap::new(),
            next_id: 1, // Start from 1, 0 can be reserved for empty string
        }
    }

    pub fn intern(&mut self, s: &str) -> u32 {
        if s.is_empty() {
            return 0; // Special case for empty string
        }

        if let Some(&id) = self.strings.get(s) {
            return id; // Already interned
        }

        let id = self.next_id;
        self.next_id += 1;

        self.strings.insert(s.to_string(), id);
        self.interned_strings.insert(id, s.to_string());

        id
    }

    pub fn resolve(&self, id: u32) -> Option<&str> {
        if id == 0 {
            return Some("");
        }
        self.interned_strings.get(&id).map(|s| s.as_str())
    }
}

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

// Memoization cache for expensive calculations
#[derive(Debug, Clone)]
pub struct FormulaCacheKey {
    pub sheet_id: String,
    pub cell_ref: String,       // e.g., "A1"
    pub arguments: Vec<String>, // Function arguments or cell dependencies
}

impl std::hash::Hash for FormulaCacheKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.sheet_id.hash(state);
        self.cell_ref.hash(state);
        self.arguments.hash(state);
    }
}

impl PartialEq for FormulaCacheKey {
    fn eq(&self, other: &Self) -> bool {
        self.sheet_id == other.sheet_id
            && self.cell_ref == other.cell_ref
            && self.arguments == other.arguments
    }
}

impl Eq for FormulaCacheKey {}

// Cache for storing expensive formula evaluations
pub struct FormulaMemoizationCache {
    cache: std::sync::Mutex<HashMap<FormulaCacheKey, crate::formula::evaluator::CellValue>>,
}

impl FormulaMemoizationCache {
    pub fn new() -> Self {
        FormulaMemoizationCache {
            cache: std::sync::Mutex::new(HashMap::new()),
        }
    }

    pub fn get(&self, key: &FormulaCacheKey) -> Option<crate::formula::evaluator::CellValue> {
        self.cache.lock().unwrap().get(key).cloned()
    }

    pub fn set(&self, key: FormulaCacheKey, value: crate::formula::evaluator::CellValue) {
        self.cache.lock().unwrap().insert(key, value);
    }

    pub fn clear(&self) {
        self.cache.lock().unwrap().clear();
    }

    pub fn size(&self) -> usize {
        self.cache.lock().unwrap().len()
    }

    pub fn remove(&self, key: &FormulaCacheKey) -> bool {
        self.cache.lock().unwrap().remove(key).is_some()
    }
}

pub struct DataStore {
    pub workbook: Mutex<Workbook>,
    pub dependency_graph: Mutex<crate::formula::dependency::DependencyGraph>,
    pub clipboard: Mutex<Option<ClipboardData>>,
    pub string_interner: std::sync::Arc<std::sync::Mutex<StringInterner>>, // Shared string interner
    pub unsaved_changes: std::sync::Arc<std::sync::Mutex<bool>>, // Track if there are unsaved changes
    pub last_saved_path: std::sync::Arc<std::sync::Mutex<Option<String>>>, // Track the path of the last saved file
    pub formula_cache: std::sync::Arc<FormulaMemoizationCache>, // Cache for expensive formula evaluations
}

// AutoSaveManager to handle autosave functionality
pub struct AutoSaveManager {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub recovery_dir: String,
    pub stop_sender: Option<mpsc::Sender<()>>,
}

impl AutoSaveManager {
    pub fn new(interval_seconds: u64) -> Result<Self, String> {
        // Create a temporary directory for recovery files
        let recovery_dir = std::env::temp_dir()
            .join("nexus_sheets_recovery")
            .to_string_lossy()
            .to_string();

        std::fs::create_dir_all(&recovery_dir)
            .map_err(|e| format!("Failed to create recovery directory: {}", e))?;

        Ok(AutoSaveManager {
            enabled: true,
            interval_seconds,
            recovery_dir,
            stop_sender: None,
        })
    }

    pub fn start_autosave(&mut self, data_store: std::sync::Arc<DataStore>) -> Result<(), String> {
        if !self.enabled {
            return Ok(());
        }

        let (stop_sender, stop_receiver) = mpsc::channel::<()>();
        self.stop_sender = Some(stop_sender);

        let interval = Duration::from_secs(self.interval_seconds);
        let recovery_dir = self.recovery_dir.clone();

        // Spawn the autosave thread
        thread::spawn(move || {
            loop {
                // Check for stop signal
                if stop_receiver.try_recv().is_ok() {
                    println!("Autosave stopped");
                    break;
                }

                // Check if there are unsaved changes
                if let Ok(has_changes) = data_store.unsaved_changes.lock().map(|guard| *guard) {
                    if has_changes {
                        // Create a recovery file
                        if let Err(e) = Self::create_recovery_file(&data_store, &recovery_dir) {
                            eprintln!("Failed to create recovery file: {}", e);
                        }
                    }
                }

                // Sleep for the specified interval
                thread::sleep(interval);
            }
        });

        Ok(())
    }

    fn create_recovery_file(data_store: &DataStore, recovery_dir: &str) -> Result<(), String> {
        let (workbook, dep_graph) = {
            let w = data_store.workbook.lock().map_err(|e| e.to_string())?;
            let d = data_store
                .dependency_graph
                .lock()
                .map_err(|e| e.to_string())?;
            (w.clone(), d.clone())
        };

        // Generate a recovery filename with timestamp
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S").to_string();
        let recovery_filename = format!("{}/recovery_{}.kss", recovery_dir, timestamp);

        // Use the native format handler to save
        crate::import_export::NativeFormatHandler::save_native_format(
            &workbook,
            &dep_graph,
            &recovery_filename,
        )?;

        // Clean up old recovery files (keep only the last 5)
        Self::cleanup_old_recovery_files(recovery_dir)?;

        // Mark changes as saved (for the recovery purpose)
        if let Ok(mut unsaved) = data_store.unsaved_changes.lock() {
            *unsaved = false;
        }

        Ok(())
    }

    fn cleanup_old_recovery_files(recovery_dir: &str) -> Result<(), String> {
        let mut recovery_files = Vec::new();

        // Collect all recovery files with their timestamps
        for entry in std::fs::read_dir(recovery_dir)
            .map_err(|e| format!("Failed to read recovery directory: {}", e))?
        {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "kss") {
                if let Some(filename) = path.file_name() {
                    if filename.to_string_lossy().starts_with("recovery_") {
                        recovery_files.push(path);
                    }
                }
            }
        }

        // Sort by modification time (oldest first)
        recovery_files.sort_by(|a, b| {
            let a_time = std::fs::metadata(a)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::now());
            let b_time = std::fs::metadata(b)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::now());
            a_time.cmp(&b_time)
        });

        // Remove old files, keeping only the 5 most recent
        for old_file in recovery_files
            .iter()
            .take(recovery_files.len().saturating_sub(5))
        {
            if let Err(e) = std::fs::remove_file(old_file) {
                eprintln!("Failed to remove old recovery file {:?}: {}", old_file, e);
            }
        }

        Ok(())
    }

    pub fn stop_autosave(&mut self) -> Result<(), String> {
        if let Some(sender) = self.stop_sender.take() {
            sender
                .send(())
                .map_err(|e| format!("Failed to send stop signal: {}", e))?;
        }
        Ok(())
    }

    pub fn check_recovery_files(&self) -> Result<Vec<String>, String> {
        let mut recovery_files = Vec::new();

        for entry in std::fs::read_dir(&self.recovery_dir)
            .map_err(|e| format!("Failed to read recovery directory: {}", e))?
        {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "kss") {
                if let Some(filename) = path.file_name() {
                    if filename.to_string_lossy().starts_with("recovery_") {
                        recovery_files.push(path.to_string_lossy().to_string());
                    }
                }
            }
        }

        recovery_files.sort(); // Sort for consistent display
        Ok(recovery_files)
    }

    pub fn load_recovery_file(
        &self,
        file_path: &str,
    ) -> Result<(Workbook, DependencyGraph), String> {
        crate::import_export::NativeFormatHandler::load_native_format(file_path)
    }

    pub fn remove_recovery_file(&self, file_path: &str) -> Result<(), String> {
        std::fs::remove_file(file_path)
            .map_err(|e| format!("Failed to remove recovery file: {}", e))
    }
}

impl DataStore {
    pub fn new() -> Self {
        DataStore {
            workbook: Mutex::new(Workbook::new()),
            dependency_graph: Mutex::new(crate::formula::dependency::DependencyGraph::new()),
            clipboard: Mutex::new(None),
            string_interner: std::sync::Arc::new(std::sync::Mutex::new(StringInterner::new())),
            unsaved_changes: std::sync::Arc::new(std::sync::Mutex::new(false)),
            last_saved_path: std::sync::Arc::new(std::sync::Mutex::new(None)),
            formula_cache: std::sync::Arc::new(FormulaMemoizationCache::new()),
        }
    }
}

// Dirty flag tracking for calculation optimization
#[derive(Debug)]
pub struct DirtyFlagManager {
    pub dirty_cells: std::collections::HashSet<crate::formula::dependency::CellId>, // Cells that need recalculation
    pub last_calculated: std::collections::HashMap<crate::formula::dependency::CellId, u64>, // Timestamp of last calc
    pub calculation_generation: u64, // Generation counter to track calculation batches
}

impl ClipboardData {
    pub fn new(
        sheet_id: String,
        start_row: usize,
        start_col: usize,
        end_row: usize,
        end_col: usize,
        is_cut: bool,
    ) -> Self {
        ClipboardData {
            sheet_id,
            start_row,
            start_col,
            end_row,
            end_col,
            cells: Vec::new(),
            is_cut,
        }
    }

    pub fn add_cell(&mut self, row: usize, col: usize, cell: Cell) {
        self.cells.push(ClipboardCell { row, col, cell });
    }

    pub fn get_width(&self) -> usize {
        if self.end_col >= self.start_col {
            self.end_col - self.start_col + 1
        } else {
            0
        }
    }

    pub fn get_height(&self) -> usize {
        if self.end_row >= self.start_row {
            self.end_row - self.start_row + 1
        } else {
            0
        }
    }
}
