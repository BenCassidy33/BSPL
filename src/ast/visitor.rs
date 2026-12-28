use crate::ast::{
    Ast, Module,
    nodes::{
        expr::{Expr, ExprKind},
        stmt::Stmt,
        *,
    },
};

macro_rules! create_visitors {
    ($($ident:ident: $ty:ty),* $(,)?) => {
        paste::paste! {
            $(
                fn [<visit_ $ident>](&mut self, node: &$ty);
            )*
        }
    };
}

pub trait AstWalker {
    fn visit_ast(&mut self, ast: &Ast) {
        for module in &ast.modules {
            self.visit_module(module);
        }
    }

    fn visit_module(&mut self, module: &Module) {
        for stmt in &module.stmts {
            self.visit_stmt(stmt);
        }
    }

    fn visit_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Expr(node) => self.visit_expr(node),
            Stmt::Block(node) => self.visit_block_stmt(node),
            Stmt::Control(node) => self.visit_control_stmt(node),
            Stmt::Range(node) => self.visit_range_stmt(node),
            Stmt::IfStmt(node) => self.visit_if_stmt(node),
            Stmt::MatchStmt(node) => self.visit_match_stmt(node),
            Stmt::VariableDecl(node) => self.visit_variable_decleration(node),
            Stmt::EnumDecl(node) => self.visit_enum_decl(node),
            Stmt::FunctionDecl(node) => self.visit_function_decl(node),
            Stmt::StructDecl(node) => self.visit_struct_decl(node),
            Stmt::TraitDecl(node) => self.visit_trait_decl(node),
            Stmt::WhenStmt(node) => self.visit_when_stmt(node),
            Stmt::WhileStmt(node) => self.visit_while_stmt(node),
            Stmt::LoopStmt(node) => self.visit_loop_stmt(node),
            Stmt::UseStmt(node) => self.visit_use_stmt(node),
        }
    }

    fn visit_expr(&mut self, expr: &Expr) {
        match expr.kind {
            ExprKind::Atom(ref node) => self.visit_atom(node),
            ExprKind::UnaryOp(ref node) => self.visit_unary_op(node),
            ExprKind::BinaryOp(ref node) => self.visit_binary_op(node),
            ExprKind::Equality(ref node) => self.visit_equality(node),
            ExprKind::Postfix(ref node) => self.visit_postfix(node),
        }
    }

    create_visitors!(
        atom: Atom,
        unary_op: UnaryOp,
        binary_op: BinaryOp,
        equality: Equality,
        postfix: Postfix,

        block_stmt: BlockStmt,
        control_stmt: ControlStmt,
        range_stmt: RangeStmt,
        if_stmt: IfStmt,
        match_stmt: MatchStmt,
        variable_decleration: VariableDecleration,
        enum_decl: EnumDecl,
        function_decl: FunctionDecl,
        struct_decl: StructDecl,
        trait_decl: TraitDecl,
        when_stmt: WhenStmt,
        while_stmt: WhileStmt,
        loop_stmt: LoopStmt,
        use_stmt: UseStmt
    );
}
