use chumsky::prelude::*;

use logos::Logos;
use serde::Serialize;
use std::path::PathBuf;

use crate::{
    ast::{NamedInput, nodes::stmt::Stmt, token::Token},
    errors::SyntaxError,
};

#[derive(Debug, Clone, Serialize)]
pub struct Module {
    pub stmts: Vec<Stmt>,
    pub span: SimpleSpan,
    pub input: NamedInput,
}

impl Module {
    pub fn parse<I: Into<NamedInput>>(input: I) -> miette::Result<Self> {
        let input = input.into();
        let src = match std::fs::read_to_string(&input.path) {
            Ok(src) => Ok(src),
            Err(err) => Err(miette::miette!("Failed to read file, reason: {:?}", err)),
        }?;

        let lexer = Token::lexer(&src);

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

        Self::parser(input)
            .parse(tokens.as_slice())
            .into_result()
            .map_err(|errors| {
                let error = errors.into_iter().next().unwrap();
                SyntaxError::new(&src, &spans, error)
            })
            .map_err(Into::into)
    }

    pub fn parser<'src>(
        input: NamedInput,
    ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> {
        let terminator = just(Token::SemiColon).or(just(Token::NewLine)).repeated();

        Stmt::parser()
            .then_ignore(terminator)
            .repeated()
            .collect::<Vec<_>>()
            .map_with(move |stmts, e| Self {
                stmts,
                span: e.span(),
                input: input.clone(),
            })
    }

    pub fn into_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap()
    }
}
