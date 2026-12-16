use crate::{consts::*, error::*, tokenizer::Token, tokenizer::TokenKind};

use std::{collections::HashMap, fmt, iter::Peekable};

// TODO: variables (idk how T_T)
// TODO: less type constraint on Operators, so have Operators<T>
//       but this is debatable because currently there is a lot of fn
//       pointer indirection which will just eat performance

pub trait Solver: fmt::Debug {
    // TODO: variables
    fn match_binop(&self, k: &TokenKind) -> BinOperator<Number>;
    fn match_unop(&self, k: &TokenKind) -> UnOperator<Number>;
    fn match_constants(&self, c: &str) -> Constant<Number>;
    fn match_func1(&self, f: &str) -> Func1<Number>;
    fn match_func2(&self, f: &str) -> Func2<Number>;

    fn match_var(&self, var: &str) -> Option<Number>;
}

#[derive(Debug)]
pub struct SimpleSolver<'a> {
    vars: &'a HashMap<String, Number>,
}
impl<'a> SimpleSolver<'a> {
    pub fn new(vars: &'a HashMap<String, Number>) -> Self {
        return Self { vars: vars };
    }
}
impl<'a> Solver for SimpleSolver<'a> {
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
    fn solve(&self, s: &dyn Solver) -> Result<Number, Error>;
}

#[derive(Debug)]
pub struct LiteralExpr {
    tok: Token,
}
impl Expr for LiteralExpr {
    fn solve(&self, _: &dyn Solver) -> Result<Number, Error> {
        Ok(self.tok.literal.parse::<Number>().unwrap())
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
    fn solve(&self, s: &dyn Solver) -> Result<Number, Error> {
        let tok = &self.tok;
        let op = match s.match_unop(&tok.kind) {
            Some(op) => op,
            None => return Err(Error::UnknownOperator(tok.clone())),
        };

        let val = self.operand.solve(s)?;

        Ok(op(val))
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
    fn solve(&self, s: &dyn Solver) -> Result<Number, Error> {
        let tok = &self.tok;
        let op = match s.match_binop(&tok.kind) {
            Some(op) => op,
            None => return Err(Error::UnknownOperator(tok.clone())),
        };

        let lval = self.left.solve(s)?;
        let rval = self.right.solve(s)?;

        Ok(op(lval, rval))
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
    fn solve(&self, s: &dyn Solver) -> Result<Number, Error> {
        let tok = &self.tok;
        let mut args = Vec::<Number>::with_capacity(self.args.len());
        for arg in &self.args {
            args.push(arg.solve(s)?);
        }

        if let Some(func1) = s.match_func1(&tok.literal) {
            if let [x] = args[..] {
                Ok(func1(x))
            } else {
                Err(Error::Parameters(tok.clone()))
            }
        } else if let Some(func2) = s.match_func2(&tok.literal) {
            if let [x, y] = args[..] {
                Ok(func2(x, y))
            } else {
                Err(Error::Parameters(tok.clone()))
            }
        } else {
            Err(Error::UnknownFunction(tok.clone()))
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
    fn solve(&self, s: &dyn Solver) -> Result<Number, Error> {
        let tok = &self.tok;
        if let Some(c) = s.match_constants(&tok.literal) {
            Ok(c)
        } else if let Some(var) = s.match_var(&tok.literal) {
            Ok(var)
        } else {
            Err(Error::Unknown) // should not happen
        }
    }
}
impl fmt::Display for IdfExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.tok.literal)
    }
}

struct _Builder<It: Iterator<Item = Token>> {
    tokens: Peekable<It>,
    vars: HashMap<String, Number>,
    err: Error,
}
impl<It: Iterator<Item = Token>> _Builder<It> {
    fn peek(&mut self) -> Option<&Token> {
        self.tokens.peek()
    }

    fn next(&mut self) -> Option<Token> {
        self.tokens.next()
    }
}

pub fn build<It: Iterator<Item = Token>>(
    tokens: Peekable<It>,
) -> Result<(Box<dyn Expr>, HashMap<String, Number>), Error> {
    let mut exb = _Builder::<It> {
        tokens,
        vars: HashMap::with_capacity(3),
        err: Error::Unknown,
    };

    if let Some(expr) = _start(&mut exb) {
        if let Some(tok) = exb.next() {
            Err(Error::SyntaxExpFound("operator (+, -, etc.)", tok))
        } else {
            Ok((expr, exb.vars))
        }
    } else {
        Err(exb.err)
    }
}

fn _start<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    _bit(exb)
}

fn _bit<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    let mut left = _term(exb)?;

