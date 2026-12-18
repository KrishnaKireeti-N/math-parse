use crate::{consts::*, error::*, tokenizer::Token, tokenizer::TokenKind};

use std::{
    collections::{HashMap, HashSet},
    fmt,
    iter::Peekable,
};

// TODO: less type constraint on Operators, so have Operators<T>
//       but this is debatable because currently there is a lot of fn
//       pointer indirection which will just eat performance

pub trait Solver: fmt::Debug {
    fn match_binop(&self, k: &TokenKind) -> BinOperator<Number>;
    fn match_unop(&self, k: &TokenKind) -> UnOperator<Number>;
    fn match_constants(&self, c: &str) -> Constant<Number>;
    fn match_func1(&self, f: &str) -> Func1<Number>;
    fn match_func2(&self, f: &str) -> Func2<Number>;

    // for error handling
    fn _get_inp(&self) -> &str;
}

#[derive(Debug)]
pub struct SimpleSolver<'a> {
    inp: &'a str,
}
impl<'a> SimpleSolver<'a> {
    pub fn new(inp: &'a str) -> Self {
        Self { inp }
    }
}
impl Solver for SimpleSolver<'_> {
    #[inline]
    fn match_binop(&self, k: &TokenKind) -> BinOperator<Number> {
        match k {
            TokenKind::Plus => ADD,
            TokenKind::Minus => SUB,
            TokenKind::Mul => MUL,
            TokenKind::Div => DIV,
            TokenKind::Modulo => MOD,
            TokenKind::Pipe => BITOR,
            TokenKind::Bitand => BITAND,
            TokenKind::Bitxor => XOR,
            TokenKind::Power => POW,
            _ => None,
        }
    }

    #[inline]
    fn match_unop(&self, k: &TokenKind) -> UnOperator<Number> {
        match k {
            TokenKind::Minus => NEG,
            TokenKind::Bitnot => NOT,
            TokenKind::Plus => POS,
            _ => None,
        }
    }

    #[inline]
    fn match_constants(&self, c: &str) -> Constant<Number> {
        match c {
            "pi" => Some(std::f64::consts::PI),
            "e" => Some(std::f64::consts::E),
            "inf" => Some(f64::INFINITY),
            _ => None,
        }
    }

    #[inline]
    fn match_func1(&self, f: &str) -> Func1<Number> {
        match f {
            "sin" => SIN,
            "cos" => COS,
            "tan" => TAN,
            "abs" => ABS,
            "floor" => FLOOR,
            "ceil" => CEIL,
            "trunc" => TRUNC,
            "ln" => LN,
            "log2" => LOG2,
            "log10" => LOG10,
            _ => None,
        }
    }

    #[inline]
    fn match_func2(&self, f: &str) -> Func2<Number> {
        match f {
            "min" => MIN,
            "max" => MAX,
            "log" => LOG,
            _ => None,
        }
    }

    #[inline]
    fn _get_inp(&self) -> &str {
        self.inp
    }
}

pub trait Environment {
    fn match_var(&self, var: &str) -> Option<Number>;
}

pub struct SimpleEnvironment<'a> {
    vars: &'a HashMap<String, Number>,
}
impl<'a> SimpleEnvironment<'a> {
    pub fn new(vars: &'a HashMap<String, Number>) -> Self {
        Self { vars }
    }
}
impl Environment for SimpleEnvironment<'_> {
    #[inline]
    fn match_var(&self, var: &str) -> Option<Number> {
        let vars = &self.vars;
        if let Some(&val) = vars.get(var) {
            Some(val)
        } else {
            None
        }
    }
}

pub trait Expr: fmt::Debug + fmt::Display {
    fn solve(&self, s: &dyn Solver, env: &dyn Environment) -> Result<Number, Error>;
    fn validate(&self, s: &dyn Solver) -> Result<(), Error>;
}

