use crate::exb::{error::*, tokenizer::*};

use std::fmt;

/*
 * Lexical Analysis := Regular Grammar (regex)
 *      Characters ==> Tokens
 * Parser           := CFG (EBNF)
 *      Tokens     ==> AST
 *  - The `Expression Problem` is not tackled here as
 *    we compromise for a fixed set of methods (via traits)
 *    and have extensibility on types
 */

type UnOperator<T> = fn(T) -> T;
type BinOperator<T> = fn(T, T) -> T;

/* Basic binary arithmetic operators */
pub const ADD: BinOperator<Number> = |x, y| x + y;
pub const SUB: BinOperator<Number> = |x, y| x - y;
pub const MUL: BinOperator<Number> = |x, y| x * y;
pub const DIV: BinOperator<Number> = |x, y| x / y;
pub const MOD: BinOperator<Number> = |x, y| x % y;
fn _match_binop(k: &TokenKind) -> Option<BinOperator<Number>> {
    return match k {
        TokenKind::Plus => Some(ADD),
        TokenKind::Minus => Some(SUB),
        TokenKind::Mul => Some(MUL),
        TokenKind::Div => Some(DIV),
        TokenKind::Modulo => Some(MOD),
        _ => None,
    };
}

/* Basic binary arithmetic operators */
pub const NEG: UnOperator<Number> = |x| -x;
pub const ABS: UnOperator<Number> = |x| x.abs();
fn _match_unop(k: &TokenKind) -> Option<UnOperator<Number>> {
    return match k {
        TokenKind::Minus => Some(NEG),
        _ => None,
    };
}

pub trait Expr: fmt::Debug + fmt::Display {
    fn solve(&self) -> Result<Number, Error>;
}

#[derive(Debug)]
pub struct StartExpr {
    start: Box<dyn Expr>,
}

impl Expr for StartExpr {
    fn solve(&self) -> Result<Number, Error> {
        self.start.solve()
    }
}

impl fmt::Display for StartExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", "S")
    }
}

#[derive(Debug)]
pub struct LiteralExpr {
    tok: Token,
}

impl Expr for LiteralExpr {
    fn solve(&self) -> Result<Number, Error> {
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
    fn solve(&self) -> Result<Number, Error> {
        let tok = &self.tok;
        let op = if let Some(op) = _match_unop(&tok.kind) {
            op
        } else {
            return Err(Error::InvalidSyntax);
        };

        let val = self.operand.solve()?;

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
    fn solve(&self) -> Result<Number, Error> {
        let tok = &self.tok;
        let op = if let Some(op) = _match_binop(&tok.kind) {
            op
        } else {
            return Err(Error::InvalidSyntax);
        };

        let lval = self.left.solve()?;
        let rval = self.right.solve()?;

        return Ok(op(lval, rval));
    }
}

impl fmt::Display for BinExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({} {})", self.tok.literal, self.left, self.right)
    }
}

struct _ExpressionBuilder {
    tokens: Tokens,
    curr: usize,
}

impl _ExpressionBuilder {
    fn peek(&self) -> Option<&Token> {
        if self.curr < self.tokens.len() {
            Some(&self.tokens[self.curr])
        } else {
            None
        }
    }

    fn consume(&mut self) -> Option<Token> {
        if self.curr < self.tokens.len() {
            let ret = Some(std::mem::take(&mut self.tokens[self.curr]));
            self.curr += 1;
            return ret;
        } else {
            None
        }
    }
}

pub fn build(inp: String) -> Result<Box<dyn Expr>, Error> {
    let mut expb = _ExpressionBuilder {
        tokens: tokenize(&inp)?,
        curr: 0,
    };

    println!("{:?}", expb.tokens);

    if let Some(expr) = _start(&mut expb) {
        if matches!(expb.peek(), Some(_)) {
            return Err(Error::InvalidSyntax);
        }
        println!("{}", expr);
        Ok(expr)
    } else {
        return Err(Error::InvalidSyntax);
    }
}

fn _start(expb: &mut _ExpressionBuilder) -> Option<Box<dyn Expr>> {
    _term(expb)
}

fn _term(expb: &mut _ExpressionBuilder) -> Option<Box<dyn Expr>> {
    dbg!("+term\n");
    let mut ret = _factor(expb)?;
    dbg!("-term-factor\n");

    while let Some(tok) = expb.peek() {
        let (mtok, right) = match tok.kind {
            TokenKind::Plus | TokenKind::Minus => (expb.consume().unwrap(), _factor(expb)?),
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

fn _factor(expb: &mut _ExpressionBuilder) -> Option<Box<dyn Expr>> {
    dbg!("+factor\n");
    let mut ret = _unary(expb)?;
    dbg!("-factor-unary\n");

    while let Some(tok) = expb.peek() {
        let (mtok, right) = match tok.kind {
            TokenKind::Mul | TokenKind::Div | TokenKind::Modulo => {
                (expb.consume().unwrap(), _unary(expb)?)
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

fn _unary(expb: &mut _ExpressionBuilder) -> Option<Box<dyn Expr>> {
    dbg!("+unary\n");
    if let Some(tok) = expb.peek() {
        let (mtok, operand) = match tok.kind {
            TokenKind::Minus => (expb.consume().unwrap(), _unary(expb)?),
            _ => {
                dbg!("-unary-literal\n");
                return _literal(expb);
            }
        };
        return Some(Box::from(UnExpr {
            tok: mtok,
            operand: operand,
        }));
    } else {
        return None;
    }
}

fn _literal(expb: &mut _ExpressionBuilder) -> Option<Box<dyn Expr>> {
    dbg!("+literal\n");
    if let Some(tok) = expb.consume() {
        dbg!(&tok);
        println!("{:?}", expb.tokens);
        match tok.kind {
            TokenKind::Number => {
                dbg!("-literal\n");
                Some(Box::from(LiteralExpr { tok: tok }))
            }
            TokenKind::LeftParan => {
                let expr = _start(expb)?;
                let tok = expb.consume().unwrap_or_default();
                if matches!(tok.kind, TokenKind::RightParan) {
                    Some(expr)
                } else {
                    None
                }
            }
            _ => None,
        }
    } else {
        None
    }
}
