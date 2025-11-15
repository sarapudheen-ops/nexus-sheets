use super::error::FormulaError;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct CellId {
    pub sheet: String,
    pub row: usize,
    pub col: usize,
}

impl CellId {
    #[allow(dead_code)]
    pub fn new(sheet: String, row: usize, col: usize) -> Self {
        CellId { sheet, row, col }
    }

    #[allow(dead_code)]
    pub fn from_a1(sheet: String, a1: &str) -> Result<Self, FormulaError> {
        let (col, row) = parse_cell_ref(a1)?;
        Ok(CellId { sheet, row, col })
    }

    #[allow(dead_code)]
    pub fn to_a1(&self) -> String {
        format!("{}{}", col_to_letter(self.col), self.row)
    }
}

/// Dependency graph for tracking cell relationships
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyGraph {
    /// Cell -> Cells it depends on
    dependencies: HashMap<CellId, HashSet<CellId>>,
    /// Cell -> Cells that depend on it
    dependents: HashMap<CellId, HashSet<CellId>>,
    /// Cached topological order
    topo_order: Vec<CellId>,
    /// Flag to indicate if topo_order needs recalculation
    dirty: bool,
}

impl DependencyGraph {
    pub fn new() -> Self {
        DependencyGraph {
            dependencies: HashMap::new(),
            dependents: HashMap::new(),
            topo_order: Vec::new(),
            dirty: true,
        }
    }

    /// Add a dependency: cell depends on dependency
    pub fn add_dependency(&mut self, cell: CellId, dependency: CellId) {
        self.dependencies
            .entry(cell.clone())
            .or_insert_with(HashSet::new)
            .insert(dependency.clone());

        self.dependents
            .entry(dependency)
            .or_insert_with(HashSet::new)
            .insert(cell);

        self.dirty = true;
    }

    /// Remove all dependencies for a cell
    #[allow(dead_code)]
    pub fn remove_cell(&mut self, cell: &CellId) {
        // Remove from dependencies
        if let Some(deps) = self.dependencies.remove(cell) {
            for dep in deps {
                if let Some(dependents) = self.dependents.get_mut(&dep) {
                    dependents.remove(cell);
                }
            }
        }

        // Remove from dependents
        if let Some(deps) = self.dependents.remove(cell) {
            for dep in deps {
                if let Some(dependencies) = self.dependencies.get_mut(&dep) {
                    dependencies.remove(cell);
                }
            }
        }

        self.dirty = true;
    }

    /// Update dependencies for a cell
    pub fn update_dependencies(&mut self, cell: CellId, new_deps: HashSet<CellId>) {
        self.remove_cell(&cell);
        for dep in new_deps {
            self.add_dependency(cell.clone(), dep);
        }
    }

    /// Get all cells that depend on the given cell
    pub fn get_dependents(&self, cell: &CellId) -> HashSet<CellId> {
        self.dependents.get(cell).cloned().unwrap_or_default()
    }

    /// Get all cells that the given cell depends on
    #[allow(dead_code)]
    pub fn get_dependencies(&self, cell: &CellId) -> HashSet<CellId> {
        self.dependencies.get(cell).cloned().unwrap_or_default()
    }

    /// Detect if adding a dependency would create a cycle
    #[allow(dead_code)]
    pub fn would_create_cycle(&self, from: &CellId, to: &CellId) -> bool {
        if from == to {
            return true;
        }

        let mut visited = HashSet::new();
        let mut stack = vec![to.clone()];

        while let Some(current) = stack.pop() {
            if current == *from {
                return true;
            }

            if visited.insert(current.clone()) {
                if let Some(deps) = self.dependents.get(&current) {
                    for dep in deps {
                        stack.push(dep.clone());
                    }
                }
            }
        }

        false
    }

    /// Perform topological sort using Kahn's algorithm
    /// Returns cells in order they should be calculated
    #[allow(dead_code)]
    pub fn topological_sort(&mut self) -> Result<Vec<CellId>, FormulaError> {
        if !self.dirty && !self.topo_order.is_empty() {
            return Ok(self.topo_order.clone());
        }

        let mut in_degree: HashMap<CellId, usize> = HashMap::new();
        let mut result = Vec::new();
        let mut queue = VecDeque::new();

        // Calculate in-degrees
        for cell in self.dependencies.keys() {
            in_degree.entry(cell.clone()).or_insert(0);
        }

        for (_, deps) in &self.dependencies {
            for dep in deps {
                *in_degree.entry(dep.clone()).or_insert(0) += 1;
            }
        }

        // Add cells with no dependencies to queue
        for (cell, &degree) in &in_degree {
            if degree == 0 {
                queue.push_back(cell.clone());
            }
        }

        // Process queue
        while let Some(cell) = queue.pop_front() {
            result.push(cell.clone());

            if let Some(dependents) = self.dependents.get(&cell) {
                for dependent in dependents {
                    if let Some(degree) = in_degree.get_mut(dependent) {
                        *degree -= 1;
                        if *degree == 0 {
                            queue.push_back(dependent.clone());
                        }
                    }
                }
            }
        }

        // Check for cycles
        if result.len() != in_degree.len() {
            return Err(FormulaError::CircularRef);
        }

        self.topo_order = result.clone();
        self.dirty = false;

        Ok(result)
    }

