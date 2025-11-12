use crate::data::{
    BorderStyle, Cell, HorizontalAlignment, LineStyle, NumberFormat, PageSetup, Sheet,
    VerticalAlignment, Workbook as DataWorkbook,
};
use crate::formula::dependency::DependencyGraph;
use calamine::{open_workbook, DataType, Range, Reader};
use rust_xlsxwriter::{Color, Format, FormatAlign, Workbook as XlsxWorkbook, Worksheet};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub fn import_excel(file_path: &str) -> Result<DataWorkbook, String> {
    let mut workbook_reader: calamine::Xlsx<_> =
        open_workbook(file_path).map_err(|_| "Failed to open workbook".to_string())?;
    let mut sheets = Vec::new();

    for (sheet_name, range) in workbook_reader.worksheets() {
        let mut cells = BTreeMap::new();

        // Process cells from the Excel range
        for (row_idx, row) in range.rows().enumerate() {
            for (col_idx, cell) in row.iter().enumerate() {
                if !cell.is_empty() {
                    let cell_value = cell_to_string(cell);
                    // calamine::DataType doesn't expose formulas; treat strings starting with '=' as formulas
                    let is_formula =
                        matches!(cell, calamine::DataType::String(s) if s.starts_with('='));

                    let new_cell = if is_formula {
                        // For formula-like strings, use the raw string as the formula
                        let formula = if cell_value.starts_with('=') {
                            cell_value.clone()
                        } else {
                            format!("={}", cell_value)
                        };

                        // Parse the formula to get AST
                        let mut parser = crate::formula::Parser::new(formula[1..].to_string());
                        match parser.tokenize() {
                            Ok(tokens) => {
                                let mut evaluator = crate::formula::Evaluator::new(tokens);

                                match evaluator.parse() {
                                    Ok(ast) => {
                                        // Keep the formula as-is initially
                                        Cell::new_formula(formula, ast, String::new())
                                    }
                                    Err(_) => Cell::new_value(cell_value),
                                }
                            }
                            Err(_) => Cell::new_value(cell_value),
                        }
                    } else {
                        // Regular value
                        Cell::new_value(cell_value)
                    };

                    cells.insert((row_idx, col_idx), new_cell);
                }
            }
        }

        // Create sheet with the imported data
        let sheet = Sheet {
            id: format!("sheet_{}", sheets.len() + 1),
            name: sheet_name.to_string(),
            cells,
            row_count: 1000, // Default row count
            col_count: 26,   // Default column count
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
            pivot_tables: Vec::new(),
            tab_color: None,
            loaded: false,
            file_path: None,
            page_setup: PageSetup::default(),
            spill_ranges: std::collections::HashMap::new(),
        };

        sheets.push(sheet);
    }

    Ok(DataWorkbook {
        sheets,
        active_sheet: 0,
        named_ranges: HashMap::new(),
        undo_stack: Vec::new(),
        redo_stack: Vec::new(),
        hidden_sheets: std::collections::HashSet::new(),
    })
}

