use crate::exb::{consts::*, error::*, tokenizer::Token, tokenizer::TokenKind};

use std::{fmt, iter::Peekable};

/*
 * Lexical Analysis := Regular Grammar (regex)
 *      Characters ==> Tokens
 * Parser           := CFG (EBNF)
 *      Tokens     ==> AST
 *  - The `Expression Problem` is not tackled here as
 *    we compromise for a fixed set of methods (via traits)
 *    and have extensibility on types
 */

// TODO: variables (idk how T_T)
// TODO: less type constraint on Operators, so have Operators<T>
//       but this is debatable because currently there is a lot of fn
//       pointer indirection which will just eat performance

pub trait Solver: fmt::Debug {
    // TODO: variables
    fn match_binop(&self, k: &TokenKind) -> BinOperator<Number>;
    fn match_unop(&self, k: &TokenKind) -> UnOperator<Number>;
    fn match_constants(&self, tok: &Token) -> Constant<Number>;
    fn match_func1(&self, tok: &Token) -> Func1<Number>;
    fn match_func2(&self, tok: &Token) -> Func2<Number>;
}

#[derive(Debug)]
pub struct SimpleSolver {}
impl Default for SimpleSolver {
    fn default() -> Self {
        return Self {};
    }
}
impl Solver for SimpleSolver {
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
    fn match_constants(&self, tok: &Token) -> Constant<Number> {
        match tok.literal.as_str() {
            "pi" => Some(std::f64::consts::PI),
            "e" => Some(std::f64::consts::E),
            "inf" => Some(f64::INFINITY),
            _ => None,
        }
    }

    #[inline]
    fn match_func1(&self, tok: &Token) -> Func1<Number> {
        match tok.literal.as_str() {
            "sin" => SIN,
            "cos" => COS,
            "tan" => TAN,
            "abs" => ABS,
            "floor" => FLOOR,
            "ceil" => CEIL,
            "log2" => LOG2,
            "log10" => LOG10,
            _ => None,
        }
    }

    #[inline]
    fn match_func2(&self, tok: &Token) -> Func2<Number> {
        match tok.literal.as_str() {
            "log" => LOG,
            _ => None,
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
pub struct ConstExpr {
    tok: Token,
}
impl Expr for ConstExpr {
    fn solve(&self, s: &dyn Solver) -> Result<Number, Error> {
        match s.match_constants(&self.tok) {
            Some(c) => Ok(c),
            None => Err(Error::UnknownConstant(self.tok.clone())),
        }
    }
}
impl fmt::Display for ConstExpr {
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
        write!(f, "{} ({} {})", self.tok.literal, self.left, self.right)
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

        if let Some(func1) = s.match_func1(tok) {
            if let [x] = args[..] {
                Ok(func1(x))
            } else {
                Err(Error::Parameters(tok.clone()))
            }
        } else if let Some(func2) = s.match_func2(tok) {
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
                .fold("(".to_string(), |str, arg| format!("{}{}, ", str, arg));
            write!(f, "{}{}\u{8}\u{8})", self.tok.literal, args)
        }
    }
}

struct _Builder<It: Iterator<Item = Token>> {
    tokens: Peekable<It>,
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

pub fn build<It: Iterator<Item = Token>>(tokens: Peekable<It>) -> Result<Box<dyn Expr>, Error> {
    let mut exb = _Builder::<It> {
        tokens: tokens,
        err: Error::Unknown,
    };

    if let Some(expr) = _start(&mut exb) {
        if let Some(tok) = exb.next() {
            return Err(Error::SyntaxExpFound("operator (+, -, etc.)", tok));
        }
        Ok(expr)
    } else {
        Err(exb.err)
    }
}

fn _start<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    _bit(exb)
}

fn _bit<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    let mut ret = _term(exb)?;

    while let Some(tok) = exb.peek() {
        let (mtok, right) = match tok.kind {
            TokenKind::Pipe | TokenKind::Bitand | TokenKind::Bitxor => {
                (exb.next().unwrap(), _term(exb)?)
            }
            _ => {
                return Some(ret);
            }
        };
        ret = Box::from(BinExpr {
            tok: mtok,
            left: ret,
            right: right,
        });
    }

    return Some(ret);
}

fn _term<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    let mut ret = _factor(exb)?;

    while let Some(tok) = exb.peek() {
        let (mtok, right) = match tok.kind {
            TokenKind::Plus | TokenKind::Minus => (exb.next().unwrap(), _factor(exb)?),
            _ => {
                return Some(ret);
            }
        };
        ret = Box::from(BinExpr {
            tok: mtok,
            left: ret,
            right: right,
        });
    }

    return Some(ret);
}

fn _factor<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    let mut ret = _unary(exb)?;

    while let Some(tok) = exb.peek() {
        let (mtok, right) = match tok.kind {
            TokenKind::Mul | TokenKind::Div | TokenKind::Modulo => {
                (exb.next().unwrap(), _unary(exb)?)
            }
            _ => {
                return Some(ret);
            }
        };
        ret = Box::from(BinExpr {
            tok: mtok,
            left: ret,
            right: right,
        });
    }

    return Some(ret);
}

fn _unary<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    if let Some(tok) = exb.peek() {
        let (mtok, operand) = match tok.kind {
            TokenKind::Minus | TokenKind::Not => (exb.next().unwrap(), _unary(exb)?),
            _ => {
                let ret = _identifier(exb);
                return ret;
            }
        };
        return Some(Box::from(UnExpr {
            tok: mtok,
            operand: operand,
        }));
    } else {
        exb.err = Error::SyntaxExpFound("expression", Token::default());
        return None;
    }
}

fn _identifier<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    if let Some(idftok) = exb.peek() {
        if !matches!(idftok.kind, TokenKind::Identifier) {
            return _literal(exb);
        }

        let mtok = exb.next().unwrap();
        if let Some(tok) = exb.peek()
            && matches!(tok.kind, TokenKind::LeftParan)
        {
            exb.next();

            // if right-paran no args
            if let Some(tok) = exb.peek()
                && matches!(tok.kind, TokenKind::RightParan)
            {
                exb.next();
                return Some(Box::from(FnExpr {
                    tok: mtok,
                    args: vec![],
                }));
            }

            // do-while for args
            let mut args = Vec::<Box<dyn Expr>>::from([_start(exb)?]);
            while let Some(tok) = exb.peek()
                && matches!(tok.kind, TokenKind::Comma)
            {
                exb.next();
                args.push(_start(exb)?);
            }

            // right-paran
            if let Some(tok) = exb.next() {
                if matches!(tok.kind, TokenKind::RightParan) {
                    return Some(Box::from(FnExpr {
                        tok: mtok,
                        args: args,
                    }));
                } else {
                    exb.err = Error::SyntaxExpFound(")", tok);
                    return None;
                }
            } else {
                exb.err = Error::SyntaxExpFound(")", Token::default());
                return None;
            }
        } else {
            return Some(Box::from(ConstExpr { tok: mtok }));
        };
    } else {
        exb.err = Error::SyntaxExpFound("expression", Token::default());
        return None;
    }
}

fn _literal<It: Iterator<Item = Token>>(exb: &mut _Builder<It>) -> Option<Box<dyn Expr>> {
    if let Some(tok) = exb.next() {
        match tok.kind {
            TokenKind::Literal => Some(Box::from(LiteralExpr { tok: tok })),
            TokenKind::LeftParan => {
                let expr = _start(exb)?;
                let tok = exb.next().unwrap_or_default();
                if matches!(tok.kind, TokenKind::RightParan) {
                    Some(expr)
                } else {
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
