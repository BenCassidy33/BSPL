pub mod hir;
pub mod module;
pub mod nodes;
pub mod token;
pub mod visitor;

use std::path::PathBuf;

use chumsky::prelude::*;
use derive_more::Constructor;
use logos::Logos;
use serde::Serialize;

use crate::{
    ast::{
        module::Module,
        nodes::{stmt::Stmt, *},
        token::Token,
    },
    errors::SyntaxError,
};

#[derive(Debug, Clone, Serialize, Constructor)]
pub struct NamedInput {
    pub path: PathBuf,
}

impl<P: Into<PathBuf>> From<P> for NamedInput {
    fn from(path: P) -> Self {
        Self { path: path.into() }
    }
}

#[derive(Debug, Serialize)]
pub struct Ast {
    pub modules: Vec<Module>,
}

impl Ast {
    pub fn parse<I: Into<NamedInput>>(inputs: Vec<I>) -> miette::Result<Self> {
        let modules = inputs
            .into_iter()
            .map(|input| Module::parse(Into::<NamedInput>::into(input)))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self { modules })
    }

    pub fn into_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap()
    }
}
