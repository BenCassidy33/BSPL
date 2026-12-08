use chumsky::prelude::*;
use logos::Logos;

#[derive(Debug, Logos, Clone, PartialEq)]
#[logos(utf8 = true)]
pub enum Token {
    #[token("let")]
    Let,

    #[token("const")]
    Const,

    #[token("static")]
    Static,

    #[token("mut")]
    Mut,

    #[token("fn")]
    Fn,

    #[token("self")]
    SelfRef,

    #[token("Self")]
    SelfType,

    #[token("type_alias")]
    TypeAlias,

    #[token("*")]
    Star,

    #[token("/")]
    Slash,

    #[token("**")]
    Exp,

    #[token("&")]
    Amp,

    #[token("!")]
    Bang,

    #[token("?")]
    QMark,

    #[token(".")]
    Dot,

    #[token("..")]
    Range,

    #[token("..=")]
    RangeInclusive,

    #[token("...")]
    TrippleDots,

    #[token(",")]
    Comma,

    #[token(";")]
    SemiColon,

    #[token(":")]
    Colon,

    #[token("-")]
    Minus,

    #[token("%")]
    Mod,

    #[token("+")]
    Plus,

    #[token("=")]
    Assign,

    #[token("==")]
    Equals,

    #[token("->")]
    Arrow,

    #[token("=>")]
    FatArrow,

    #[token("::")]
    Path,

    #[token("(")]
    ParenOpen,

    #[token(")")]
    ParenClose,

    #[token("{")]
    BraceOpen,

    #[token("}")]
    BraceClose,

    #[token("[")]
    BracketOpen,

    #[token("]")]
    BracketClose,

    #[token("<")]
    CaretOpen,

    #[token(">")]
    CaretClose,

    #[token("|")]
    Bar,

    #[token("struct")]
    Struct,

    #[token("class")]
    Class,

    #[token("enum")]
    Enum,

    #[token("trait")]
    Trait,

    #[token("extends")]
    Extends,

    #[token("impl")]
    Impl,

    #[token("if")]
    If,

    #[token("else if")]
    ElseIf,

    #[token("else")]
    Else,

    #[token("for")]
    For,

    #[token("while")]
    While,

    #[token("loop")]
    Loop,

    #[token("in")]
    In,

    #[token("continue")]
    Continue,

    #[token("break")]
    Break,

    #[token("return")]
    Return,

    #[token("and")]
    #[token("&&")]
    And,

    #[token("or")]
    #[token("||")]
    Or,

    #[token("not")]
    Not,

    #[token("xor")]
    #[token("^")]
    Xor,

    #[token("nand")]
    Nand,

    #[token("nor")]
    Nor,

    #[token("xnor")]
    Xnor,

    #[token("use")]
    Use,

    #[token("namespace")]
    Namespace,

    #[token("int8")]
    Int8,

    #[token("int16")]
    Int16,

    #[token("int32")]
    Int32,

    #[token("int64")]
    Int64,

    #[token("int128")]
    Int128,

    #[token("uint8")]
    UInt8,

    #[token("uint16")]
    UInt16,

    #[token("uint32")]
    UInt32,

    #[token("uint64")]
    UInt64,

    #[token("uint128")]
    UInt128,

    #[token("float32")]
    Float32,

    #[token("float64")]
    Float64,

    // #[token("float128")]
    // Float128,
    #[token("bool")]
    Bool,

    #[token("char")]
    Char,

    #[token("string")]
    String,

    #[token("native_pointer")]
    NativePointer,

    #[regex(r"[0-9]+", |lex| lex.slice().parse::<i128>().ok())]
    #[regex(r"0[xX][0-9a-fA-F]+", |lex| {
        i128::from_str_radix(&lex.slice()[2..], 16).ok()
    })]
    IntegerLiteral(i128),

    #[regex(r"[0-9]+\.[0-9]+", |lex| lex.slice().parse::<f64>().ok())]
    #[regex(r"[0-9]+(\.[0-9]+)?[eE][+-]?[0-9]+", |lex| lex.slice().parse::<f64>().ok())]
    FloatLiteral(f64),

    #[regex(r#""([^"\\]|\\.)*""#, |lex| lex.slice().to_string())]
    StringLiteral(String),

    #[regex(r"'([^'\\]|\\.)'", parse_char)]
    CharLiteral(char),

    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),

    #[regex(r"[ \t\n\r]+", logos::skip)]
    Whitespace,

    #[regex("//", skip_line_comment)]
    LineComment,

    #[regex(r"/\*([^*]|\*[^/])*\*/", logos::skip)]
    BlockComment,
}

