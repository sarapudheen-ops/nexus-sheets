use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FormulaError {
    DivByZero,           // #DIV/0!
    InvalidRef,          // #REF!
    ValueError,          // #VALUE!
    CircularRef,         // #CIRC!
    SpillError,          // #SPILL!
    NameError,           // #NAME?
    NumError,            // #NUM!
    NA,                  // #N/A
    ParseError(String),
}

impl fmt::Display for FormulaError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FormulaError::DivByZero => write!(f, "#DIV/0!"),
            FormulaError::InvalidRef => write!(f, "#REF!"),
            FormulaError::ValueError => write!(f, "#VALUE!"),
            FormulaError::CircularRef => write!(f, "#CIRC!"),
            FormulaError::SpillError => write!(f, "#SPILL!"),
            FormulaError::NameError => write!(f, "#NAME?"),
            FormulaError::NumError => write!(f, "#NUM!"),
            FormulaError::NA => write!(f, "#N/A"),
            FormulaError::ParseError(msg) => write!(f, "Parse Error: {}", msg),
        }
    }
}

impl std::error::Error for FormulaError {}
