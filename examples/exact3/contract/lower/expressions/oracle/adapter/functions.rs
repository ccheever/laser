// The file and rewritten bodies remain borrowed from the type checker.
// The byte index and both sets of handles are opaque K output.
pub(crate) struct Functions<'a> {
    declarations: &'a [contract_syntax::FnDecl],
    bodies: &'a [Expr],
    storage: std::cell::RefCell<(Vec<u8>, Vec<u64>)>,
    entries: Vec<u64>,
}

impl<'a> Functions<'a> {
    pub(crate) fn new(declarations:&'a [contract_syntax::FnDecl], bodies:&'a [Expr])->Self {
        let mut names=Vec::new();
        let ends:Vec<_>=declarations.iter().map(|f|{
            names.extend(f.name.as_bytes());
            u32::try_from(names.len()).unwrap()
        }).collect();
        let mut slots=vec![0;4*ends.len()];
        let mut entries=vec![0;4*ends.len()];
        let count=cl_ffi::cl_expr_function_index(1,&names,&ends,
            u32::try_from(bodies.len()).unwrap(),&mut slots,&mut entries).unwrap();
        entries.truncate(4*count.checked_sub(1).expect("invalid function projection") as usize);
        Self{declarations,bodies,storage:std::cell::RefCell::new((names,slots)),entries}
    }
    pub(crate) fn get(&self,name:&str)->Option<(&'a contract_syntax::FnDecl,&'a Expr)>{
        let (names,slots)=&mut *self.storage.borrow_mut();
        let start=names.len();
        names.extend(name.as_bytes());
        let selected=cl_ffi::cl_expr_function_lookup(1,names,u32::try_from(start).unwrap(),
            u32::try_from(name.len()).unwrap(),slots,&self.entries).unwrap();
        names.truncate(start);
        if selected==u64::MAX {return None}
        Some((&self.declarations[(selected>>32) as usize],&self.bodies[selected as u32 as usize]))
    }
    pub(crate) fn contains_key(&self,name:&str)->bool {self.get(name).is_some()}
    #[cfg(test)]
    pub(crate) fn values(&self)->impl Iterator<Item=(&'a contract_syntax::FnDecl,&'a Expr)> + '_ {
        self.declarations.iter().filter_map(|f|self.get(&f.name))
    }
}