pub fn export_excel(workbook: &DataWorkbook, file_path: &str) -> Result<(), String> {
    let mut xlsx_workbook = rust_xlsxwriter::Workbook::new();

    for (idx, sheet) in workbook.sheets.iter().enumerate() {
        let mut worksheet = xlsx_workbook.add_worksheet();

        // Set sheet name
        worksheet.set_name(&sheet.name).map_err(|e| e.to_string())?;

        // Write cells to worksheet (basic write; formatting applied in a later pass)
        for ((row, col), cell) in &sheet.cells {
            if cell.is_formula {
                let formula_str = if cell.raw_value.starts_with('=') {
                    cell.raw_value.clone()
                } else {
                    format!("={}", cell.raw_value)
                };
                let formula = rust_xlsxwriter::Formula::new(&formula_str);
                worksheet
                    .write_formula(*row as u32, *col as u16, &formula)
                    .map_err(|e| e.to_string())?;
            } else if let Ok(num) = cell.display_value.parse::<f64>() {
                worksheet
                    .write_number(*row as u32, *col as u16, num)
                    .map_err(|e| e.to_string())?;
            } else if cell.display_value.eq_ignore_ascii_case("true")
                || cell.display_value.eq_ignore_ascii_case("false")
            {
                let b = cell.display_value.eq_ignore_ascii_case("true");
                worksheet
                    .write_boolean(*row as u32, *col as u16, b)
                    .map_err(|e| e.to_string())?;
            } else {
                worksheet
                    .write_string(*row as u32, *col as u16, &cell.display_value)
                    .map_err(|e| e.to_string())?;
            }
        }

        // Apply formatting if available
        for ((row, col), cell) in &sheet.cells {
            if let Some(ref format) = cell.metadata.format {
                let mut format_builder = rust_xlsxwriter::Format::new();

                // Apply number formatting
                if let Some(ref number_format) = format.number_format {
                    match number_format {
                        NumberFormat::Number {
                            decimals,
                            thousands_sep,
                        } => {
                            let format_str = if *thousands_sep {
                                format!(
                                    "#,##0.{:0<width$}",
                                    "0".repeat(*decimals as usize),
                                    width = *decimals as usize
                                )
                            } else {
                                format!(
                                    "0.{:0<width$}",
                                    "0".repeat(*decimals as usize),
                                    width = *decimals as usize
                                )
                            };
                            format_builder = format_builder.set_num_format(format_str);
                        }
                        NumberFormat::Currency { symbol, decimals } => {
                            let format_str = format!(
                                "\"{}\"#,##0.{:0<width$}",
                                symbol,
                                "0".repeat(*decimals as usize),
                                width = *decimals as usize
                            );
                            format_builder = format_builder.set_num_format(format_str);
                        }
                        NumberFormat::Percentage { decimals } => {
                            let format_str = format!(
                                "0.{:0<width$}%",
                                "0".repeat(*decimals as usize),
                                width = *decimals as usize
                            );
                            format_builder = format_builder.set_num_format(format_str);
                        }
                        NumberFormat::Scientific { decimals } => {
                            let format_str = format!(
                                "0.{:0<width$}E+00",
                                "0".repeat(*decimals as usize),
                                width = *decimals as usize
                            );
                            format_builder = format_builder.set_num_format(format_str);
                        }
                        NumberFormat::General => {
                            // General format, no specific format needed
                        }
                        NumberFormat::Custom(s) => {
                            format_builder = format_builder.set_num_format(s);
                        }
                    }
                }

                // Apply text formatting
                if let Some(ref text_format) = format.text_format {
                    if text_format.bold {
                        format_builder = format_builder.set_bold();
                    }
                    if text_format.italic {
                        format_builder = format_builder.set_italic();
                    }
                    if text_format.underline {
                        format_builder =
                            format_builder.set_underline(rust_xlsxwriter::FormatUnderline::Single);
                    }
                    if let Some(ref font_color) = text_format.color {
                        if font_color.starts_with('#') && font_color.len() == 7 {
                            let r = u8::from_str_radix(&font_color[1..3], 16).unwrap_or(0);
                            let g = u8::from_str_radix(&font_color[3..5], 16).unwrap_or(0);
                            let b = u8::from_str_radix(&font_color[5..7], 16).unwrap_or(0);
                            let rgb_value = ((r as u32) << 16) + ((g as u32) << 8) + (b as u32);
                            format_builder = format_builder.set_font_color(Color::RGB(rgb_value));
                        }
                    }
                    if let Some(font_size) = text_format.font_size {
                        format_builder = format_builder.set_font_size(font_size as f64);
                    }
                    if let Some(ref font_family) = text_format.font_family {
                        format_builder = format_builder.set_font_name(font_family);
                    }
                }

                // Apply background
                if let Some(ref background) = format.background {
                    if background.starts_with('#') && background.len() == 7 {
                        let r = u8::from_str_radix(&background[1..3], 16).unwrap_or(255);
                        let g = u8::from_str_radix(&background[3..5], 16).unwrap_or(255);
                        let b = u8::from_str_radix(&background[5..7], 16).unwrap_or(255);
                        let rgb_value = ((r as u32) << 16) + ((g as u32) << 8) + (b as u32);
                        format_builder = format_builder.set_background_color(Color::RGB(rgb_value));
                    }
                }

                // Apply alignment
                if let Some(ref alignment) = format.alignment {
                    match alignment.horizontal {
                        HorizontalAlignment::Left => {
                            format_builder =
                                format_builder.set_align(rust_xlsxwriter::FormatAlign::Left)
                        }
                        HorizontalAlignment::Center => {
                            format_builder =
                                format_builder.set_align(rust_xlsxwriter::FormatAlign::Center)
                        }
                        HorizontalAlignment::Right => {
                            format_builder =
                                format_builder.set_align(rust_xlsxwriter::FormatAlign::Right)
                        }
                        HorizontalAlignment::Justify => {
                            format_builder =
                                format_builder.set_align(rust_xlsxwriter::FormatAlign::Justify)
                        }
                    }

                    match alignment.vertical {
                        VerticalAlignment::Top => {
                            format_builder =
                                format_builder.set_align(rust_xlsxwriter::FormatAlign::Top)
                        }
                        VerticalAlignment::Middle => {
                            format_builder =
                                format_builder.set_align(rust_xlsxwriter::FormatAlign::Center)
                        }
                        VerticalAlignment::Bottom => {
                            format_builder =
                                format_builder.set_align(rust_xlsxwriter::FormatAlign::Bottom)
                        }
                    }
                }

                // Apply borders
                if let Some(ref borders) = format.borders {
                    if let Some(ref top) = borders.top {
                        format_builder = format_builder.set_border_top(border_style_to_xlsx(top));
                        format_builder =
                            format_builder.set_border_top_color(border_color_to_xlsx(&top.color));
                    }
                    if let Some(ref right) = borders.right {
                        format_builder =
                            format_builder.set_border_right(border_style_to_xlsx(right));
                        format_builder = format_builder
                            .set_border_right_color(border_color_to_xlsx(&right.color));
                    }
                    if let Some(ref bottom) = borders.bottom {
                        format_builder =
                            format_builder.set_border_bottom(border_style_to_xlsx(bottom));
                        format_builder = format_builder
                            .set_border_bottom_color(border_color_to_xlsx(&bottom.color));
                    }
                    if let Some(ref left) = borders.left {
                        format_builder = format_builder.set_border_left(border_style_to_xlsx(left));
                        format_builder =
                            format_builder.set_border_left_color(border_color_to_xlsx(&left.color));
                    }
                }

                // For setting cell format in rust_xlsxwriter, we can use write_with_format
                if cell.is_formula {
                    let formula = rust_xlsxwriter::Formula::new(&cell.raw_value);
                    worksheet
                        .write_formula_with_format(
                            *row as u32,
                            *col as u16,
                            &formula,
                            &format_builder,
                        )
                        .map_err(|e| e.to_string())?;
                } else {
                    worksheet
                        .write_with_format(
                            *row as u32,
                            *col as u16,
                            &cell.display_value,
                            &format_builder,
                        )
                        .map_err(|e| e.to_string())?;
                }
            }
        }
    }

    xlsx_workbook.save(file_path).map_err(|e| e.to_string())?;
    Ok(())
}

