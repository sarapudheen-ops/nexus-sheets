use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FormulaError {
    DivByZero,
    InvalidRef,
    ValueError,
    CircularRef,
    SpillError,
    NameError,
    NumError,
    NA,
    ParseError(String),
    InternalError(String),
}

impl FormulaError {
    pub fn parse<T: Into<String>>(message: T) -> Self {
        FormulaError::ParseError(message.into())
    }

    pub fn internal<T: Into<String>>(message: T) -> Self {
        FormulaError::InternalError(message.into())
    }
}

impl fmt::Display for FormulaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormulaError::DivByZero => write!(f, "#DIV/0!"),
            FormulaError::InvalidRef => write!(f, "#REF!"),
            FormulaError::ValueError => write!(f, "#VALUE!"),
            FormulaError::CircularRef => write!(f, "#CIRC!"),
            FormulaError::SpillError => write!(f, "#SPILL!"),
            FormulaError::NameError => write!(f, "#NAME?"),
            FormulaError::NumError => write!(f, "#NUM!"),
            FormulaError::NA => write!(f, "#N/A"),
            FormulaError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            FormulaError::InternalError(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for FormulaError {}
