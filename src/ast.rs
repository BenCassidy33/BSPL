use chumsky::{combinator::To, prelude::*, primitive::select};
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

    #[token("await")]
    Await,

    #[token("async")]
    Async,

    #[token("defer")]
    Defer,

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

    #[token("++")]
    Increment,

    #[token("--")]
    Decrement,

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

pub trait Parsable<O = Self>: Sized {
    fn parser<'src>() -> impl Parser<'src, &'src [Token], O, extra::Err<Rich<'src, Token>>>;
}

#[derive(Debug, Clone)]
pub enum Expr {
    Identifier(String),
    NumberLiteral(i128),
    FloatLiteral(f64),
    StringLiteral(String),
    CharLiteral(char),

    UnaryOp(Box<UnaryOp>),
    BinaryOp(Box<BinaryOp>),

    Postfix(Box<Postfix>),
}

impl Parsable for Expr {
    fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        recursive(|expr| {
            let grouped = expr
                .clone()
                .delimited_by(just(Token::ParenOpen), just(Token::ParenClose));

            let ident = select! {
                Token::Identifier(ident) => Self::Identifier(ident)
            };

            let atom = choice((
                ident,
                select! {
                    Token::IntegerLiteral(lit) => Self::NumberLiteral(lit),
                    Token::FloatLiteral(lit) => Self::FloatLiteral(lit),
                    Token::StringLiteral(lit) => Self::StringLiteral(lit),
                    Token::CharLiteral(lit) => Self::CharLiteral(lit)
                },
                grouped.clone(),
            ));

            let postfix = {
                let member_access = just(Token::Dot)
                    .to(false)
                    .or(just(Token::Path).to(true))
                    .then(ident.clone())
                    .map(|(kind, target)| (PostfixKind::MemberAccess(kind), Some(target)));

                let array_access = expr
                    .clone()
                    .delimited_by(just(Token::BracketOpen), just(Token::BracketClose))
                    .map(|index| (PostfixKind::Index, Some(index)));

                let function_call = expr
                    .clone()
                    .separated_by(just(Token::Comma))
                    .collect::<Vec<_>>()
                    .delimited_by(just(Token::ParenOpen), just(Token::ParenClose))
                    .map(|args| (PostfixKind::FunctionCall(args), None));

                let inc = just(Token::Increment).to((PostfixKind::Increment, None));
                let dec = just(Token::Decrement).to((PostfixKind::Decrement, None));

                let ttry = just(Token::Bang)
                    .to(TryKind::Result)
                    .or(just(Token::QMark).to(TryKind::Option))
                    .map(|kind| (PostfixKind::Try(kind), None));

                let postfix_op =
                    choice((function_call, ttry, array_access, member_access, inc, dec));

                atom.clone().foldl(postfix_op.repeated(), |subject, op| {
                    let postfix = match op {
                        (PostfixKind::FunctionCall(args), None) => Postfix::FunctionCall {
                            callee: subject,
                            args,
                        },
                        (PostfixKind::Index, Some(index)) => Postfix::Index { subject, index },
                        (PostfixKind::MemberAccess(is_static_access), Some(target)) => {
                            Postfix::MemberAccess {
                                subject,
                                target,
                                is_static_access,
                            }
                        }
                        (PostfixKind::Try(try_kind), None) => Postfix::Try(subject, try_kind),
                        (PostfixKind::Increment, None) => Postfix::Increment(subject),
                        (PostfixKind::Decrement, None) => Postfix::Decrement(subject),

                        _ => unreachable!(),
                    };

                    Self::Postfix(Box::new(postfix))
                })
            };

            let unary = choice((
                just(Token::Minus).to(0),
                just(Token::Bang).to(1),
                just(Token::Star).to(2),
                just(Token::Amp).to(3),
            ))
            .then(postfix.clone().or(atom.clone()))
            .map(|(op, expr)| {
                Expr::UnaryOp(Box::new(match op {
                    0 => UnaryOp::Negate(expr),
                    1 => UnaryOp::Not(expr),
                    2 => UnaryOp::Deref(expr),
                    3 => UnaryOp::Ref(expr),

                    _ => unreachable!(),
                }))
            });

            let binary = {
                let bin_op = select! {
                    Token::Exp => BinOp::Exp,
                    Token::Mod => BinOp::Mod,
                    Token::Star => BinOp::Mult,
                    Token::Slash => BinOp::Div,
                    Token::Plus => BinOp::Add,
                    Token::Minus => BinOp::Sub,

                    Token::And => BinOp::And,
                    Token::Or => BinOp::Or,
                    Token::Xor => BinOp::Xor,
                    Token::Nand => BinOp::Nand,
                    Token::Nor => BinOp::Nor,
                    Token::Xnor => BinOp::Xnor,
                };

                choice((unary.clone(), postfix.clone(), atom.clone()))
                    .foldl(bin_op.then(expr.clone()).repeated(), |left, (op, right)| {
                        Self::BinaryOp(Box::new(BinaryOp { op, left, right }))
                    })
            };

            choice((binary, unary, postfix, atom))
        })
    }
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Not(Expr),
    Negate(Expr),
    Deref(Expr),
    Ref(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BinOp {
    Exp,
    Mod,
    Mult,
    Div,
    Add,
    Sub,
    And,
    Or,
    Xor,
    Nand,
    Nor,
    Xnor,
}

#[derive(Debug, Clone)]
pub struct BinaryOp {
    op: BinOp,
    left: Expr,
    right: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TryKind {
    Result,
    Option,
}

#[derive(Debug, Clone)]
pub enum PostfixKind {
    FunctionCall(Vec<Expr>),
    Index,
    MemberAccess(bool),
    Try(TryKind),
    Increment,
    Decrement,
}

#[derive(Debug, Clone)]
pub enum Postfix {
    FunctionCall {
        callee: Expr,
        args: Vec<Expr>,
    },

    Index {
        subject: Expr,
        index: Expr,
    },

    MemberAccess {
        subject: Expr,
        target: Expr,
        is_static_access: bool,
    },

    Try(Expr, TryKind),
    Increment(Expr),
    Decrement(Expr),
}
