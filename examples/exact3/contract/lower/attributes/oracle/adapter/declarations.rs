        let mut keys=Stream::new();
        for e in contract_types::routes::query_calls(file) {
            if let Expr::Call(_,args,_)=e {
                if let Some(Expr::Str(name,_))=args.get(1){ keys.push(name,&args[1]); }
            }
        }
        let mut declared=Stream::new();
        for row in &routes.rows {
            for q in &row.query_params {
                keys.push(&q.name,&Expr::Str(String::new(),q.span));
            }
            declared.push(&row.name,&Expr::Str(row.pattern.clone(),row.span));
        }
        let mut order=vec![0;2*keys.offsets.len()];
        let n=cl_ffi::cl_routes_queries(&keys.data,&mut order).unwrap();
        for &p in &order[..n as usize] {
            let at=p as usize;
            let size=u32::from_le_bytes(keys.data[at+1..at+5].try_into().unwrap()) as usize;
            self.b.query_param(std::str::from_utf8(&keys.data[at+9..at+9+size]).unwrap());
        }
        let first=u32::try_from(self.b.plan().routes.len()).unwrap();
