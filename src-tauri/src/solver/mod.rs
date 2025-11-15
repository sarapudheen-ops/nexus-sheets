pub mod linear;
pub mod nonlinear;
pub mod evolutionary;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Optimization solver for What-If analysis and Goal Seek
pub struct Solver {
    config: SolverConfig,
}

impl Solver {
    pub fn new(config: SolverConfig) -> Self {
        Solver { config }
    }

    /// Solve the optimization problem
    pub fn solve(&mut self) -> Result<SolverResult, String> {
        match self.config.method {
            SolverMethod::Simplex => self.solve_simplex(),
            SolverMethod::GRGNonlinear => self.solve_grg_nonlinear(),
            SolverMethod::Evolutionary => self.solve_evolutionary(),
        }
    }

    fn solve_simplex(&mut self) -> Result<SolverResult, String> {
        // Linear programming using Simplex method
        let solver = linear::SimplexSolver::new(&self.config)?;
        solver.solve()
    }

    fn solve_grg_nonlinear(&mut self) -> Result<SolverResult, String> {
        // Nonlinear optimization using Generalized Reduced Gradient
        let solver = nonlinear::GRGSolver::new(&self.config)?;
        solver.solve()
    }

    fn solve_evolutionary(&mut self) -> Result<SolverResult, String> {
        // Genetic algorithm for complex problems
        let solver = evolutionary::GeneticSolver::new(&self.config)?;
        solver.solve()
    }

    /// Goal seek - find input to achieve target output
    pub fn goal_seek(
        set_cell: (String, usize, usize),
        to_value: f64,
        by_changing_cell: (String, usize, usize),
    ) -> Result<f64, String> {
        // Use Newton-Raphson or bisection method
        let mut current_value = 0.0;
        let mut iteration = 0;
        let max_iterations = 100;
        let tolerance = 0.0001;

        while iteration < max_iterations {
            // TODO: Evaluate current value and adjust
            iteration += 1;
            
            // Placeholder: would calculate derivative and adjust
            if (current_value - to_value).abs() < tolerance {
                return Ok(current_value);
            }
        }

        Err("Goal seek did not converge".to_string())
    }
}

/// Solver configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolverConfig {
    pub objective_cell: CellReference,
    pub objective: SolverObjective,
    pub variable_cells: Vec<CellReference>,
    pub constraints: Vec<SolverConstraint>,
    pub method: SolverMethod,
    pub max_iterations: usize,
    pub precision: f64,
    pub max_time_seconds: u64,
}

impl Default for SolverConfig {
    fn default() -> Self {
        SolverConfig {
            objective_cell: CellReference::default(),
            objective: SolverObjective::Maximize,
            variable_cells: Vec::new(),
            constraints: Vec::new(),
            method: SolverMethod::Simplex,
            max_iterations: 1000,
            precision: 0.000001,
            max_time_seconds: 60,
        }
    }
}

/// Cell reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellReference {
    pub sheet: String,
    pub row: usize,
    pub col: usize,
}

impl Default for CellReference {
    fn default() -> Self {
        CellReference {
            sheet: String::new(),
            row: 0,
            col: 0,
        }
    }
}

/// Solver objective
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SolverObjective {
    Minimize,
    Maximize,
    ValueOf(f64),
}

/// Solver constraint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolverConstraint {
    pub cell: CellReference,
    pub operator: ConstraintOperator,
    pub value: f64,
}

/// Constraint operators
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConstraintOperator {
    LessThanOrEqual,
    Equal,
    GreaterThanOrEqual,
    Integer,
    Binary,
}

/// Solver methods
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SolverMethod {
    Simplex,        // Linear programming
    GRGNonlinear,   // Generalized Reduced Gradient for nonlinear
    Evolutionary,   // Genetic algorithm for non-smooth problems
}

/// Solver result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolverResult {
    pub success: bool,
    pub objective_value: f64,
    pub variable_values: HashMap<CellReference, f64>,
    pub iterations: usize,
    pub execution_time_ms: u64,
    pub message: String,
}

impl std::hash::Hash for CellReference {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.sheet.hash(state);
        self.row.hash(state);
        self.col.hash(state);
    }
}

impl PartialEq for CellReference {
    fn eq(&self, other: &Self) -> bool {
        self.sheet == other.sheet && self.row == other.row && self.col == other.col
    }
}

impl Eq for CellReference {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solver_config_default() {
        let config = SolverConfig::default();
        assert_eq!(config.max_iterations, 1000);
        assert_eq!(config.precision, 0.000001);
    }

    #[test]
    fn test_constraint_creation() {
        let constraint = SolverConstraint {
            cell: CellReference {
                sheet: "Sheet1".to_string(),
                row: 0,
                col: 0,
            },
            operator: ConstraintOperator::GreaterThanOrEqual,
            value: 0.0,
        };
        
        assert_eq!(constraint.cell.sheet, "Sheet1");
    }
}