#[derive(Debug)]
pub struct LiteralExpr {
    tok: Token,
}
impl Expr for LiteralExpr {
    fn solve(&self, _: &dyn Solver, _: &dyn Environment) -> Result<Number, Error> {
        // NOTE: The tokenizer must validily parse numbers always so this unwrap is safe
        Ok(self.tok.literal.parse::<Number>().unwrap())
    }

    fn validate(&self, _: &dyn Solver) -> Result<(), Error> {
        Ok(())
    }
}
impl fmt::Display for LiteralExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.tok.literal)
    }
}

#[derive(Debug)]
pub struct UnExpr {
    tok: Token,
    operand: Box<dyn Expr>,
}
impl Expr for UnExpr {
    fn solve(&self, s: &dyn Solver, env: &dyn Environment) -> Result<Number, Error> {
        let tok = &self.tok;
        let op = match s.match_unop(&tok.kind) {
            Some(op) => op,
            None => {
                return Err(Error {
                    inp: s._get_inp().into(),
                    kind: ErrorKind::UnknownOperator(tok.clone()),
                });
            }
        };

        let val = self.operand.solve(s, env)?;

        Ok(op(val))
    }

    fn validate(&self, s: &dyn Solver) -> Result<(), Error> {
        self.operand.validate(s)?;

        let tok = &self.tok;
        if s.match_unop(&tok.kind).is_some() {
            Ok(())
        } else {
            Err(Error {
                inp: s._get_inp().into(),
                kind: ErrorKind::UnknownOperator(tok.clone()),
            })
        }
    }
}
impl fmt::Display for UnExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.tok.literal, self.operand)
    }
}

#[derive(Debug)]
pub struct BinExpr {
    tok: Token,
    left: Box<dyn Expr>,
    right: Box<dyn Expr>,
}
impl Expr for BinExpr {
    fn solve(&self, s: &dyn Solver, env: &dyn Environment) -> Result<Number, Error> {
        let tok = &self.tok;
        let op = match s.match_binop(&tok.kind) {
            Some(op) => op,
            None => {
                return Err(Error {
                    inp: s._get_inp().into(),
                    kind: ErrorKind::UnknownOperator(tok.clone()),
                });
            }
        };

        let lval = self.left.solve(s, env)?;
        let rval = self.right.solve(s, env)?;

        Ok(op(lval, rval))
    }

    fn validate(&self, s: &dyn Solver) -> Result<(), Error> {
        self.left.validate(s)?;
        self.right.validate(s)?;

        let tok = &self.tok;
        if s.match_binop(&tok.kind).is_some() {
            Ok(())
        } else {
            Err(Error {
                inp: s._get_inp().into(),
                kind: ErrorKind::UnknownOperator(tok.clone()),
            })
        }
    }
}
impl fmt::Display for BinExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}, {})", self.tok.literal, self.left, self.right)
    }
}

#[derive(Debug)]
pub struct FnExpr {
    tok: Token,
    args: Vec<Box<dyn Expr>>,
}
impl Expr for FnExpr {
    fn solve(&self, s: &dyn Solver, env: &dyn Environment) -> Result<Number, Error> {
        let tok = &self.tok;
        let mut args = Vec::<Number>::with_capacity(self.args.len());
        for arg in &self.args {
            args.push(arg.solve(s, env)?);
        }

        if let Some(func1) = s.match_func1(&tok.literal) {
            if let [x] = args[..] {
                Ok(func1(x))
            } else {
                Err(Error {
                    inp: s._get_inp().into(),
                    kind: ErrorKind::Parameters(tok.clone()),
                })
            }
        } else if let Some(func2) = s.match_func2(&tok.literal) {
            if let [x, y] = args[..] {
                Ok(func2(x, y))
            } else {
                Err(Error {
                    inp: s._get_inp().into(),
                    kind: ErrorKind::Parameters(tok.clone()),
                })
            }
        } else {
            Err(Error {
                inp: s._get_inp().into(),
                kind: ErrorKind::UnknownFunction(tok.clone()),
            })
        }
    }

