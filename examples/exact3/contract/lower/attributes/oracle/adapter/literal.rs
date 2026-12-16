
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
        let emit=|id,admitted:&[u8],dst:&mut [u8]|cl_ffi::cl_handlers_literal(tag,lo,hi,u32::from(locals),id,admitted,dst).unwrap();
        let size=emit(u32::MAX,&[],&mut bytes);
        assert!(size>0 && size as usize<=bytes.len());
        let code=self.b.attribute_body(bytes[..size as usize].to_vec());
        let at=code.offset as usize;
        let admitted=&self.b.plan().code[at..at+code.len as usize];
        assert_eq!(emit(code.offset,admitted,&mut bytes),code.len);
        Ok(code)
    }
}
