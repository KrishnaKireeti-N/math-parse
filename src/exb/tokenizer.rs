use crate::exb::error::*;

// TODO: implement a Tokenizer and split responsibilites

#[derive(Debug, Default, Clone)]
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
    Not,
    Modulo,
}

#[derive(Debug, Default, Clone)]
pub struct Token {
    pub(crate) coord: usize, // start of the token (inp is single line)

    pub kind: TokenKind,
    pub literal: String,
}

pub fn tokenize(inp: &str) -> Result<Vec<Token>, Error> {
    let mut tokens = Vec::<Token>::with_capacity(inp.len());
    let mut errors = Vec::<String>::with_capacity(2);

    let mut chars = inp.char_indices().peekable();

    while let Some((curr, c)) = chars.next() {
        if c.is_whitespace() {
            continue;
        }

        // Number / Decimal
        if c.is_ascii_digit() || c == '.' {
            let start = curr;
            let mut literal = String::from(c);
            let mut has_decimal = 0;

            while let Some(&(_, c)) = chars.peek() {
                if c.is_ascii_digit() {
                    literal.push(c);
                    chars.next();
                } else if c == '.' {
                    has_decimal += 1;
                    literal.push(c);
                    chars.next();
                } else {
                    break;
                }
            }

            if literal == "." || has_decimal > 1 {
                let etok = Token {
                    coord: curr,
                    kind: TokenKind::Invalid,
                    literal: String::from(literal),
                };
                errors.push(_format_err(etok, inp, "invalid number format"));
                continue;
            }

            tokens.push(Token {
                coord: start,
                kind: TokenKind::Literal,
                literal: literal,
            });

            continue;
        }

        // Operators
        let kind = match c {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Mul,
            '/' => TokenKind::Div,
            '(' => TokenKind::LeftParan,
            ')' => TokenKind::RightParan,
            '|' => TokenKind::Pipe,
            '&' => TokenKind::Bitand,
            '^' => TokenKind::Bitxor,
            '!' => TokenKind::Not,
            '%' => TokenKind::Modulo,
            _ => {
                let etok = Token {
                    coord: curr,
                    kind: TokenKind::Invalid,
                    literal: String::from(c),
                };
                errors.push(_format_err(etok, inp, "Unknown symbol found"));
                TokenKind::Literal
            }
        };

        tokens.push(Token {
            coord: curr,
            kind: kind,
            literal: String::from(c),
        });
    }

    if errors.is_empty() {
        Ok(tokens)
    } else {
        Err(Error::Syntax(errors))
    }
}

fn _format_err(tok: Token, inp: &str, message: &str) -> String {
    let pointer = format!("{}{}", " ".repeat(tok.coord), "^".repeat(tok.literal.len()));

    format!("syntax error: {}\n  | {}\n  | {}", message, inp, pointer)
}