fn skip_line_comment(lex: &mut logos::Lexer<Token>) {
    while let Some(c) = lex.remainder().chars().next() {
        if c == '\n' || c == '\r' {
            break;
        }

        lex.bump(c.len_utf8());
    }
}

fn parse_char(lex: &mut logos::Lexer<Token>) -> Option<char> {
    let content = &lex.slice()[1..lex.slice().len() - 1];

    match content {
        "\\n" => Some('\n'),
        "\\r" => Some('\r'),
        "\\t" => Some('\t'),
        "\\0" => Some('\0'),
        "\\\\" => Some('\\'),
        "\\'" => Some('\''),
        "\\\"" => Some('"'),
        _ => {
            let mut chars = content.chars();
            let c = chars.next()?;

            if chars.next().is_none() {
                Some(c)
            } else {
                None
            }
        }
    }
}

macro_rules! impl_from_number {
    ($($ty:ty => $var:ident),* $(,)?) => {
        $(
            impl From<$ty> for Number {
                fn from(value: $ty) -> Self {
                    Self::$var(value.into())
                }
            }
        )*
    };
}

#[derive(Debug, Clone, Copy)]
pub enum Number {
    Int(i128),
    UInt(u128),
    Float(f64),
}

impl_from_number! {
    i8 => Int,
    i16 => Int,
    i32 => Int,
    i64 => Int,
    i128 => Int,

    u8 => UInt,
    u16 => UInt,
    u32 => UInt,
    u64 => UInt,
    u128 => UInt,

    f32 => Float,
    f64 => Float,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Identifier(String),
    Number(Number),
    StringLiteral(String),
    CharLiteral(char),

    Add(Box<Expr>, Box<Expr>),
    Subtract(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Divide(Box<Expr>, Box<Expr>),
    Mod(Box<Expr>, Box<Expr>),
    Exp(Box<Expr>, Box<Expr>),

    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },

    MemberAccess {
        object: Box<Expr>,
        member: String,
        static_access: bool,
    },

    ArrayAccess {
        array: Box<Expr>,
        access: ArrayAccess,
    },
}

#[derive(Debug, Clone)]
pub enum Postfix {
    MemberAccess { name: String, is_static: bool },
    Call(Vec<Expr>),
    ArrayAccess(ArrayAccess),
}

impl Expr {
    pub fn parser<'a>() -> impl Parser<'a, &'a [Token], Self, extra::Err<Rich<'a, Token>>> {
        recursive(|expr| {
            let atom = select! {
                Token::IntegerLiteral(lit) => Expr::Number(Number::Int(lit)),
                Token::FloatLiteral(lit) => Expr::Number(Number::Float(lit)),
                Token::StringLiteral(lit) => Expr::StringLiteral(lit),
                Token::CharLiteral(lit) => Expr::CharLiteral(lit),
                Token::Identifier(lit) => Expr::Identifier(lit),
            }
            .or(expr
                .clone()
                .delimited_by(just(Token::ParenOpen), just(Token::ParenClose)));

            let args = expr
                .clone()
                .separated_by(just(Token::Comma))
                .allow_trailing()
                .collect::<Vec<_>>()
                .delimited_by(just(Token::ParenOpen), just(Token::ParenClose));

            let member_access_non_static = just(Token::Dot)
                .ignore_then(select! {
                    Token::Identifier(name) => name
                })
                .map(|access| Postfix::MemberAccess {
                    name: access,
                    is_static: false,
                });

            let member_access_static = just(Token::Path)
                .ignore_then(select! {
                    Token::Identifier(name) => name
                })
                .map(|access| Postfix::MemberAccess {
                    name: access,
                    is_static: true,
                });

            let array_access = ArrayAccess::parser(expr.clone())
                .map(Postfix::ArrayAccess)
                .boxed();

            let call = args.map(Postfix::Call);

            let postfix = atom.clone().foldl(
                member_access_static
                    .or(member_access_non_static)
                    .or(call)
                    .or(array_access)
                    .repeated(),
                |expr, operation| match operation {
                    Postfix::MemberAccess { name, is_static } => Expr::MemberAccess {
                        object: Box::new(expr),
                        member: name,
                        static_access: is_static,
                    },
                    Postfix::Call(args) => Expr::Call {
                        callee: Box::new(expr),
                        args,
                    },
                    Postfix::ArrayAccess(access) => Expr::ArrayAccess {
                        array: Box::new(expr),
                        access,
                    },
                },
            );

            let exp = postfix.clone().foldl(
                just(Token::Exp).then(postfix.clone()).repeated(),
                |lhs, (_, rhs)| Expr::Exp(Box::new(lhs), Box::new(rhs)),
            );

            let product = exp.clone().foldl(
                just(Token::Star)
                    .or(just(Token::Slash))
                    .or(just(Token::Mod))
                    .then(exp.clone())
                    .repeated(),
                |lhs, (op, rhs)| match op {
                    Token::Star => Expr::Multiply(Box::new(lhs), Box::new(rhs)),
                    Token::Slash => Expr::Divide(Box::new(lhs), Box::new(rhs)),
                    Token::Mod => Expr::Mod(Box::new(lhs), Box::new(rhs)),
                    _ => unreachable!(),
                },
            );

            product.clone().foldl(
                just(Token::Plus)
                    .or(just(Token::Minus))
                    .then(product.clone())
                    .repeated(),
                |lhs, (op, rhs)| match op {
                    Token::Plus => Expr::Add(Box::new(lhs), Box::new(rhs)),
                    Token::Minus => Expr::Subtract(Box::new(lhs), Box::new(rhs)),
                    _ => unreachable!(),
                },
            )
        })
    }
}

