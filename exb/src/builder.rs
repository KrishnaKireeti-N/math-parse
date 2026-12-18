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
        return Self { inp };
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
            TokenKind::Not => NOT,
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
        &self.inp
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
                kind: ErrorKind::UnknownConstant(tok.clone()),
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
    vars: HashSet<String>,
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

pub fn build<'a, It: IntoIterator<Item = Token>>(
    inp: &str,
    tokens: It,
) -> Result<(Box<dyn Expr>, HashSet<String>), Error> {
    let mut exb = Builder::<It> {
        tokens: tokens.into_iter().peekable(),
        vars: HashSet::with_capacity(3),
        err: ErrorKind::Unknown,
    };

    if let Some(expr) = start(&mut exb) {
        if let Some(tok) = exb.next() {
            Err(Error {
                inp: inp.into(),
                kind: ErrorKind::SyntaxExpFound("operator (+, -, etc.)", tok),
            })
        } else {
            Ok((expr, exb.vars))
        }
    } else {
        Err(Error {
            inp: inp.into(),
            kind: exb.err,
        })
    }
}

fn start<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    bit(exb)
}

fn bit<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    let mut left = term(exb)?;

    while let Some(btok) = exb.peek() {
        match btok.kind {
            TokenKind::Pipe | TokenKind::Bitand | TokenKind::Bitxor => {
                let tok = exb.next().unwrap();
                let right = term(exb)?;
                left = Box::from(BinExpr { tok, left, right });
            }
            _ => {
                return Some(left);
            }
        };
    }

    Some(left)
}

fn term<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    let mut left = factor(exb)?;

    while let Some(ttok) = exb.peek() {
        match ttok.kind {
            TokenKind::Plus | TokenKind::Minus => {
                let tok = exb.next().unwrap();
                let right = factor(exb)?;
                left = Box::from(BinExpr { tok, left, right });
            }
            _ => {
                return Some(left);
            }
        };
    }

    Some(left)
}

fn factor<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    let mut left = unary(exb)?;

    while let Some(ftok) = exb.peek() {
        match ftok.kind {
            TokenKind::Mul | TokenKind::Div | TokenKind::Modulo => {
                let tok = exb.next().unwrap();
                let right = unary(exb)?;
                left = Box::from(BinExpr { tok, left, right });
            }
            _ => {
                return Some(left);
            }
        };
    }

    Some(left)
}

fn unary<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    if let Some(utok) = exb.peek() {
        match utok.kind {
            TokenKind::Minus | TokenKind::Not => {
                let tok = exb.next().unwrap();
                let operand = unary(exb)?;
                Some(Box::from(UnExpr { tok, operand }))
            }
            _ => power(exb),
        }
    } else {
        exb.err = ErrorKind::SyntaxExpFound("expression", Token::default());
        None
    }
}

fn power<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    let left = identifier(exb)?;

    if let Some(ftok) = exb.peek() {
        match ftok.kind {
            TokenKind::Power => {
                let tok = exb.next().unwrap();
                let right = unary(exb)?;
                Some(Box::from(BinExpr { tok, left, right }))
            }
            _ => Some(left),
        }
    } else {
        Some(left)
    }
}

fn identifier<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    if let Some(idftok) = exb.peek() {
        if !matches!(idftok.kind, TokenKind::Identifier) {
            return literal(exb);
        }

        let tok = exb.next().unwrap();
        if let Some(lptok) = exb.peek()
            && matches!(lptok.kind, TokenKind::LeftParan)
        {
            exb.next();

            // if right-paran no args
            if let Some(rptok) = exb.peek()
                && matches!(rptok.kind, TokenKind::RightParan)
            {
                exb.next();
                return Some(Box::from(FnExpr { tok, args: vec![] }));
            }

            // do-while for args
            let mut args = Vec::<Box<dyn Expr>>::from([start(exb)?]);
            while let Some(ctok) = exb.peek()
                && matches!(ctok.kind, TokenKind::Comma)
            {
                exb.next();
                args.push(start(exb)?);
            }

            // right-paran
            if let Some(rptok) = exb.next() {
                if matches!(rptok.kind, TokenKind::RightParan) {
                    Some(Box::from(FnExpr { tok, args }))
                } else {
                    exb.err = ErrorKind::SyntaxExpFound(")", rptok);
                    None
                }
            } else {
                exb.err = ErrorKind::SyntaxExpFound(")", Token::default());
                None
            }
        } else {
            exb.vars.insert(tok.literal.clone());
            Some(Box::from(IdfExpr { tok }))
        }
    } else {
        exb.err = ErrorKind::SyntaxExpFound("expression", Token::default());
        None
    }
}

fn literal<It: IntoIterator<Item = Token>>(exb: &mut Builder<It>) -> Option<Box<dyn Expr>> {
    if let Some(tok) = exb.next() {
        match tok.kind {
            TokenKind::Literal => Some(Box::from(LiteralExpr { tok })),
            TokenKind::LeftParan => {
                let expr = start(exb)?;
                if let Some(tok) = exb.next() {
                    if matches!(tok.kind, TokenKind::RightParan) {
                        Some(expr)
                    } else {
                        exb.err = ErrorKind::SyntaxExpFound(")", tok);
                        None
                    }
                } else {
                    exb.err = ErrorKind::SyntaxExpFound(")", Token::default());
                    None
                }
            }
            _ => {
                exb.err = ErrorKind::SyntaxExpFound("expression", tok);
                None
            }
        }
    } else {
        exb.err = ErrorKind::SyntaxExpFound("expression", Token::default());
        None
    }
}