fn border_style_to_xlsx(style: &BorderStyle) -> rust_xlsxwriter::FormatBorder {
    match style.style {
        LineStyle::Solid => rust_xlsxwriter::FormatBorder::Thin,
        LineStyle::Dashed => rust_xlsxwriter::FormatBorder::Dashed,
        LineStyle::Dotted => rust_xlsxwriter::FormatBorder::Dotted,
        LineStyle::Double => rust_xlsxwriter::FormatBorder::Double,
    }
}

fn border_color_to_xlsx(color: &str) -> Color {
    if color.starts_with('#') && color.len() == 7 {
        let r = u8::from_str_radix(&color[1..3], 16).unwrap_or(0);
        let g = u8::from_str_radix(&color[3..5], 16).unwrap_or(0);
        let b = u8::from_str_radix(&color[5..7], 16).unwrap_or(0);
        let rgb_value = ((r as u32) << 16) + ((g as u32) << 8) + (b as u32);
        Color::RGB(rgb_value)
    } else {
        Color::Black
    }
}

fn cell_to_string(cell: &DataType) -> String {
    match cell {
        DataType::Int(i) => i.to_string(),
        DataType::Float(f) => f.to_string(),
        DataType::String(s) => s.clone(),
        DataType::Bool(b) => b.to_string(),
        DataType::DateTime(dt) => dt.to_string(),
        DataType::Error(e) => format!("#ERROR: {}", e),
        DataType::Empty => String::new(),
        DataType::Duration(d) => d.to_string(),
        DataType::DateTimeIso(s) => s.clone(),
        DataType::DurationIso(s) => s.clone(),
    }
}

