use crate::exb::{TokenKind, tokenizer::Token};

pub enum Error {
    Unknown,
    Syntax(Vec<String>),
    SyntaxExpFound(String, Token),
    UnsupportedOperator(Token),
}
impl Error {
    pub fn string(&self, inp: &str) -> String {
        match self {
            Error::Unknown => format!("Unknown error occured"),
            Error::Syntax(errs) => errs.join("\n"), // thrown by tokenizer
            Error::SyntaxExpFound(exp, found) => {
                let (pointer, found) = if matches!(found.kind, TokenKind::Invalid) {
                    (format!("{}{}", " ".repeat(inp.len() + 1), "^^^"), "Nothing")
                } else {
                    (
                        format!(
                            "{}{}",
                            " ".repeat(found.coord),
                            "^".repeat(found.literal.len())
                        ),
                        found.literal.as_str(),
                    )
                };
                format!(
                    "syntax error: Expected {} found {}\n  | {}\n  | {}",
                    exp, found, inp, pointer
                )
            }
            Error::UnsupportedOperator(op) => {
                let pointer = format!("{}{}", " ".repeat(op.coord), "^".repeat(op.literal.len()));
                format!("error: Unsupported Operator\n  | {}\n  | {}", inp, pointer)
            }
        }
    }
}
