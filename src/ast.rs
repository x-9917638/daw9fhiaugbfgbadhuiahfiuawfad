#[derive(Clone, Debug)]
pub enum Expr {
    Number(f64),
    Nil,
    StringLiteral(String),
    Bool(bool),
    Variable(String),
    BinOp(Box<Expr>, Op, Box<Expr>),
    Call(String, Vec<Expr>),
    Fetch(Box<Expr>),
    ReadFile(Box<Expr>),
    WriteFile([Box<Expr>; 2]),
}

#[derive(Clone, Debug)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Lt,
    Le,
    Gt,
    Ge,
}

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Debug)]
pub enum Statement {
    Puts(Expr),
    Assign(String, Expr),
    If(Expr, Vec<Statement>, Option<Vec<Statement>>),
    While(Expr, Vec<Statement>),
    Def(String, Vec<String>, Vec<Statement>),
    Return(Expr),
    ExprStatement(Expr),
}
