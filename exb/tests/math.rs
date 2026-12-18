use std::collections::{HashMap, HashSet};

use exb::{consts::*, *};

// --------------------------------------------------
// Helpers
// --------------------------------------------------

fn parse(input: &str) -> Result<(Box<dyn Expr>, std::collections::HashSet<String>), Error> {
    build(input, tokenize(input)?)
}

fn evaluate(input: &str, vars: &HashMap<String, Number>) -> Result<Number, Error> {
    let (expr, _) = parse(input)?;

    let solver = SimpleSolver::new(input);
    let env = SimpleEnvironment::new(vars);

    expr.validate(&solver)?;
    expr.solve(&solver, &env)
}

fn assert_eval(input: &str, expected: Number) {
    let actual = evaluate(input, &HashMap::new()).unwrap();

    assert!(
        (actual - expected).abs() < 1e-10,
        "{input}: expected {expected}, got {actual}"
    );
}

fn assert_parse_error(input: &str) {
    assert!(parse(input).is_err(), "Expected error for {input:?}");
}

// --------------------------------------------------
// Arithmetic and precedence
// --------------------------------------------------

#[test]
fn arithmetic() {
    assert_eval("2 + 3", 5.0);
    assert_eval("10 - 4", 6.0);
    assert_eval("3 * 4", 12.0);
    assert_eval("20 / 4", 5.0);
    assert_eval("10 % 3", 1.0);
    assert_eval("3.5 + 2.5", 6.0);
}

#[test]
fn arithmetic_precedence() {
    assert_eval("2 + 3 * 4", 14.0);
    assert_eval("2 * 3 + 4", 10.0);
    assert_eval("2 + 3 * 4 - 5", 9.0);
    assert_eval("20 / 5 * 2", 8.0);
    assert_eval("20 / (5 * 2)", 2.0);
    assert_eval("2 + 3 * (4 - 1)", 11.0);
}

#[test]
fn associativity() {
    assert_eval("10 - 5 - 2", 3.0);
    assert_eval("20 / 5 / 2", 2.0);
    assert_eval("2 ** 3 ** 2", 512.0);
    assert_eval("2 ** 3 * 2", 16.0);
}

// --------------------------------------------------
// Exponentiation and unary operators
// --------------------------------------------------

#[test]
fn exponentiation() {
    assert_eval("2 ** 3", 8.0);
    assert_eval("3 ** 2", 9.0);
    assert_eval("2 ** 0", 1.0);
    assert_eval("2 ** 3 ** 2", 512.0);
    assert_eval("(-2) ** 2", 4.0);
    assert_eval("(-2) ** 3", -8.0);
}

#[test]
fn unary_operators() {
    assert_eval("-5", -5.0);
    assert_eval("--5", 5.0);
    assert_eval("---5", -5.0);
    assert_eval("-(2 + 3)", -5.0);
    assert_eval("2 * -3", -6.0);
    assert_eval("2 * (-3 + 1)", -4.0);
}

#[test]
fn unary_exponentiation_precedence() {
    assert_eval("-2 ** 2", -4.0);
    assert_eval("(-2) ** 2", 4.0);
    assert_eval("-(2 ** 2)", -4.0);
    assert_eval("2 ** -2", 0.25);
    assert_eval("2 ** -2 ** 2", 0.0625);
}

// --------------------------------------------------
// Bitwise operators
// --------------------------------------------------

#[test]
fn bitwise_operators() {
    assert_eval("5 & 3", 1.0);
    assert_eval("5 | 3", 7.0);
    assert_eval("5 ^ 3", 6.0);
}

#[test]
fn bitwise_precedence() {
    // & has higher precedence than ^
    assert_eval("1 ^ 3 & 1", 0.0);

    // ^ has higher precedence than |
    assert_eval("1 | 2 ^ 3", 0.0);

    // & has higher precedence than |
    assert_eval("4 | 1 & 2", 4.0);

    // Parentheses override precedence
    assert_eval("(4 | 1) & 2", 0.0);

    // All three operators together
    assert_eval("1 | 2 ^ 3 & 1", 3.0);
}

// --------------------------------------------------
// Constants and functions
// --------------------------------------------------

