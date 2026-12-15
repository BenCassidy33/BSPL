use crate::{
    ast::var_decl::VariableDecleration, hir::{IntoHIR, id::BindingID},
};

pub struct Var {
    binding_id: BindingID,
}

// impl IntoHIR for VariableDecleration {
//     fn into(self) -> impl super::HIRNode {
//         todo!()
//     }
// }
