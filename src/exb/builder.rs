use crate::exb::{error::*, tokenizer::Token, tokenizer::TokenKind};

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

type UnOperator<T> = Option<fn(T) -> T>;
type BinOperator<T> = Option<fn(T, T) -> T>;

pub type Number = f64;

/* Basic binary arithmetic operators */
pub const ADD: BinOperator<Number> = Some(|x, y| x + y);
pub const SUB: BinOperator<Number> = Some(|x, y| x - y);
pub const MUL: BinOperator<Number> = Some(|x, y| x * y);
pub const DIV: BinOperator<Number> = Some(|x, y| x / y);
pub const MOD: BinOperator<Number> = Some(|x, y| x % y);
pub const BITOR: BinOperator<Number> = Some(|x, y| (x as i64 | y as i64) as Number);
pub const BITAND: BinOperator<Number> = Some(|x, y| (x as i64 & y as i64) as Number);
pub const XOR: BinOperator<Number> = Some(|x, y| (x as i64 ^ y as i64) as Number);

/* Basic binary arithmetic operators */
pub const NEG: UnOperator<Number> = Some(|x| -x);
pub const NOT: UnOperator<Number> = Some(|x| !(x as i64) as Number);

pub struct Operators {
    // binary
    add: BinOperator<Number>,
    sub: BinOperator<Number>,
    mul: BinOperator<Number>,
    div: BinOperator<Number>,
    bitor: BinOperator<Number>,
    bitand: BinOperator<Number>,
    bitxor: BinOperator<Number>,
    percent_mod: BinOperator<Number>,

    // unary
    negate: UnOperator<Number>,
    not: UnOperator<Number>,
}
impl Default for Operators {
    fn default() -> Self {
        return Operators {
            add: ADD,
            sub: SUB,
            mul: MUL,
            div: DIV,
            bitor: BITOR,
            bitand: BITAND,
            bitxor: XOR,
            percent_mod: MOD,

            negate: NEG,
            not: NOT,
        };
    }
}
impl Operators {
    #[inline]
    fn _match_binop(&self, k: &TokenKind) -> BinOperator<Number> {
        match k {
            TokenKind::Plus => self.add,
            TokenKind::Minus => self.sub,
            TokenKind::Mul => self.mul,
            TokenKind::Div => self.div,
            TokenKind::Modulo => self.percent_mod,
            TokenKind::Pipe => self.bitor,
            TokenKind::Bitand => self.bitand,
            TokenKind::Bitxor => self.bitxor,
            _ => None,
        }
    }

    #[inline]
    fn _match_unop(&self, k: &TokenKind) -> UnOperator<Number> {
        match k {
            TokenKind::Minus => self.negate,
            TokenKind::Not => self.not,
            _ => None,
        }
    }
}

pub trait Expr: fmt::Debug + fmt::Display {
    fn solve(&self, ops: &Operators) -> Result<Number, Error>;
}

#[derive(Debug)]
pub struct LiteralExpr {
    tok: Token,
}
impl Expr for LiteralExpr {
    fn solve(&self, _: &Operators) -> Result<Number, Error> {
        return Ok(self.tok.literal.parse::<Number>().unwrap());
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
    fn solve(&self, ops: &Operators) -> Result<Number, Error> {
        let tok = &self.tok;
        let op = if let Some(op) = ops._match_unop(&tok.kind) {
            op
        } else {
            return Err(Error::UnsupportedOperator(tok.clone()));
        };

        let val = self.operand.solve(ops)?;

        return Ok(op(val));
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
    fn solve(&self, ops: &Operators) -> Result<Number, Error> {
        let tok = &self.tok;
        let op = if let Some(op) = ops._match_binop(&tok.kind) {
            op
        } else {
            return Err(Error::UnsupportedOperator(tok.clone()));
        };

        let lval = self.left.solve(ops)?;
        let rval = self.right.solve(ops)?;

        return Ok(op(lval, rval));
    }
}
impl fmt::Display for BinExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({} {})", self.tok.literal, self.left, self.right)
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
            return Err(Error::SyntaxExpFound(format!("operator (+, -, etc.)"), tok));
        }
        println!("{}", expr);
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
                let ret = _literal(exb);
                return ret;
            }
        };
        return Some(Box::from(UnExpr {
            tok: mtok,
            operand: operand,
        }));
    } else {
        exb.err = Error::SyntaxExpFound(format!("expression"), Token::default());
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
                exb.err = Error::SyntaxExpFound(format!("literal"), tok);
                None
            }
        }
    } else {
        exb.err = Error::SyntaxExpFound(format!("expression"), Token::default());
        None
    }
}
