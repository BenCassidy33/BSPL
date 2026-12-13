use chumsky::prelude::*;

pub mod expr;
pub mod stmt;

pub use expr::*;
pub use stmt::*;

use logos::Logos;

use crate::errors::SyntaxError;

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

    #[token("yeild")]
    Yield,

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

    #[token("<=")]
    LtEquals,

    #[token("!=")]
    NotEquals,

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

    #[token("match")]
    Match,

    #[token("if")]
    If,

    #[token("else if")]
    ElseIf,

    #[token("else")]
    Else,

    #[token("when")]
    When,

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

    #[token("int")]
    Int,

    #[token("uint")]
    Uint,

    #[token("float")]
    Float,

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

    #[regex(r"[0-9]+", |lex| lex.slice().parse::<u128>().ok())]
    #[regex(r"0[xX][0-9a-fA-F]+", |lex| {
        u128::from_str_radix(&lex.slice()[2..], 16).ok()
    })]
    IntegerLiteral(u128),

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

trait IntoTokens {
    fn tokens(self) -> Vec<Token>;
}

impl IntoTokens for Vec<Token> {
    fn tokens(self) -> Vec<Token> {
        self
    }
}

impl IntoTokens for &dyn AsRef<str> {
    fn tokens(self) -> Vec<Token> {
        Token::lexer(self.as_ref())
            .filter_map(|token| token.ok())
            .collect::<Vec<_>>()
    }
}

#[derive(Debug, Clone)]
pub struct AST {
    stmts: Vec<Stmt>,
}

impl AST {
    pub fn parse(src: &str) -> miette::Result<Self> {
        let lexer = Token::lexer(src);

        let mut tokens = Vec::new();
        let mut spans = Vec::new();

        for (token, span) in lexer.spanned() {
            if let Ok(token) = token {
                tokens.push(token);
                spans.push(span);
            }
        }

        Self::parser()
            .parse(tokens.as_slice())
            .into_result()
            .map_err(|errors| {
                let error = errors.into_iter().next().unwrap();
                SyntaxError::new(src, &spans, error)
            })
            .map_err(Into::into)
    }

    pub fn parser<'src>() -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        Stmt::parser()
            .repeated()
            .collect::<Vec<_>>()
            .map(|stmts| Self { stmts })
    }
}
