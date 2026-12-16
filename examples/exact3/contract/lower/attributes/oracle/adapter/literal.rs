
impl Lowerer<'_> {
    fn attribute_argument(&mut self, e:&Expr, scope:&Scope, locals:u16) -> Result<Code,LowerError> {
        // Keep inline budget accounting and the sharing lookup ahead of emission.
        if self.fn_budget.attribute_inline() || !matches!(e,Expr::Number(..)|Expr::Bool(..)|Expr::Str(..)|Expr::None(_)) {
            return self.expr_code(e,scope,locals);
        }
        if !scope.in_action() {
            if let Some((id,_))=self.shared_expression(e,scope)? {
                let mut asm=exact_plan::asm::Asm::new();
                asm.load_derive(id);
                return Ok(self.b.code(asm))
            }
        }
        let (tag,lo,hi)=match e {
            Expr::Number(n,_) => (0,n.to_bits() as u32,(n.to_bits()>>32) as u32),
            Expr::Str(s,_) => (1,self.b.str(s).0,0),
            Expr::Bool(b,_) => (3,u32::from(*b),0),
            Expr::None(_) => (4,0,0),
            _=>unreachable!(),
        };
        let mut bytes=[0;10];
        let spans:Vec<_>=self.b.attribute_index().flat_map(|c|[c.offset,c.len]).collect();
        let reply=cl_ffi::cl_handlers_literal(tag,lo,hi,u32::from(locals),&self.b.plan().code,&spans,&mut bytes).unwrap();
        assert_ne!(reply,u64::MAX);
        let code=Code{offset:(reply>>32) as u32,len:reply as u32};
        assert!(code.len>0 && code.len as usize<=bytes.len());
        self.b.attribute_commit(code,&bytes[..code.len as usize]);
        Ok(code)
    }
}
