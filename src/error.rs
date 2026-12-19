use crate::{TokenKind, tokenizer::Token};
use std::fmt;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Unknown,
    Syntax(Vec<(&'static str, Token)>), // thrown by tokenizer
    SyntaxExpFound(&'static str, Token),
    UnknownOperator(Token),
    UnknownIdentifier(Token),
    UnknownFunction(Token),
    Parameters(Token),
}

impl Error {
    /// Concise message. Carries no source text, so it is safe to use from
    /// `Display`, `?`, `anyhow`, etc.
    pub fn message(&self) -> String {
        match self {
            Error::Unknown => "Unknown error occured".to_owned(),

            Error::Syntax(errs) => errs
                .iter()
                .map(|(msg, _)| format!("syntax error: {msg}"))
                .collect::<Vec<_>>()
                .join("; "),

            Error::SyntaxExpFound(exp, found) => {
                let found = if matches!(found.kind, TokenKind::Invalid) {
                    "Nothing".to_owned()
                } else {
                    found.literal.clone()
                };
                format!("syntax error: Expected {exp} found {found}")
            }

            Error::UnknownOperator(tok) => format!("error: Unknown Operator `{}`", tok.literal),
            Error::UnknownIdentifier(tok) => format!("error: Unknown Identifier `{}`", tok.literal),
            Error::UnknownFunction(tok) => format!("error: Unknown Function `{}`", tok.literal),
            Error::Parameters(tok) => {
                format!(
                    "error: {} does not match the function signature",
                    tok.literal
                )
            }
        }
    }

    /// Caret-annotated message. The caller owns the source, so it is passed
    /// here only when the error is rendered.
    pub fn render(&self, inp: &str) -> String {
        match self {
            Error::Unknown => self.message(),

            Error::Syntax(errs) => errs
                .iter()
                .map(|(msg, tok)| {
                    format!("syntax error: {msg}\n  | {inp}\n  | {}", pointer(inp, tok))
                })
                .collect::<Vec<_>>()
                .join("\n"),

            Error::SyntaxExpFound(exp, found) => {
                if matches!(found.kind, TokenKind::Invalid) {
                    format!(
                        "syntax error: Expected {exp} found Nothing\n  | {inp}\n  | {}{}",
                        " ".repeat(inp.chars().count()),
                        "^^^"
                    )
                } else {
                    format!(
                        "syntax error: Expected {exp} found {}\n  | {inp}\n  | {}",
                        found.literal,
                        pointer(inp, found)
                    )
                }
            }

            Error::UnknownOperator(tok) => format!(
                "error: Unknown Operator\n  | {inp}\n  | {}",
                pointer(inp, tok)
            ),
            Error::UnknownIdentifier(tok) => format!(
                "error: Unknown Identifier\n  | {inp}\n  | {}",
                pointer(inp, tok)
            ),
            Error::UnknownFunction(tok) => format!(
                "error: Unknown Function\n  | {inp}\n  | {}",
                pointer(inp, tok)
            ),
            Error::Parameters(tok) => format!(
                "error: {} does not match the function signature\n  | {inp}\n  | {}\nLook at the implementation of the function",
                tok.literal,
                pointer(inp, tok)
            ),
        }
    }
}

/// Builds the `^^^` row for `tok`, counting columns in chars so multi-byte
/// input stays aligned.
fn pointer(inp: &str, tok: &Token) -> String {
    let start = tok.coord.min(inp.len());
    let end = start.saturating_add(tok.literal.len()).min(inp.len());

    let col = inp.char_indices().take_while(|(i, _)| *i < start).count();
    let width = inp
        .char_indices()
        .filter(|(i, _)| *i >= start && *i < end)
        .count()
        .max(1);

    format!("{}{}", " ".repeat(col), "^".repeat(width))
}

impl std::error::Error for Error {}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

#[cfg(test)]
mod tests {
    /* AI Generated */
    use super::*;
    use crate::tokenizer::Token;

    fn tok(kind: TokenKind, literal: &str, coord: usize) -> Token {
        Token {
            coord,
            kind,
            literal: literal.into(),
        }
    }

    #[test]
    fn syntax_error_formatting() {
        let err = Error::SyntaxExpFound("expression", tok(TokenKind::Mul, "*", 4));

        assert_eq!(err.to_string(), "syntax error: Expected expression found *");
        assert_eq!(
            err.render("2 + * 3"),
            "syntax error: Expected expression found *\n  \
             | 2 + * 3\n  \
             |     ^"
        );
    }

    #[test]
    fn unexpected_end_formatting() {
        let err = Error::SyntaxExpFound("expression", Token::default());

        assert_eq!(
            err.to_string(),
            "syntax error: Expected expression found Nothing"
        );
        assert_eq!(
            err.render("2 +"),
            "syntax error: Expected expression found Nothing\n  \
             | 2 +\n  \
             |    ^^^"
        );
    }

    #[test]
    fn unknown_error_formatting() {
        let err = Error::Unknown;

        assert_eq!(err.to_string(), "Unknown error occured");
        assert_eq!(err.render("anything"), "Unknown error occured");
    }

    #[test]
    fn tokenizer_error_formatting() {
        let err = Error::Syntax(vec![(
            "Unknown token found",
            tok(TokenKind::Invalid, "@", 4),
        )]);

        assert_eq!(err.to_string(), "syntax error: Unknown token found");
        assert_eq!(
            err.render("2 + @"),
            "syntax error: Unknown token found\n  \
             | 2 + @\n  \
             |     ^"
        );
    }

    #[test]
    fn multiple_syntax_errors() {
        let err = Error::Syntax(vec![
            ("Unknown token found", tok(TokenKind::Invalid, "@", 0)),
            ("Unknown token found", tok(TokenKind::Invalid, "$", 2)),
        ]);

        assert_eq!(
            err.to_string(),
            "syntax error: Unknown token found; syntax error: Unknown token found"
        );
        assert_eq!(err.render("@ $").matches("syntax error").count(), 2);
    }

    #[test]
    fn unicode_columns() {
        // 'π' is two bytes but one column, so '@' starts at byte 5, column 4.
        let err = Error::Syntax(vec![(
            "Unknown token found",
            tok(TokenKind::Invalid, "@", 5),
        )]);

        assert_eq!(
            err.render("π + @"),
            "syntax error: Unknown token found\n  \
             | π + @\n  \
             |     ^"
        );
    }

    #[test]
    fn unknown_identifier_formatting() {
        let err = Error::UnknownIdentifier(tok(TokenKind::Identifier, "z", 0));

        assert_eq!(err.to_string(), "error: Unknown Identifier `z`");
        assert_eq!(
            err.render("z + 1"),
            "error: Unknown Identifier\n  \
             | z + 1\n  \
             | ^"
        );
    }
}