pub fn import_csv(file_path: &str, delimiter: Option<u8>) -> Result<DataWorkbook, String> {
    let delimiter = delimiter.unwrap_or(b',');

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .from_path(file_path)
        .map_err(|e| e.to_string())?;

    let mut cells = BTreeMap::new();
    let mut row_idx = 0;

    for result in reader.records() {
        let record = result.map_err(|e| e.to_string())?;
        for (col_idx, field) in record.iter().enumerate() {
            if !field.is_empty() {
                // Check if field starts with '=' to determine if it's a formula
                if field.starts_with('=') {
                    // It's a formula
                    let formula_str = field.to_string();
                    let formula_content = field[1..].to_string();

                    // Parse the formula to get AST
                    let mut parser = crate::formula::Parser::new(formula_content);
                    if let Ok(tokens) = parser.tokenize() {
                        let mut evaluator = crate::formula::Evaluator::new(tokens);

                        if let Ok(ast) = evaluator.parse() {
                            // For the import, we'll just set an empty display value initially
                            let cell = Cell::new_formula(formula_str, ast, String::new());
                            cells.insert((row_idx, col_idx), cell);
                        } else {
                            // If parsing fails, treat as a regular value
                            let cell = Cell::new_value(field.to_string());
                            cells.insert((row_idx, col_idx), cell);
                        }
                    } else {
                        let cell = Cell::new_value(field.to_string());
                        cells.insert((row_idx, col_idx), cell);
                    }
                } else {
                    // Regular value
                    let cell = Cell::new_value(field.to_string());
                    cells.insert((row_idx, col_idx), cell);
                }
            }
        }
        row_idx += 1;
    }

    let sheet = Sheet {
        id: "sheet1".to_string(),
        name: "CSV Import".to_string(),
        cells,
        row_count: 1000, // Default row count
        col_count: 26,   // Default column count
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
        pivot_tables: Vec::new(),
        tab_color: None,
        loaded: false,
        file_path: Some(file_path.to_string()),
        page_setup: PageSetup::default(),
        spill_ranges: std::collections::HashMap::new(),
    };

    Ok(DataWorkbook {
        sheets: vec![sheet],
        active_sheet: 0,
        named_ranges: HashMap::new(),
        undo_stack: Vec::new(),
        redo_stack: Vec::new(),
        hidden_sheets: std::collections::HashSet::new(),
    })
}

pub fn export_csv(
    workbook: &DataWorkbook,
    file_path: &str,
    delimiter: Option<u8>,
) -> Result<(), String> {
    let delimiter = delimiter.unwrap_or(b',');

    let mut writer = csv::WriterBuilder::new()
        .delimiter(delimiter)
        .from_path(file_path)
        .map_err(|e| e.to_string())?;

    if let Some(active_sheet) = workbook.sheets.get(workbook.active_sheet) {
        // Find max row and column to determine CSV size
        let max_row = active_sheet
            .cells
            .keys()
            .map(|(r, _)| r)
            .max()
            .cloned()
            .unwrap_or(0);
        let max_col = active_sheet
            .cells
            .keys()
            .map(|(_, c)| c)
            .max()
            .cloned()
            .unwrap_or(0);

        for row_idx in 0..=max_row {
            let mut row = Vec::new();
            for col_idx in 0..=max_col {
                let value = active_sheet
                    .cells
                    .get(&(row_idx, col_idx))
                    .map(|cell| cell.display_value.clone())
                    .unwrap_or_default();
                row.push(value);
            }
            writer.write_record(&row).map_err(|e| e.to_string())?;
        }
    }

    writer.flush().map_err(|e| e.to_string())?;
    Ok(())
}

// Native file format (.kss) implementation
// Version of the file format
const KSS_FILE_FORMAT_VERSION: &str = "1.0";

#[derive(Debug, Serialize, Deserialize)]
pub struct NativeWorkbookFormat {
    pub version: String,
    pub workbook: DataWorkbook,
    pub dependency_graph: DependencyGraph, // Save dependency graph state
    pub created_at: String,                // Timestamp when file was created
    pub modified_at: String,               // Timestamp when file was last modified
}

impl NativeWorkbookFormat {
    pub fn new(workbook: DataWorkbook, dependency_graph: DependencyGraph) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        NativeWorkbookFormat {
            version: KSS_FILE_FORMAT_VERSION.to_string(),
            workbook,
            dependency_graph,
            created_at: now.clone(),
            modified_at: now,
        }
    }

    /// Serialize workbook to native format
    pub fn serialize_to_file(&self, file_path: &str) -> Result<(), String> {
        let mut file = std::fs::File::create(file_path)
            .map_err(|e| format!("Failed to create file: {}", e))?;

        let serialized = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize workbook: {}", e))?;

        std::io::Write::write_all(&mut file, serialized.as_bytes())
            .map_err(|e| format!("Failed to write to file: {}", e))?;

        Ok(())
    }

    /// Deserialize workbook from native format
    pub fn deserialize_from_file(file_path: &str) -> Result<Self, String> {
        let mut file =
            std::fs::File::open(file_path).map_err(|e| format!("Failed to open file: {}", e))?;

        let mut contents = String::new();
        std::io::Read::read_to_string(&mut file, &mut contents)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        let native_format: NativeWorkbookFormat = serde_json::from_str(&contents)
            .map_err(|e| format!("Failed to deserialize workbook: {}", e))?;

        Ok(native_format)
    }

    /// Update the modified timestamp
    pub fn update_modified_timestamp(&mut self) {
        self.modified_at = chrono::Utc::now().to_rfc3339();
    }
}

