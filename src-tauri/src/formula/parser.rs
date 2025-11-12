use super::error::FormulaError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Number(f64),
    String(String),
    Identifier(String),
    Function(String),
    CellRef(CellReference),
    SheetCellRef(String, CellReference), // Sheet name + cell reference like Sheet1!A1
    Range(CellReference, CellReference),
    SheetRange(String, CellReference, CellReference), // Sheet name + range like Sheet1!A1:B10
    Operator(Operator),
    LeftParen,
    RightParen,
    LeftBrace,  // {
    RightBrace, // }
    Comma,
    Semicolon, // ; used to separate rows in 2D arrays
    Colon,
    EOF,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Operator {
    // Arithmetic
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
    Percent,
    // Comparison
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    // Logical (will be handled as functions: AND, OR, NOT)
    // String concatenation
    Concat,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CellReference {
    pub col: String,
    pub row: String,
    pub col_absolute: bool,
    pub row_absolute: bool,
}

impl CellReference {
    pub fn new(col: String, row: String, col_absolute: bool, row_absolute: bool) -> Self {
        CellReference {
            col,
            row,
            col_absolute,
            row_absolute,
        }
    }

    pub fn to_string(&self) -> String {
        format!(
            "{}{}{}{}",
            if self.col_absolute { "$" } else { "" },
            self.col,
            if self.row_absolute { "$" } else { "" },
            self.row
        )
    }

    pub fn from_string(s: &str) -> Result<Self, FormulaError> {
        let mut col = String::new();
        let mut row = String::new();
        let mut col_absolute = false;
        let mut row_absolute = false;
        let mut chars = s.chars().peekable();

        // Check for column absolute reference
        if chars.peek() == Some(&'$') {
            col_absolute = true;
            chars.next();
        }

        // Read column letters
        while let Some(&ch) = chars.peek() {
            if ch.is_ascii_alphabetic() {
                col.push(ch.to_ascii_uppercase());
                chars.next();
            } else {
                break;
            }
        }

        // Check for row absolute reference
        if chars.peek() == Some(&'$') {
            row_absolute = true;
            chars.next();
        }

        // Read row numbers
        while let Some(&ch) = chars.peek() {
            if ch.is_numeric() {
                row.push(ch);
                chars.next();
            } else {
                break;
            }
        }

        if col.is_empty() || row.is_empty() {
            return Err(FormulaError::InvalidRef);
        }

        Ok(CellReference {
            col,
            row,
            col_absolute,
            row_absolute,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub position: usize,
}

pub struct Parser {
    input: String,
    position: usize,
    current_char: Option<char>,
}

impl Parser {
    pub fn new(input: String) -> Self {
        let current_char = input.chars().next();
        Parser {
            input,
            position: 0,
            current_char,
        }
    }

    fn advance(&mut self) {
        self.position += 1;
        self.current_char = self.input.chars().nth(self.position);
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_number(&mut self) -> Result<f64, FormulaError> {
        let start = self.position;
        let mut has_dot = false;

        while let Some(ch) = self.current_char {
            if ch.is_numeric() {
                self.advance();
            } else if ch == '.' && !has_dot {
                has_dot = true;
                self.advance();
            } else {
                break;
            }
        }

        self.input[start..self.position]
            .parse::<f64>()
            .map_err(|_| FormulaError::ParseError("Invalid number".to_string()))
    }

    fn read_identifier(&mut self) -> String {
        let start = self.position;

        while let Some(ch) = self.current_char {
            if ch.is_alphanumeric() || ch == '_' {
                self.advance();
            } else {
                break;
            }
        }

        self.input[start..self.position].to_string()
    }

    fn read_cell_reference(&mut self) -> Result<CellReference, FormulaError> {
        let start = self.position;
        let mut col_absolute = false;
        let mut row_absolute = false;

        // Check for column absolute reference
        if self.current_char == Some('$') {
            col_absolute = true;
            self.advance();
        }

        // Read column letters
        let col_start = self.position;
        while let Some(ch) = self.current_char {
            if ch.is_ascii_alphabetic() {
                self.advance();
            } else {
                break;
            }
        }

        if self.position == col_start {
            return Err(FormulaError::ParseError(
                "Expected column letter".to_string(),
            ));
        }

        let col = self.input[col_start..self.position].to_uppercase();

        // Check for row absolute reference
        if self.current_char == Some('$') {
            row_absolute = true;
            self.advance();
        }

        // Read row numbers
        let row_start = self.position;
        while let Some(ch) = self.current_char {
            if ch.is_numeric() {
                self.advance();
            } else {
                break;
            }
        }

        if self.position == row_start {
            return Err(FormulaError::ParseError("Expected row number".to_string()));
        }

        let row = self.input[row_start..self.position].to_string();

        Ok(CellReference::new(col, row, col_absolute, row_absolute))
    }

    fn read_string(&mut self) -> Result<String, FormulaError> {
        self.advance(); // skip opening quote
        let start = self.position;

        while let Some(ch) = self.current_char {
            if ch == '"' {
                let result = self.input[start..self.position].to_string();
                self.advance(); // skip closing quote
                return Ok(result);
            }
            self.advance();
        }

        Err(FormulaError::ParseError("Unterminated string".to_string()))
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, FormulaError> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.current_char {
            self.skip_whitespace();

            if self.current_char.is_none() {
                break;
            }

            let ch = self.current_char.unwrap();
            let pos = self.position;

            match ch {
                '0'..='9' => {
                    let num = self.read_number()?;
                    tokens.push(Token {
                        token_type: TokenType::Number(num),
                        position: pos,
                    });
                }
                '"' => {
                    let s = self.read_string()?;
                    tokens.push(Token {
                        token_type: TokenType::String(s),
                        position: pos,
                    });
                }
                'A'..='Z' | 'a'..='z' => {
                    let ident = self.read_identifier();

                    // Check for sheet reference (e.g., Sheet1!A1 or 'Sheet Name'!A1)
                    if self.current_char == Some('!') {
                        self.advance(); // consume '!'

                        // Read the cell reference part (e.g., A1)
                        let cell_part = self.read_identifier();

                        if self.is_cell_ref(&cell_part) {
                            let cell_ref = CellReference::from_string(&cell_part)?;
                            tokens.push(Token {
                                token_type: TokenType::SheetCellRef(ident, cell_ref),
                                position: pos,
                            });
                        } else {
                            // Check if this is a range like Sheet1!A1:B10
                            if self.current_char == Some(':') {
                                self.advance(); // consume ':'
                                let range_part = self.read_identifier();

                                if self.is_cell_ref(&range_part) {
                                    let start_ref = CellReference::from_string(&cell_part)?;
                                    let end_ref = CellReference::from_string(&range_part)?;
                                    tokens.push(Token {
                                        token_type: TokenType::SheetRange(
                                            ident, start_ref, end_ref,
                                        ),
                                        position: pos,
                                    });
                                } else {
                                    return Err(FormulaError::ParseError(format!(
                                        "Invalid range end: {}",
                                        range_part
                                    )));
                                }
                            } else {
                                return Err(FormulaError::ParseError(format!(
                                    "Invalid cell reference after sheet: {}",
                                    cell_part
                                )));
                            }
                        }
                    }
                    // Check if it's a standard cell reference (e.g., A1, B10)
                    else if self.is_cell_ref(&ident) {
                        let cell_ref = CellReference::from_string(&ident)?;
                        tokens.push(Token {
                            token_type: TokenType::CellRef(cell_ref),
                            position: pos,
                        });
                    } else if self.current_char == Some('(') {
                        tokens.push(Token {
                            token_type: TokenType::Function(ident.to_uppercase()),
                            position: pos,
                        });
                    } else {
                        tokens.push(Token {
                            token_type: TokenType::Identifier(ident),
                            position: pos,
                        });
                    }
                }
                '$' => {
                    // Absolute cell reference
                    let cell_ref = self.read_cell_reference()?;
                    tokens.push(Token {
                        token_type: TokenType::CellRef(cell_ref),
                        position: pos,
                    });
                }
                '+' => {
                    tokens.push(Token {
                        token_type: TokenType::Operator(Operator::Add),
                        position: pos,
                    });
                    self.advance();
                }
                '-' => {
                    tokens.push(Token {
                        token_type: TokenType::Operator(Operator::Subtract),
                        position: pos,
                    });
                    self.advance();
                }
                '*' => {
                    tokens.push(Token {
                        token_type: TokenType::Operator(Operator::Multiply),
                        position: pos,
                    });
                    self.advance();
                }
                '/' => {
                    tokens.push(Token {
                        token_type: TokenType::Operator(Operator::Divide),
                        position: pos,
                    });
                    self.advance();
                }
                '^' => {
                    tokens.push(Token {
                        token_type: TokenType::Operator(Operator::Power),
                        position: pos,
                    });
                    self.advance();
                }
                '%' => {
                    tokens.push(Token {
                        token_type: TokenType::Operator(Operator::Percent),
                        position: pos,
                    });
                    self.advance();
                }
                '=' => {
                    tokens.push(Token {
                        token_type: TokenType::Operator(Operator::Equal),
                        position: pos,
                    });
                    self.advance();
                }
                '<' => {
                    self.advance();
                    if self.current_char == Some('=') {
                        tokens.push(Token {
                            token_type: TokenType::Operator(Operator::LessThanOrEqual),
                            position: pos,
                        });
                        self.advance();
                    } else if self.current_char == Some('>') {
                        tokens.push(Token {
                            token_type: TokenType::Operator(Operator::NotEqual),
                            position: pos,
                        });
                        self.advance();
                    } else {
                        tokens.push(Token {
                            token_type: TokenType::Operator(Operator::LessThan),
                            position: pos,
                        });
                    }
                }
                '>' => {
                    self.advance();
                    if self.current_char == Some('=') {
                        tokens.push(Token {
                            token_type: TokenType::Operator(Operator::GreaterThanOrEqual),
                            position: pos,
                        });
                        self.advance();
                    } else {
                        tokens.push(Token {
                            token_type: TokenType::Operator(Operator::GreaterThan),
                            position: pos,
                        });
                    }
                }
                '&' => {
                    tokens.push(Token {
                        token_type: TokenType::Operator(Operator::Concat),
                        position: pos,
                    });
                    self.advance();
                }
                '(' => {
                    tokens.push(Token {
                        token_type: TokenType::LeftParen,
                        position: pos,
                    });
                    self.advance();
                }
                ')' => {
                    tokens.push(Token {
                        token_type: TokenType::RightParen,
                        position: pos,
                    });
                    self.advance();
                }
                ',' => {
                    tokens.push(Token {
                        token_type: TokenType::Comma,
                        position: pos,
                    });
                    self.advance();
                }
                ':' => {
                    tokens.push(Token {
                        token_type: TokenType::Colon,
                        position: pos,
                    });
                    self.advance();
                }
                '{' => {
                    tokens.push(Token {
                        token_type: TokenType::LeftBrace,
                        position: pos,
                    });
                    self.advance();
                }
                '}' => {
                    tokens.push(Token {
                        token_type: TokenType::RightBrace,
                        position: pos,
                    });
                    self.advance();
                }
                ';' => {
                    tokens.push(Token {
                        token_type: TokenType::Semicolon,
                        position: pos,
                    });
                    self.advance();
                }
                _ => {
                    return Err(FormulaError::ParseError(format!(
                        "Unexpected character: {}",
                        ch
                    )));
                }
            }
        }

        tokens.push(Token {
            token_type: TokenType::EOF,
            position: self.position,
        });

        Ok(tokens)
    }

    fn is_cell_ref(&self, s: &str) -> bool {
        if s.is_empty() {
            return false;
        }

        let mut chars = s.chars();
        let first = chars.next().unwrap();

        if !first.is_ascii_uppercase() {
            return false;
        }

        // Check if remaining chars are uppercase letters followed by digits
        let mut has_digit = false;
        for ch in chars {
            if ch.is_ascii_uppercase() && has_digit {
                return false;
            }
            if ch.is_numeric() {
                has_digit = true;
            } else if !ch.is_ascii_uppercase() {
                return false;
            }
        }

        has_digit
    }
}
