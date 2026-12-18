use std::{iter::Peekable, str::CharIndices};

use crate::error::*;

#[derive(Hash, Eq, PartialEq, Debug, Default, Clone)]
pub enum TokenKind {
    #[default]
    Invalid,
    Literal,
    LeftParan,
    RightParan,
    Plus,
    Minus,
    Mul,
    Div,
    Pipe,
    Bitand,
    Bitxor,
    Bitnot,
    Modulo,
    Power,
    Identifier,
    Comma,
}

#[derive(Hash, Eq, PartialEq, Debug, Default, Clone)]
pub struct Token {
    pub(crate) coord: usize, // start of the token (inp is single line)

    pub kind: TokenKind,
    pub literal: String,
}

pub fn tokenize(inp: &str) -> Result<Vec<Token>, Error> {
    let mut tokens = Vec::with_capacity(inp.chars().count());
    let mut errors = Vec::with_capacity(2);
    let mut tkz = Tokenizer {
        chars: inp.char_indices().peekable(),
        curr: 0,
    };

    while let Some(c) = tkz.next() {
        if c.is_whitespace() {
            continue;
        }

        match tkz._match_literal(c) {
            Ok(Some(tok)) => {
                tokens.push(tok);
                continue;
            }
            Err(e) => {
                errors.push(e);
                continue;
            }
            Ok(None) => {}
        }

        match tkz._match_operator(c) {
            Ok(Some(tok)) => {
                tokens.push(tok);
                continue;
            }
            Err(e) => {
                errors.push(e);
                continue;
            }
            Ok(None) => {}
        }

        match tkz._match_identifier(c) {
            Ok(Some(tok)) => {
                tokens.push(tok);
                continue;
            }
            Err(e) => {
                errors.push(e);
                continue;
            }
            Ok(None) => {}
        }

        let etok = Token {
            coord: tkz.curr,
            kind: TokenKind::Invalid,
            literal: c.to_string(),
        };
        errors.push(("Unknown token found", etok));
    }

    if errors.is_empty() {
        Ok(tokens)
    } else {
        Err(Error {
            inp: inp.to_string(),
            kind: ErrorKind::Syntax(errors),
        })
    }
}

pub struct Tokenizer<'a> {
    chars: Peekable<CharIndices<'a>>,
    curr: usize,
}
impl<'a> Tokenizer<'a> {
    fn peek(&mut self) -> Option<&char> {
        if let Some((_, ret)) = self.chars.peek() {
            Some(ret)
        } else {
            None
        }
    }

    fn next(&mut self) -> Option<char> {
        if let Some((curr, ret)) = self.chars.next() {
            self.curr = curr;
            Some(ret)
        } else {
            None
        }
    }

    fn _match_literal(&mut self, c: char) -> Result<Option<Token>, (&'static str, Token)> {
        if c.is_ascii_digit() || c == '.' {
            let mut literal = c.to_string();
            let mut has_decimal = 0;

            let coord = self.curr;
            while let Some(&c) = self.peek() {
                if c.is_ascii_digit() {
                    literal.push(c);
                    self.next();
                } else if c == '.' {
                    has_decimal += 1;
                    literal.push(c);
                    self.next();
                } else {
                    break;
                }
            }

            if literal == "." || has_decimal > 1 {
                let etok = Token {
                    coord,
                    kind: TokenKind::Invalid,
                    literal,
                };
                Err(("invalid number format", etok))
            } else {
                Ok(Some(Token {
                    coord,
                    kind: TokenKind::Literal,
                    literal,
                }))
            }
        } else {
            Ok(None)
        }
    }

    fn _match_operator(&mut self, c: char) -> Result<Option<Token>, (&'static str, Token)> {
        let coord = self.curr;
        let mut literal = String::with_capacity(2);
        literal.push(c);
        let kind = match c {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => {
                if let Some(&t) = self.peek()
                    && t == '*'
                {
                    literal.push(self.next().unwrap());
                    TokenKind::Power
                } else {
                    TokenKind::Mul
                }
            }
            '/' => TokenKind::Div,
            '(' => TokenKind::LeftParan,
            ')' => TokenKind::RightParan,
            '|' => TokenKind::Pipe,
            '&' => TokenKind::Bitand,
            '^' => TokenKind::Bitxor,
            '!' => TokenKind::Bitnot,
            '%' => TokenKind::Modulo,
            ',' => TokenKind::Comma,
            _ => return Ok(None),
        };

        Ok(Some(Token {
            coord,
            kind,
            literal,
        }))
    }

    fn _match_identifier(&mut self, c: char) -> Result<Option<Token>, (&'static str, Token)> {
        if c.is_alphabetic() || c == '_' {
            let coord = self.curr;
            let mut literal = String::with_capacity(3);
            literal.push(c);
            while let Some(&c) = self.peek() {
                if c.is_alphanumeric() || c == '_' {
                    literal.push(c);
                    self.next();
                } else {
                    break;
                }
            }
            Ok(Some(Token {
                coord,
                kind: TokenKind::Identifier,
                literal,
            }))
        } else {
            Ok(None)
        }
    }
}
