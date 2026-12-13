pub mod expr;
pub mod stmt;
pub mod token;

pub use expr::*;
pub use stmt::*;

use chumsky::prelude::*;
use logos::Logos;
use serde::Serialize;

use crate::{ast::token::Token, errors::SyntaxError};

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

#[derive(Debug, Clone, Serialize)]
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
