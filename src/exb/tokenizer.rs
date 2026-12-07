use crate::exb::error::*;

// TODO: implement a Tokenizer and split responsibilites

pub type Number = f64;

#[derive(Debug, Default)]
pub enum TokenKind {
    #[default]
    Invalid,
    LeftParan,
    RightParan,
    Number,
    Plus,
    Minus,
    Mul,
    Div,
    Modulo,
}

#[derive(Debug, Default)]
pub struct Token {
    coord: usize, // start of the token (inp is single line)

    pub kind: TokenKind,
    pub literal: String,
}

pub type Tokens = Vec<Token>;

pub fn tokenize(inp: &str) -> Result<Tokens, Error> {
    let mut tokens = Tokens::new();
    tokens.reserve(inp.len());

    let mut chars = inp.char_indices().peekable();
    let mut err_occured = false;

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
                err_occured = true;
                continue;
            }

            tokens.push(Token {
                coord: start,
                kind: TokenKind::Number,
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
            '%' => TokenKind::Modulo,
            _ => {
                err_occured = true;
                TokenKind::Number
            }
        };

        tokens.push(Token {
            coord: curr,
            kind,
            literal: String::from(c),
        });
    }

    if err_occured {
        Err(Error::InvalidSyntax)
    } else {
        Ok(tokens)
    }
}
