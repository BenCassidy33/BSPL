use std::ops::Range;

use chumsky::error::{Rich, RichReason};
use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;

use crate::ast::token::Token;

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
    pub fn new(src: &str, spans: &Vec<Range<usize>>, err: Rich<'_, Token>) -> Self {
        let token_span = err.span();

        let start = spans
            .get(token_span.start)
            .map(|span| span.start)
            .unwrap_or(src.len());

        let end = if token_span.end > token_span.start {
            spans
                .get(token_span.end - 1)
                .map(|span| span.end)
                .unwrap_or(src.len())
        } else {
            start
        };

        let _expected = err
            .expected()
            .map(|tok| format!("{tok:?}"))
            .collect::<Vec<_>>()
            .join(", ");

        let _found = err
            .found()
            .map(|tok| format!("{tok:?}"))
            .unwrap_or_else(|| "end of input".to_string());

        let msg = match err.reason() {
            RichReason::Custom(message) => message.to_string(),

            RichReason::ExpectedFound { .. } => {
                let expected = err
                    .expected()
                    .map(|tok| format!("{tok:?}"))
                    .collect::<Vec<_>>()
                    .join(", ");

                let found = err
                    .found()
                    .map(|tok| format!("{tok:?}"))
                    .unwrap_or_else(|| "end of input".to_string());

                format!("Expected {expected}, found {found}")
            }
        };

        Self {
            src: NamedSource::new("test".to_string(), src.to_string()),
            span: SourceSpan::new(start.into(), (end - start).into()),
            msg,
        }
    }
}
