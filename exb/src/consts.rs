pub type UnOperator<T> = Option<fn(T) -> T>;
pub type BinOperator<T> = Option<fn(T, T) -> T>;
pub type Constant<T> = Option<T>;
pub type Func1<T> = Option<fn(T) -> T>;
pub type Func2<T> = Option<fn(T, T) -> T>;

pub type Number = f64;

// These constants are for convenience sake, don't really matter

/* Basic binary arithmetic operators */
pub const ADD: BinOperator<Number> = Some(|x, y| x + y);
pub const SUB: BinOperator<Number> = Some(|x, y| x - y);
pub const MUL: BinOperator<Number> = Some(|x, y| x * y);
pub const DIV: BinOperator<Number> = Some(|x, y| x / y);
pub const MOD: BinOperator<Number> = Some(|x, y| x % y);
pub const BITOR: BinOperator<Number> = Some(|x, y| (x as i64 | y as i64) as Number);
pub const BITAND: BinOperator<Number> = Some(|x, y| (x as i64 & y as i64) as Number);
pub const XOR: BinOperator<Number> = Some(|x, y| (x as i64 ^ y as i64) as Number);
pub const POW: BinOperator<Number> = Some(|x, y| x.powf(y));

/* Basic binary arithmetic operators */
pub const NEG: UnOperator<Number> = Some(|x| -x);
pub const NOT: UnOperator<Number> = Some(|x| !(x as i64) as Number);
pub const POS: UnOperator<Number> = Some(|x| x);

/* Functions */
pub const SIN: Func1<Number> = Some(|x| x.sin());
pub const COS: Func1<Number> = Some(|x| x.cos());
pub const TAN: Func1<Number> = Some(|x| x.tan());
pub const ABS: Func1<Number> = Some(|x| x.abs());
pub const FLOOR: Func1<Number> = Some(|x| x.floor());
pub const CEIL: Func1<Number> = Some(|x| x.ceil());
pub const TRUNC: Func1<Number> = Some(|x| x.trunc());
pub const LN: Func1<Number> = Some(|x| x.ln());
pub const LOG2: Func1<Number> = Some(|x| x.log2());
pub const LOG10: Func1<Number> = Some(|x| x.log10());

pub const MIN: Func2<Number> = Some(|x, y| x.min(y));
pub const MAX: Func2<Number> = Some(|x, y| x.max(y));
pub const LOG: Func2<Number> = Some(|x, b| x.log(b));