    fn validate(&self, s: &dyn Solver) -> Result<(), Error> {
        let tok = &self.tok;
        let nargs = self.args.len();
        for arg in &self.args {
            arg.validate(s)?;
        }

        if s.match_func1(&tok.literal).is_some() {
            if nargs == 1 {
                Ok(())
            } else {
                Err(Error {
                    inp: s._get_inp().into(),
                    kind: ErrorKind::Parameters(tok.clone()),
                })
            }
        } else if s.match_func2(&tok.literal).is_some() {
            if nargs == 2 {
                Ok(())
            } else {
                Err(Error {
                    inp: s._get_inp().into(),
                    kind: ErrorKind::Parameters(tok.clone()),
                })
            }
        } else {
            Err(Error {
                inp: s._get_inp().into(),
                kind: ErrorKind::UnknownFunction(tok.clone()),
            })
        }
    }
}
impl fmt::Display for FnExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.args.is_empty() {
            write!(f, "{}()", self.tok.literal)
        } else {
            let args = self
                .args
                .iter()
                .fold("(".to_owned(), |str, arg| format!("{}{}, ", str, arg));
            write!(f, "{}{}\u{8}\u{8})", self.tok.literal, args)
        }
    }
}

#[derive(Debug)]
pub struct IdfExpr {
    tok: Token,
}
impl Expr for IdfExpr {
    fn solve(&self, s: &dyn Solver, env: &dyn Environment) -> Result<Number, Error> {
        let tok = &self.tok;
        if let Some(c) = s.match_constants(&tok.literal) {
            Ok(c)
        } else if let Some(var) = env.match_var(&tok.literal) {
            Ok(var)
        } else {
            Err(Error {
                inp: s._get_inp().into(),
                kind: ErrorKind::UnknownIdentifier(tok.clone()),
            }) // should not happen
        }
    }

    fn validate(&self, _: &dyn Solver) -> Result<(), Error> {
        Ok(())
    }
}
impl fmt::Display for IdfExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.tok.literal)
    }
}

struct Builder<It: IntoIterator<Item = Token>> {
    tokens: Peekable<It::IntoIter>,
    idfs: HashSet<String>,
    err: ErrorKind,
}
impl<It: IntoIterator<Item = Token>> Builder<It> {
    fn peek(&mut self) -> Option<&Token> {
        self.tokens.peek()
    }

    fn next(&mut self) -> Option<Token> {
        self.tokens.next()
    }
}

pub fn build<It: IntoIterator<Item = Token>>(
    inp: &str,
    tokens: It,
) -> Result<(Box<dyn Expr>, HashSet<String>), Error> {
    let mut exb = Builder::<It> {
        tokens: tokens.into_iter().peekable(),
        idfs: HashSet::with_capacity(3),
        err: ErrorKind::Unknown,
    };

    if let Some(expr) = start(&mut exb) {
        if let Some(tok) = exb.next() {
            Err(Error {
                inp: inp.into(),
                kind: ErrorKind::SyntaxExpFound("binary operator", tok),
            })
        } else {
            Ok((expr, exb.idfs))
        }
    } else {
        Err(Error {
            inp: inp.into(),
            kind: exb.err,
        })
    }
}

// Pratt Parsing

mod precedence {
    pub const LOWEST: u8 = 0;

    pub const BITWISE_OR: u8 = 30;
    pub const BITWISE_XOR: u8 = 40;
    pub const BITWISE_AND: u8 = 50;

    pub const ADDITIVE: u8 = 70;
    pub const MULTIPLICATIVE: u8 = 80;

    pub const UNARY: u8 = 90;
    pub const POWER: u8 = 100;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Associativity {
    Left,
    Right,
}

#[inline]
fn binding_power(precedence: u8, associativity: Associativity) -> (u8, u8) {
    const STEP: u8 = 1;
    match associativity {
        Associativity::Left => (precedence, precedence + STEP),
        Associativity::Right => (precedence, precedence),
    }
}

fn start<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    expression(exb, precedence::LOWEST)
}

