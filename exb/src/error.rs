use crate::{TokenKind, tokenizer::Token};

#[derive(Debug)]
pub enum Error {
    Unknown,
    Syntax(Vec<(&'static str, Token)>), // thrown by tokenizer
    SyntaxExpFound(&'static str, Token),
    UnknownOperator(Token),
    UnknownConstant(Token),
    UnknownFunction(Token),
    Parameters(Token),
}
impl Error {
    pub fn string(&self, inp: &str) -> String {
        match self {
            Error::Unknown => "Unknown error occured".to_owned(),
            Error::Syntax(errs) => {
                //
                let errs: Vec<String> = errs
                    .iter()
                    .map(|(err, tok)| {
                        let pointer =
                            format!("{}{}", " ".repeat(tok.coord), "^".repeat(tok.literal.len()));
                        format!("syntax error: {}\n  | {}\n  | {}", err, inp, pointer)
                    })
                    .collect();
                errs.join("\n")
            }
            Error::SyntaxExpFound(exp, found) => {
                let (pointer, found) = if matches!(found.kind, TokenKind::Invalid) {
                    (format!("{}{}", " ".repeat(inp.len()), "^^^"), "Nothing")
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
            Error::UnknownOperator(op) => {
                let pointer = format!("{}{}", " ".repeat(op.coord), "^".repeat(op.literal.len()));
                format!("error: Unknown Operator\n  | {}\n  | {}", inp, pointer)
            }
            Error::UnknownConstant(c) => {
                let pointer = format!("{}{}", " ".repeat(c.coord), "^".repeat(c.literal.len()));
                format!("error: Unknown Constant\n  | {}\n  | {}", inp, pointer)
            }
            Error::UnknownFunction(func) => {
                let pointer = format!(
                    "{}{}",
                    " ".repeat(func.coord),
                    "^".repeat(func.literal.len())
                );
                format!("error: Unknown Function\n  | {}\n  | {}", inp, pointer)
            }
            Error::Parameters(func) => {
                let pointer = format!(
                    "{}{}",
                    " ".repeat(func.coord),
                    "^".repeat(func.literal.len())
                );
                format!(
                    "error: {} does not match the function signature\n  | {}\n  | {}\nLook at the implementation of the function",
                    func.literal, inp, pointer
                )
            }
        }
    }
}
