    pub fn resolve(&self, name: &str) -> Result<&'a ParamToken, LowerError> {
        let table=cl_ffi::pairs(self.folds.list.iter().map(|p|(p.full.as_str(),p.token.as_str()))
            .chain(self.folds.components.iter().map(|c|(c.as_str(),""))));
        let mut dst=vec![0;128+name.len()*2+table.len()];
        let mut m=[0;3];
        let status=cl_ffi::cl_params_resolve(&table,name.as_bytes(),&mut m,&mut dst).unwrap();
        match status {
            0=>Ok(*self.by_token.get(self.folds.list[m[0] as usize].token.as_str()).unwrap()),
            1|3=>Err(LowerError {
                id:if status==1 {"forma-param-unknown"} else {"forma-param-ambiguous"},
                message:cl_ffi::string(dst,m[1]), span:Span::default(),
            }),
            _=>unreachable!()
        }
    }