/// Import/export functionality for the native .kss format
pub struct NativeFormatHandler;

impl NativeFormatHandler {
    /// Save workbook in native format
    pub fn save_native_format(
        workbook: &DataWorkbook,
        dependency_graph: &DependencyGraph,
        file_path: &str,
    ) -> Result<(), String> {
        let native_format = NativeWorkbookFormat::new(workbook.clone(), dependency_graph.clone());
        native_format.serialize_to_file(file_path)
    }

    /// Load workbook from native format
    pub fn load_native_format(file_path: &str) -> Result<(DataWorkbook, DependencyGraph), String> {
        let native_format = NativeWorkbookFormat::deserialize_from_file(file_path)?;

        // Update the modified timestamp before returning
        let mut nf = native_format;
        nf.update_modified_timestamp();

        Ok((nf.workbook, nf.dependency_graph))
    }
}

// Additional functionality for version history
#[derive(Debug, Serialize, Deserialize)]
pub struct VersionInfo {
    pub version_number: u32,
    pub timestamp: String,
    pub user: String,
    pub description: String,
}

pub struct VersionManager {
    versions_dir: String,
}

impl VersionManager {
    pub fn new(base_path: &str) -> Result<Self, String> {
        let versions_dir = format!("{}/.versions", base_path);

        // Create the versions directory if it doesn't exist
        std::fs::create_dir_all(&versions_dir)
            .map_err(|e| format!("Failed to create versions directory: {}", e))?;

        Ok(VersionManager { versions_dir })
    }

    pub fn save_version(
        &self,
        workbook: &DataWorkbook,
        dependency_graph: &DependencyGraph,
        description: &str,
    ) -> Result<u32, String> {
        // Get the next version number
        let version_number = self.get_next_version_number()?;

        // Create filename based on version number
        let filename = format!("{}/version_{}.kss", self.versions_dir, version_number);

        // Save the current workbook state
        let native_format = NativeWorkbookFormat::new(workbook.clone(), dependency_graph.clone());
        native_format.serialize_to_file(&filename)?;

        Ok(version_number)
    }

    pub fn get_version(
        &self,
        version_number: u32,
    ) -> Result<(DataWorkbook, DependencyGraph), String> {
        let filename = format!("{}/version_{}.kss", self.versions_dir, version_number);
        NativeFormatHandler::load_native_format(&filename)
    }

    pub fn list_versions(&self) -> Result<Vec<VersionInfo>, String> {
        let mut versions = Vec::new();

        // Scan the versions directory for .kss files
        for entry in std::fs::read_dir(&self.versions_dir)
            .map_err(|e| format!("Failed to read versions directory: {}", e))?
        {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "kss") {
                if let Some(stem) = path.file_stem() {
                    if let Some(stem_str) = stem.to_str() {
                        if stem_str.starts_with("version_") {
                            let version_str = stem_str.strip_prefix("version_").unwrap_or("");
                            if let Ok(version_num) = version_str.parse::<u32>() {
                                // For now, we'll create a basic version info
                                // In a more complete implementation, we could store metadata
                                versions.push(VersionInfo {
                                    version_number: version_num,
                                    timestamp: chrono::Utc::now().to_rfc3339(), // This would come from file metadata in a real implementation
                                    user: "unknown".to_string(),
                                    description: format!("Version {}", version_num),
                                });
                            }
                        }
                    }
                }
            }
        }

        versions.sort_by_key(|v| v.version_number);
        Ok(versions)
    }

    fn get_next_version_number(&self) -> Result<u32, String> {
        let mut max_version = 0;

        for entry in std::fs::read_dir(&self.versions_dir)
            .map_err(|e| format!("Failed to read versions directory: {}", e))?
        {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "kss") {
                if let Some(stem) = path.file_stem() {
                    if let Some(stem_str) = stem.to_str() {
                        if stem_str.starts_with("version_") {
                            let version_str = stem_str.strip_prefix("version_").unwrap_or("");
                            if let Ok(version_num) = version_str.parse::<u32>() {
                                if version_num > max_version {
                                    max_version = version_num;
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(max_version + 1)
    }
}