#[derive(Debug, Clone)]
pub enum ArrayAccess {
    Index(Box<Expr>),
    RangeAccess {
        start: i128,
        end: i128,
        inclusive: bool,
    },
}

impl ArrayAccess {
    pub fn parser<'a>(
        expression_parser: impl Parser<'a, &'a [Token], Expr, extra::Err<Rich<'a, Token>>> + Clone,
    ) -> impl Parser<'a, &'a [Token], Self, extra::Err<Rich<'a, Token>>> {
        let range_exclusive = select! {
            Token::IntegerLiteral(val) => val
        }
        .then_ignore(just(Token::Range))
        .then(select! { Token::IntegerLiteral(value) => value })
        .map(|(start, end)| Self::RangeAccess {
            start,
            end,
            inclusive: false,
        });

        let range_inclusive = select! {
            Token::IntegerLiteral(val) => val
        }
        .then_ignore(just(Token::RangeInclusive))
        .then(select! { Token::IntegerLiteral(value) => value})
        .map(|(start, end)| Self::RangeAccess {
            start,
            end,
            inclusive: true,
        });

        let expression = expression_parser.map(|expr| Self::Index(Box::new(expr)));

        range_inclusive
            .or(range_exclusive)
            .or(expression)
            .delimited_by(just(Token::BracketOpen), just(Token::BracketClose))
    }
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Return(Expr),
    Use(UseStmt),
    Expression(Expr),
}

impl Stmt {
    pub fn parser<'a>() -> impl Parser<'a, &'a [Token], Vec<Self>, extra::Err<Rich<'a, Token>>> {
        let use_stmt = UseStmt::parser().map(Stmt::Use);

        let return_stmt = just(Token::Return)
            .ignore_then(Expr::parser())
            .map(Stmt::Return);

        let expr_stmt = Expr::parser().map(Stmt::Expression);

        return_stmt
            .or(use_stmt)
            .or(expr_stmt)
            .separated_by(just(Token::SemiColon))
            .allow_trailing()
            .collect::<Vec<_>>()
    }
}

#[derive(Debug, Clone)]
pub enum UseKind {
    Import,
}

#[derive(Debug, Clone)]
pub struct UseStmt {
    path: Vec<String>,
    kind: UseKind,
}

impl UseStmt {
    pub fn parser<'a>() -> impl Parser<'a, &'a [Token], Self, extra::Err<Rich<'a, Token>>> {
        let ident = select! {
            Token::Identifier(ident) => ident
        };

        let path = ident
            .separated_by(just(Token::Path))
            .at_least(1)
            .collect::<Vec<_>>();

        just(Token::Use).ignore_then(path).map(|path| Self {
            path,
            kind: UseKind::Import,
        })
    }
}
