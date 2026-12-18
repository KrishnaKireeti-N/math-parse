use crate::{TokenKind, tokenizer::Token};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub inp: String,
    pub kind: ErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    Unknown,
    Syntax(Vec<(&'static str, Token)>), // thrown by tokenizer
    SyntaxExpFound(&'static str, Token),
    UnknownOperator(Token),
    UnknownIdentifier(Token),
    UnknownFunction(Token),
    Parameters(Token),
}
impl From<Error> for ErrorKind {
    fn from(value: Error) -> Self {
        value.kind
    }
}
impl std::error::Error for Error {}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let inp = &self.inp;
        match &self.kind {
            ErrorKind::Unknown => write!(f, "Unknown error occured"),
            ErrorKind::Syntax(errs) => {
                //
                let errs: Vec<String> = errs
                    .iter()
                    .map(|(err, tok)| {
                        let pointer =
                            format!("{}{}", " ".repeat(tok.coord), "^".repeat(tok.literal.len()));
                        format!("syntax error: {}\n  | {}\n  | {}", err, inp, pointer)
                    })
                    .collect();
                let err = errs.join("\n");
                write!(f, "{}", err)
            }
            ErrorKind::SyntaxExpFound(exp, found) => {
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
                write!(
                    f,
                    "syntax error: Expected {} found {}\n  | {}\n  | {}",
                    exp, found, inp, pointer
                )
            }
            ErrorKind::UnknownOperator(op) => {
                let pointer = format!("{}{}", " ".repeat(op.coord), "^".repeat(op.literal.len()));
                write!(f, "error: Unknown Operator\n  | {}\n  | {}", inp, pointer)
            }
            ErrorKind::UnknownIdentifier(c) => {
                let pointer = format!("{}{}", " ".repeat(c.coord), "^".repeat(c.literal.len()));
                write!(f, "error: Unknown Identifier\n  | {}\n  | {}", inp, pointer)
            }
            ErrorKind::UnknownFunction(func) => {
                let pointer = format!(
                    "{}{}",
                    " ".repeat(func.coord),
                    "^".repeat(func.literal.len())
                );
                write!(f, "error: Unknown Function\n  | {}\n  | {}", inp, pointer)
            }
            ErrorKind::Parameters(func) => {
                let pointer = format!(
                    "{}{}",
                    " ".repeat(func.coord),
                    "^".repeat(func.literal.len())
                );
                write!(
                    f,
                    "error: {} does not match the function signature\n  | {}\n  | {}\nLook at the implementation of the function",
                    func.literal, inp, pointer
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /* AI Generated */
    use super::*;
    use crate::tokenizer::Token;

    #[test]
    fn syntax_error_formatting() {
        let err = Error {
            inp: "2 + * 3".into(),
            kind: ErrorKind::SyntaxExpFound(
                "expression",
                Token {
                    kind: TokenKind::Mul,
                    literal: "*".into(),
                    coord: 4,
                },
            ),
        };

        assert_eq!(
            err.to_string(),
            "syntax error: Expected expression found *\n  \
             | 2 + * 3\n  \
             |     ^"
        );
    }

    #[test]
    fn unexpected_end_formatting() {
        let err = Error {
            inp: "2 +".into(),
            kind: ErrorKind::SyntaxExpFound("expression", Token::default()),
        };

        assert_eq!(
            err.to_string(),
            "syntax error: Expected expression found Nothing\n  \
             | 2 +\n  \
             |    ^^^"
        );
    }

    #[test]
    fn unknown_error_formatting() {
        let err = Error {
            inp: "anything".into(),
            kind: ErrorKind::Unknown,
        };

        assert_eq!(err.to_string(), "Unknown error occured");
    }
}