    while let Some(btok) = exb.peek() {
        match btok.kind {
            TokenKind::Pipe | TokenKind::Bitand | TokenKind::Bitxor => {
                let tok = exb.next().unwrap();
                let right = _term(exb)?;
                left = Box::from(BinExpr { tok, left, right });
            }
            _ => {
                return Some(left);
            }
        };
    }

    Some(left)
}

fn _term<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    let mut left = _factor(exb)?;

    while let Some(ttok) = exb.peek() {
        match ttok.kind {
            TokenKind::Plus | TokenKind::Minus => {
                let tok = exb.next().unwrap();
                let right = _factor(exb)?;
                left = Box::from(BinExpr { tok, left, right });
            }
            _ => {
                return Some(left);
            }
        };
    }

    Some(left)
}

fn _factor<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    let mut left = _power(exb)?;

    while let Some(ftok) = exb.peek() {
        match ftok.kind {
            TokenKind::Mul | TokenKind::Div | TokenKind::Modulo => {
                let tok = exb.next().unwrap();
                let right = _power(exb)?;
                left = Box::from(BinExpr { tok, left, right });
            }
            _ => {
                return Some(left);
            }
        };
    }

    Some(left)
}

fn _power<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    let left = _unary(exb)?;

    if let Some(ftok) = exb.peek() {
        match ftok.kind {
            TokenKind::Power => {
                let tok = exb.next().unwrap();
                let right = _power(exb)?;
                Some(Box::from(BinExpr { tok, left, right }))
            }
            _ => Some(left),
        }
    } else {
        Some(left)
    }
}

fn _unary<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    if let Some(utok) = exb.peek() {
        match utok.kind {
            TokenKind::Minus | TokenKind::Not => {
                let tok = exb.next().unwrap();
                let operand = _unary(exb)?;
                Some(Box::from(UnExpr { tok, operand }))
            }
            _ => _identifier(exb),
        }
    } else {
        exb.err = Error::SyntaxExpFound("expression", Token::default());
        None
    }
}

fn _identifier<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    if let Some(idftok) = exb.peek() {
        if !matches!(idftok.kind, TokenKind::Identifier) {
            return _literal(exb);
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
            let mut args = Vec::<Box<dyn Expr>>::from([_start(exb)?]);
            while let Some(ctok) = exb.peek()
                && matches!(ctok.kind, TokenKind::Comma)
            {
                exb.next();
                args.push(_start(exb)?);
            }

            // right-paran
            if let Some(rptok) = exb.next() {
                if matches!(rptok.kind, TokenKind::RightParan) {
                    Some(Box::from(FnExpr { tok, args }))
                } else {
                    exb.err = Error::SyntaxExpFound(")", rptok);
                    None
                }
            } else {
                exb.err = Error::SyntaxExpFound(")", Token::default());
                None
            }
        } else {
            exb.vars.insert(tok.literal.clone(), 0.0);
            Some(Box::from(IdfExpr { tok }))
        }
    } else {
        exb.err = Error::SyntaxExpFound("expression", Token::default());
        None
    }
}

fn _literal<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    if let Some(tok) = exb.next() {
        match tok.kind {
            TokenKind::Literal => Some(Box::from(LiteralExpr { tok })),
            TokenKind::LeftParan => {
                let expr = _start(exb)?;
                if let Some(tok) = exb.next() {
                    if matches!(tok.kind, TokenKind::RightParan) {
                        Some(expr)
                    } else {
                        exb.err = Error::SyntaxExpFound(")", tok);
                        None
                    }
                } else {
                    exb.err = Error::SyntaxExpFound(")", Token::default());
                    None
                }
            }
            _ => {
                exb.err = Error::SyntaxExpFound("expression", tok);
                None
            }
        }
    } else {
        exb.err = Error::SyntaxExpFound("expression", Token::default());
        None
    }
}
