use serde::{Deserialize, Serialize};

/// Hierarchy for drill-down analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hierarchy {
    pub id: String,
    pub name: String,
    pub table: String,
    pub levels: Vec<HierarchyLevel>,
    pub is_visible: bool,
}

impl Hierarchy {
    pub fn new(name: String, table: String) -> Self {
        Hierarchy {
            id: format!("{}_{}", table, name),
            name,
            table,
            levels: Vec::new(),
            is_visible: true,
        }
    }

    pub fn add_level(&mut self, level: HierarchyLevel) {
        self.levels.push(level);
    }

    pub fn level_count(&self) -> usize {
        self.levels.len()
    }
}

/// Individual level in a hierarchy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HierarchyLevel {
    pub name: String,
    pub column: String,
    pub ordinal: usize,
}

impl HierarchyLevel {
    pub fn new(name: String, column: String, ordinal: usize) -> Self {
        HierarchyLevel {
            name,
            column,
            ordinal,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hierarchy_creation() {
        let mut hierarchy = Hierarchy::new("Geography".to_string(), "Locations".to_string());
        
        hierarchy.add_level(HierarchyLevel::new("Country".to_string(), "Country".to_string(), 0));
        hierarchy.add_level(HierarchyLevel::new("State".to_string(), "State".to_string(), 1));
        hierarchy.add_level(HierarchyLevel::new("City".to_string(), "City".to_string(), 2));
        
        assert_eq!(hierarchy.level_count(), 3);
    }
}
