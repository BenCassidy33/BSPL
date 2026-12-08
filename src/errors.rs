use chumsky::error::Rich;
use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;

use crate::ast::Token;

#[derive(Error, Diagnostic, Debug)]
#[error("Syntax Error")]
pub struct SyntaxError {
    #[source_code]
    src: NamedSource<String>,
    #[label("{msg}")]
    span: SourceSpan,
    msg: String,
}

impl SyntaxError {
    pub fn new(src: &str, err: Rich<'_, Token>) -> Self {
        let span = err.span();

        let expected = err
            .expected()
            .map(|tok| format!("{tok:?}"))
            .collect::<Vec<_>>()
            .join(", ");

        let found = err
            .found()
            .map(|tok| format!("{tok:?}"))
            .unwrap_or_else(|| "end of input".to_string());

        let msg = format!("Expected {:?}, found {:?}", expected, found);

        Self {
            src: NamedSource::new("test".to_string(), src.to_string()),
            span: SourceSpan::new(span.start.into(), span.end - span.start),
            msg,
        }
    }
}