    /// Get all cells affected by a change to the given cell
    #[allow(dead_code)]
    pub fn get_affected_cells(&self, cell: &CellId) -> HashSet<CellId> {
        let mut affected = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(cell.clone());

        while let Some(current) = queue.pop_front() {
            if let Some(dependents) = self.dependents.get(&current) {
                for dependent in dependents {
                    if affected.insert(dependent.clone()) {
                        queue.push_back(dependent.clone());
                    }
                }
            }
        }

        affected
    }
}

/// Parse cell reference like "A1" into (col, row)
pub fn parse_cell_ref(cell_ref: &str) -> Result<(usize, usize), FormulaError> {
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
            return Err(FormulaError::InvalidRef);
        }
    }

    if col_str.is_empty() || row_str.is_empty() {
        return Err(FormulaError::InvalidRef);
    }

    let col = letter_to_col(&col_str)?;
    let row = row_str
        .parse::<usize>()
        .map_err(|_| FormulaError::InvalidRef)?;

    Ok((col, row))
}

/// Convert column letter(s) to column index (0-based)
pub fn letter_to_col(letters: &str) -> Result<usize, FormulaError> {
    let mut col = 0;
    for ch in letters.chars() {
        if !ch.is_ascii_alphabetic() {
            return Err(FormulaError::InvalidRef);
        }
        col = col * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1);
    }
    Ok(col - 1)
}

/// Convert column index (0-based) to column letter(s)
pub fn col_to_letter(col: usize) -> String {
    let mut result = String::new();
    let mut col = col + 1;

    while col > 0 {
        col -= 1;
        result.insert(0, (b'A' + (col % 26) as u8) as char);
        col /= 26;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cell_ref() {
        assert_eq!(parse_cell_ref("A1").unwrap(), (0, 1));
        assert_eq!(parse_cell_ref("B2").unwrap(), (1, 2));
        assert_eq!(parse_cell_ref("Z10").unwrap(), (25, 10));
        assert_eq!(parse_cell_ref("AA1").unwrap(), (26, 1));
        assert_eq!(parse_cell_ref("$A$1").unwrap(), (0, 1));
        assert_eq!(parse_cell_ref("$B2").unwrap(), (1, 2));
        assert_eq!(parse_cell_ref("C$3").unwrap(), (2, 3));
    }

    #[test]
    fn test_letter_to_col() {
        assert_eq!(letter_to_col("A").unwrap(), 0);
        assert_eq!(letter_to_col("B").unwrap(), 1);
        assert_eq!(letter_to_col("Z").unwrap(), 25);
        assert_eq!(letter_to_col("AA").unwrap(), 26);
        assert_eq!(letter_to_col("AB").unwrap(), 27);
        assert_eq!(letter_to_col("AZ").unwrap(), 51);
        assert_eq!(letter_to_col("BA").unwrap(), 52);
    }

    #[test]
    fn test_col_to_letter() {
        assert_eq!(col_to_letter(0), "A");
        assert_eq!(col_to_letter(1), "B");
        assert_eq!(col_to_letter(25), "Z");
        assert_eq!(col_to_letter(26), "AA");
        assert_eq!(col_to_letter(27), "AB");
        assert_eq!(col_to_letter(51), "AZ");
        assert_eq!(col_to_letter(52), "BA");
    }

    #[test]
    fn test_cycle_detection() {
        let mut graph = DependencyGraph::new();
        let a1 = CellId::new("Sheet1".to_string(), 1, 0);
        let b1 = CellId::new("Sheet1".to_string(), 1, 1);
        let c1 = CellId::new("Sheet1".to_string(), 1, 2);

        // A1 -> B1 -> C1
        graph.add_dependency(b1.clone(), a1.clone());
        graph.add_dependency(c1.clone(), b1.clone());

        // Check if C1 -> A1 would create a cycle
        assert!(graph.would_create_cycle(&c1, &a1));
        assert!(!graph.would_create_cycle(&a1, &c1));
    }

    #[test]
    fn test_topological_sort() {
        // Test simple dependency chain
        let mut graph = DependencyGraph::new();
        let a1 = CellId::new("Sheet1".to_string(), 1, 0);
        let b1 = CellId::new("Sheet1".to_string(), 1, 1);
        let c1 = CellId::new("Sheet1".to_string(), 1, 2);

        // A1 -> B1 -> C1
        graph.add_dependency(b1.clone(), a1.clone());
        graph.add_dependency(c1.clone(), b1.clone());

        let order = graph.topological_sort().unwrap();
        
        // A1 should come before B1, B1 before C1
        let a1_pos = order.iter().position(|c| c == &a1).unwrap();
        let b1_pos = order.iter().position(|c| c == &b1).unwrap();
        let c1_pos = order.iter().position(|c| c == &c1).unwrap();

        assert!(a1_pos < b1_pos);
        assert!(b1_pos < c1_pos);

        // Test circular reference
        let mut graph = DependencyGraph::new();
        let a1 = CellId::new("Sheet1".to_string(), 1, 0);
        let b1 = CellId::new("Sheet1".to_string(), 1, 1);
        let c1 = CellId::new("Sheet1".to_string(), 1, 2);

        // Create a cycle: A1 -> B1 -> C1 -> A1
        graph.add_dependency(b1.clone(), a1.clone());
        graph.add_dependency(c1.clone(), b1.clone());
        graph.add_dependency(a1.clone(), c1.clone());

        // Should detect the cycle
        assert!(graph.topological_sort().is_err());
    }
}