#[test]
fn constants() {
    assert_eval("pi", std::f64::consts::PI);
    assert_eval("e", std::f64::consts::E);
    assert_eval("2 * pi", 2.0 * std::f64::consts::PI);
    assert_eval("ln(e)", 1.0);
}

#[test]
fn single_argument_functions() {
    assert_eval("sin(0)", 0.0);
    assert_eval("cos(0)", 1.0);
    assert_eval("tan(0)", 0.0);
    assert_eval("abs(-5)", 5.0);
    assert_eval("floor(3.8)", 3.0);
    assert_eval("ceil(3.2)", 4.0);
    assert_eval("trunc(3.8)", 3.0);
    assert_eval("ln(e)", 1.0);
    assert_eval("log2(8)", 3.0);
    assert_eval("log10(100)", 2.0);
}

#[test]
fn two_argument_functions() {
    assert_eval("min(2, 5)", 2.0);
    assert_eval("max(2, 5)", 5.0);
    assert_eval("log(8, 2)", 3.0);
}

#[test]
fn nested_functions() {
    assert_eval("abs(min(-5, 3))", 5.0);
    assert_eval("max(2, min(10, 5))", 5.0);
    assert_eval("abs(sin(0)) + cos(0)", 1.0);
    assert_eval("max(abs(-10), min(5, 3))", 10.0);
}

// --------------------------------------------------
// Variables and environments
// --------------------------------------------------

#[test]
fn variable_evaluation() {
    let vars = HashMap::from([("x".to_string(), 10.0), ("y".to_string(), 5.0)]);

    assert_eq!(evaluate("x + y", &vars).unwrap(), 15.0);
    assert_eq!(evaluate("x * y", &vars).unwrap(), 50.0);
    assert_eq!(evaluate("x ** 2", &vars).unwrap(), 100.0);
}

#[test]
fn variable_collection() {
    let (_, vars) = parse("x + y * x").unwrap();

    assert_eq!(vars.len(), 2);
    assert!(vars.contains("x"));
    assert!(vars.contains("y"));
}

#[test]
fn variables_inside_functions() {
    let (_, vars) = parse("max(x, min(y, z))").unwrap();

    assert_eq!(vars.len(), 3);
    assert!(vars.contains("x"));
    assert!(vars.contains("y"));
    assert!(vars.contains("z"));
}

#[test]
fn reuse_expression_with_different_environments() {
    let input = "x * 2 + offset";

    let (expr, _) = parse(input).unwrap();
    let solver = SimpleSolver::new(input);

    let vars1 = HashMap::from([("x".to_string(), 5.0), ("offset".to_string(), 1.0)]);

    let vars2 = HashMap::from([("x".to_string(), 10.0), ("offset".to_string(), 3.0)]);

    let env1 = SimpleEnvironment::new(&vars1);
    let env2 = SimpleEnvironment::new(&vars2);

    expr.validate(&solver).unwrap();

    assert_eq!(expr.solve(&solver, &env1).unwrap(), 11.0);
    assert_eq!(expr.solve(&solver, &env2).unwrap(), 23.0);
}

// --------------------------------------------------
// Validation
// --------------------------------------------------

#[test]
fn invalid_function_arguments() {
    for input in ["sin()", "sin(1, 2)", "min(1)", "max(1, 2, 3)"] {
        let (expr, _) = parse(input).unwrap();
        let solver = SimpleSolver::new(input);

        assert!(
            matches!(
                expr.validate(&solver),
                Err(Error {
                    kind: ErrorKind::Parameters(_),
                    ..
                })
            ),
            "Expected parameter error for {input}"
        );
    }
}

#[test]
fn unknown_function() {
    let input = "unknown_func(1)";

    let (expr, _) = parse(input).unwrap();
    let solver = SimpleSolver::new(input);

    println!("{}", expr);
    assert!(matches!(
        expr.validate(&solver),
        Err(Error {
            kind: ErrorKind::UnknownFunction(_),
            ..
        })
    ));
}

// --------------------------------------------------
// Syntax errors
// --------------------------------------------------

#[test]
fn malformed_expressions() {
    for input in [
        "", "2 +", "* 3", "(2 + 3", "2 + 3)", "2 **", "2 + * 3", "min(1,)", "min(,1)", "2 3",
    ] {
        assert_parse_error(input);
    }
}
