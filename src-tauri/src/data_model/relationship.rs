use serde::{Deserialize, Serialize};

/// Relationship between two tables
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub id: String,
    pub from_table: String,
    pub from_column: String,
    pub to_table: String,
    pub to_column: String,
    pub cardinality: Cardinality,
    pub cross_filter_direction: CrossFilterDirection,
    pub active: bool,
}

impl Relationship {
    pub fn new(
        from_table: String,
        from_column: String,
        to_table: String,
        to_column: String,
    ) -> Self {
        let id = format!("{}[{}]->{}[{}]", from_table, from_column, to_table, to_column);
        
        Relationship {
            id,
            from_table,
            from_column,
            to_table,
            to_column,
            cardinality: Cardinality::ManyToOne,
            cross_filter_direction: CrossFilterDirection::Single,
            active: true,
        }
    }

    pub fn with_cardinality(mut self, cardinality: Cardinality) -> Self {
        self.cardinality = cardinality;
        self
    }

    pub fn with_cross_filter(mut self, direction: CrossFilterDirection) -> Self {
        self.cross_filter_direction = direction;
        self
    }

    pub fn is_many_to_many(&self) -> bool {
        matches!(self.cardinality, Cardinality::ManyToMany)
    }

    pub fn is_bidirectional(&self) -> bool {
        matches!(self.cross_filter_direction, CrossFilterDirection::Both)
    }
}

/// Relationship cardinality
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Cardinality {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}

/// Cross-filter direction
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CrossFilterDirection {
    Single,  // Filters flow one direction
    Both,    // Filters flow both directions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_relationship_creation() {
        let rel = Relationship::new(
            "Orders".to_string(),
            "CustomerID".to_string(),
            "Customers".to_string(),
            "ID".to_string(),
        );
        
        assert_eq!(rel.from_table, "Orders");
        assert_eq!(rel.to_table, "Customers");
        assert!(rel.active);
    }

    #[test]
    fn test_relationship_fluent_api() {
        let rel = Relationship::new(
            "Orders".to_string(),
            "ProductID".to_string(),
            "Products".to_string(),
            "ID".to_string(),
        )
        .with_cardinality(Cardinality::ManyToMany)
        .with_cross_filter(CrossFilterDirection::Both);
        
        assert!(rel.is_many_to_many());
        assert!(rel.is_bidirectional());
    }
}
