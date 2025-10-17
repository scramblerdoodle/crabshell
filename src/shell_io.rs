use std::fmt;

enum ParseState {
    Normal,
    SingleQuote,
    DoubleQuote,
}

pub struct ArgParser {
    state: ParseState,
    current_token: String,
    tokens: Vec<String>,
    escape: bool,
}

#[derive(Debug)]
pub enum ParseError {
    UnclosedQuote,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Unclosed quote")
    }
}

impl ArgParser {
    pub fn new() -> Self {
        Self {
            state: ParseState::Normal,
            current_token: String::new(),
            tokens: Vec::new(),
            escape: false,
        }
    }

    pub fn parse(&mut self, input: &str) -> Result<Vec<String>, ParseError> {
        for c in input.chars() {
            if self.escape && !matches!(self.state, ParseState::DoubleQuote) {
                self.escape = false;
                self.current_token.push(c);
            } else {
                match self.state {
                    ParseState::Normal => match c {
                        '\'' => self.state = ParseState::SingleQuote,
                        '"' => self.state = ParseState::DoubleQuote,
                        ' ' | '\t' | '\n' => self.push_token_if_nonempty(),
                        '\\' => self.escape = true,
                        _ => self.current_token.push(c),
                    },
                    ParseState::SingleQuote => match c {
                        '\'' => self.state = ParseState::Normal,
                        _ => self.current_token.push(c),
                    },
                    ParseState::DoubleQuote => match c {
                        '"' => {
                            if self.escape {
                                self.escape = false;
                                self.current_token.push(c)
                            } else {
                                self.state = ParseState::Normal
                            }
                        }
                        '\\' => {
                            if self.escape {
                                self.escape = false;
                                self.current_token.push(c)
                            } else {
                                self.escape = true
                            }
                        }
                        _ => {
                            if self.escape {
                                self.escape = false;
                                self.current_token.push('\\');
                            }
                            self.current_token.push(c)
                        }
                    },
                }
            }
        }

        if matches!(self.state, ParseState::SingleQuote)
            || matches!(self.state, ParseState::DoubleQuote)
        {
            // TODO: add specific parsing error here
            return Err(ParseError::UnclosedQuote);
        }
        self.push_token_if_nonempty();

        Ok(std::mem::take(&mut self.tokens))
    }

    fn push_token_if_nonempty(&mut self) {
        if !self.current_token.is_empty() {
            self.tokens.push(std::mem::take(&mut self.current_token));
        }
    }
}