fn expression<It: IntoIterator<Item = Token>>(
    exb: &mut Builder<It>,
    min_binding_power: u8,
) -> Option<Box<dyn Expr>> {
    let mut left = prefix(exb)?;

    while let Some(next_token) = exb.peek() {
        let Some((left_bp, right_bp)) = binary_binding_power(&next_token.kind) else {
            break;
        };

        if left_bp < min_binding_power {
            break;
        }

        let operator = exb.next().unwrap();
        let right = expression(exb, right_bp)?;

        left = Box::new(BinExpr {
            tok: operator,
            left,
            right,
        });
    }

    Some(left)
}

fn prefix<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    let Some(next_token) = exb.peek() else {
        exb.err = ErrorKind::SyntaxExpFound("expression", Token::default());
        return None;
    };

    match next_token.kind {
        TokenKind::Plus | TokenKind::Minus | TokenKind::Bitnot => {
            let operator = exb.next().unwrap();
            let operand = expression(exb, precedence::UNARY)?;

            Some(Box::new(UnExpr {
                tok: operator,
                operand,
            }))
        }

        _ => atom(exb),
    }
}

#[inline]
fn binary_binding_power(kind: &TokenKind) -> Option<(u8, u8)> {
    use Associativity::*;
    use TokenKind::*;
    use precedence::*;

    let (precedence, associativity) = match kind {
        Pipe => (BITWISE_OR, Left),
        Bitxor => (BITWISE_XOR, Left),
        Bitand => (BITWISE_AND, Left),

        Plus | Minus => (ADDITIVE, Left),

        Mul | Div | Modulo => (MULTIPLICATIVE, Left),

        Power => (POWER, Right),

        _ => return None,
    };

    Some(binding_power(precedence, associativity))
}

fn atom<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    let token = exb.next()?;

    match token.kind {
        TokenKind::Literal => Some(Box::new(LiteralExpr { tok: token })),

        TokenKind::Identifier => identifier(exb, token),

        TokenKind::LeftParan => group(exb),

        _ => {
            exb.err = ErrorKind::SyntaxExpFound("expression", token);
            None
        }
    }
}

fn identifier<It: IntoIterator<Item = Token>>(
    exb: &mut Builder<It>,
    identifier: Token,
) -> Option<Box<dyn Expr>> {
    if let Some(next_token) = exb.peek()
        && matches!(next_token.kind, TokenKind::LeftParan)
    {
        func(exb, identifier)
    } else {
        exb.idfs.insert(identifier.literal.clone());
        Some(Box::new(IdfExpr { tok: identifier }))
    }
}

fn func<It: IntoIterator<Item = Token>>(
    exb: &mut Builder<It>,
    identifier: Token,
) -> Option<Box<dyn Expr>> {
    // (
    exb.next();

    let mut args = Vec::with_capacity(2);

    // Handle empty argument list.
    if let Some(next_token) = exb.peek()
        && matches!(next_token.kind, TokenKind::RightParan)
    {
        exb.next();

        return Some(Box::new(FnExpr {
            tok: identifier,
            args,
        }));
    }

    // do-while for args
    args.push(start(exb)?);
    while let Some(next_token) = exb.peek()
        && matches!(next_token.kind, TokenKind::Comma)
    {
        exb.next();
        args.push(start(exb)?);
    }

    // Consume closing parenthesis.
    expect(exb, TokenKind::RightParan, ")")?;

    Some(Box::new(FnExpr {
        tok: identifier,
        args,
    }))
}

fn group<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    let expression = start(exb)?;

    expect(exb, TokenKind::RightParan, ")")?;

    Some(expression)
}

#[inline]
fn expect<It: IntoIterator<Item = Token>>(
    exb: &mut Builder<It>,
    kind: TokenKind,
    literal: &'static str,
) -> Option<Token> {
    match exb.next() {
        Some(token) if token.kind == kind => Some(token),

        Some(token) => {
            exb.err = ErrorKind::SyntaxExpFound(literal, token);
            None
        }

        None => {
            exb.err = ErrorKind::SyntaxExpFound(literal, Token::default());
            None
        }
    }
}
