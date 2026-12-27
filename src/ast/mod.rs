pub mod hir;
pub mod nodes;
pub mod token;
pub mod visitor;
pub mod module;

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

pub struct Ast {
    modules: Vec<Module>,
}
