/* AI Generated */

use exb::*;

fn parse_error(input: &str) -> Error {
    match tokenize(input).and_then(|tokens| build(tokens).map(|_| ())) {
        Ok(_) => panic!("Expected parsing error for {input:?}"),
        Err(err) => err,
    }
}

fn validate_error(input: &str) -> Error {
    let (expr, _) = build(tokenize(input).unwrap()).unwrap();
    let solver = SimpleSolver::new();

    expr.validate(&solver).unwrap_err()
}

// --------------------------------------------------
// Tokenizer and parser errors
// --------------------------------------------------

#[test]
fn tokenizer_errors() {
    let err = parse_error("2 @ 3");

    assert!(matches!(&err, Error::Syntax(_)));

    let message = err.render("2 @ 3");
    assert!(message.contains("syntax error"));
    assert!(message.contains("2 @ 3"));
    assert!(message.contains("^"));
}

#[test]
fn syntax_errors() {
    for input in ["", "2 +", "* 3", "(2 + 3", "2 + 3)"] {
        let err = parse_error(input);

        assert!(matches!(&err, Error::SyntaxExpFound(_, _)));
    }
}

#[test]
fn unexpected_trailing_tokens() {
    let err = parse_error("2 3");

    assert!(matches!(err, Error::SyntaxExpFound("binary operator", _)));
}

// --------------------------------------------------
// Validation errors
// --------------------------------------------------

#[test]
fn unknown_function() {
    let err = validate_error("unknown_func(1)");

    assert!(matches!(&err, Error::UnknownFunction(_)));

    let message = err.render("unknown_func(1)");
    assert!(message.contains("Unknown Function"));
    assert!(message.contains("unknown_func(1)"));
    assert!(message.contains("^"));
}

#[test]
fn invalid_function_parameters() {
    for input in ["sin()", "sin(1, 2)", "min(1)", "max(1, 2, 3)"] {
        let err = validate_error(input);

        assert!(matches!(&err, Error::Parameters(_)));

        let message = err.render(input);
        assert!(message.contains("does not match the function signature"));
        assert!(message.contains("^"));
    }
}

// --------------------------------------------------
// Evaluation errors
// --------------------------------------------------

#[test]
fn unknown_variable() {
    let input = "unknown + 1";

    let (expr, _) = build(tokenize(input).unwrap()).unwrap();
    let solver = SimpleSolver::new();
    let vars = std::collections::HashMap::new();
    let env = SimpleEnvironment::new(&vars);

    let err = expr.solve(&solver, &env).unwrap_err();

    assert!(matches!(&err, Error::UnknownIdentifier(..)));
    assert!(err.render(input).contains(input));
}

// --------------------------------------------------
// Error formatting
// --------------------------------------------------

#[test]
fn formatting_syntax_error() {
    let err = parse_error("2 + * 3");

    let message = err.render("2 + * 3");

    assert!(message.contains("syntax error"));
    assert!(message.contains("2 + * 3"));
    assert!(message.contains("^"));
}

#[test]
fn formatting_unknown_error() {
    let err = Error::Unknown;

    assert_eq!(err.to_string(), "Unknown error occured");
}
