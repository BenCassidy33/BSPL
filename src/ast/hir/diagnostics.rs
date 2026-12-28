use std::ops::{Deref, DerefMut};

use chumsky::span::SimpleSpan;
use derive_more::Constructor;
use miette::Diagnostic;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ast::hir::expr::HirExprError;

#[derive(Debug, Clone, Error, Diagnostic)]
#[error("Analyzer Error")]
pub enum LoweringError {
    #[error(transparent)]
    #[diagnostic(transparent)]
    ExprError(#[from] HirExprError),
}

#[derive(Debug, Default, Clone)]
pub struct Diagnostics(Vec<LoweringError>);

impl Diagnostics {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Deref for Diagnostics {
    type Target = Vec<LoweringError>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Diagnostics {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
