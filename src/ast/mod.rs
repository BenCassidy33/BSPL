pub mod hir;
pub mod nodes;
pub mod token;
pub mod visitor;

use chumsky::prelude::*;
use logos::Logos;
use serde::Serialize;

use crate::{
    ast::{
        nodes::{stmt::Stmt, *},
        token::Token,
    },
    errors::SyntaxError,
};

#[derive(Debug, Clone, Serialize)]
pub struct Ast {
    pub stmts: Vec<Stmt>,
    pub span: SimpleSpan,
}

impl Ast {
    pub fn parse(src: &str) -> miette::Result<Self> {
        let lexer = Token::lexer(src);

        let mut tokens = Vec::new();
        let mut spans = Vec::new();

        for (token, span) in lexer.spanned() {
            if let Ok(token) = token {
                if token == Token::LineComment || token == Token::NewLine {
                    continue;
                }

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
        let terminator = just(Token::SemiColon).or(just(Token::NewLine)).repeated();

        Stmt::parser()
            .then_ignore(terminator)
            .repeated()
            .collect::<Vec<_>>()
            .map_with(|stmts, e| Self {
                stmts,
                span: e.span(),
            })
    }

    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }
}
