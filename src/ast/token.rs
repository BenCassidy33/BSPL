use logos::Logos;
use serde::Serialize;

#[derive(Debug, Logos, Clone, PartialEq, Serialize)]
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

    #[token("yield")]
    Yield,

    #[token("defer")]
    Defer,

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

    #[regex(r"\r\n|\n|\r")]
    NewLine,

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
    Pipe,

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

    #[token("pub")]
    Pub,

    #[token("priv")]
    Priv,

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
    #[token("()")]
    Unit,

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

    #[regex(r"[ \t]+", logos::skip)]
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
