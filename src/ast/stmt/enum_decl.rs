use chumsky::prelude::*;
use serde::Serialize;

use crate::ast::{Ident, Stmt, generic_decl::GenericDecl, token::Token, ty_decl::Ty};

#[derive(Debug, Clone, Serialize)]
pub struct EnumMember {
    ident: Ident,
    tagged_type: Option<Ty>
}

// impl EnumMember {
//     pub fn parser<'src>(
//         stmt: impl Parser<'src, &'src [Token], Stmt, extra::Err<Rich<'src, Token>>> + Clone + 'src,
//     ) -> impl Parser<'src, &'src [Token], Self, extra::Err<Rich<'src, Token>>> + 'src {
//         let ident = Ident::parser().boxed();
//         let ty = Ty::parser(stmt.clone()).boxed();
//     }
// }

#[derive(Debug, Clone, Serialize)]
pub struct EnumDecl {
    ident: Ident,
    generics: Option<GenericDecl>,
    ty_repr: Option<Ty>,
    members: Vec<EnumMember>
}
