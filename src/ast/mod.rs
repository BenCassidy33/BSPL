pub mod expr;
pub mod stmt;
pub mod token;

pub use expr::*;
pub use stmt::*;

use chumsky::prelude::*;
use logos::Logos;
use serde::Serialize;

use crate::{
    ast::{
        block_stmt::BlockStmt,
        enum_decl::EnumDecl,
        function_decl::FunctionDecl,
        if_stmt::IfStmt,
        loops::{LoopStmt, WhileStmt},
        match_stmt::MatchStmt,
        range::RangeStmt,
        struct_decl::StructDecl,
        token::Token,
        trait_decl::TraitDecl,
        var_decl::VariableDecleration,
        when_stmt::WhenStmt,
    },
    errors::SyntaxError,
};

#[derive(Debug, Clone, Serialize)]
pub struct AST {
    pub stmts: Vec<Stmt>,
}

impl AST {
    pub fn parse(src: &str) -> miette::Result<Self> {
        let lexer = Token::lexer(src);

        let mut tokens = Vec::new();
        let mut spans = Vec::new();

        for (token, span) in lexer.spanned() {
            if let Ok(token) = token {
                if token == Token::LineComment {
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
        Stmt::parser()
            .repeated()
            .collect::<Vec<_>>()
            .map(|stmts| Self { stmts })
    }
}
