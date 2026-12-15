impl Loan{
    fn params(&self,p:&Parser<'_>,types:Vec<TypeExpr>,count:u32)->Vec<Param>{
        let mut types:Vec<_>=types.into_iter().map(Some).collect();
        self.rows.chunks_exact(2).take(count as usize).map(|r|Param{
            name:self.name(r[0]),span:self.span(p,r[0]),ty:if r[1]==NONE{None}else{types[r[1] as usize].take()}
        }).collect()
    }
}
impl Parser<'_>{
    pub(super) fn parse_grouped_use_names(&mut self,span:Span)->R<Vec<UseName>>{
        let mut l=Loan::new(self);
        let (s,k)=l.step(self,9);
        if l.f[11]!=NONE {self.names.names.insert(span,l.span(self,l.f[11]));}
        if s!=0{return Err(l.error(self,s,k,&[],None))}
        Ok(l.rows[3..].chunks_exact(2).take(k as usize).map(|r|UseName{
            name:l.name(r[0]),span:l.span(self,r[0]),alias:(r[1]!=NONE).then(||l.name(r[1]))
        }).collect())
    }
    pub(super) fn parse_source_target(&mut self,owner:Span)->R<String>{
        let mut l=Loan::new(self);
        if let Some(v)=self.names.vnext(){
            for ((api,ep),alias) in &v.api_aliases {l.key(api);l.key(ep);l.key(alias)}
        }
        let (s,k)=l.step(self,10);
        if l.f[11]!=NONE{self.names.sources.insert(owner,l.span(self,l.f[11]));}
        if s!=0{return Err(l.error(self,s,k,&[],None))}
        Ok(l.output())
    }
    pub(super) fn parse_app_decl(&mut self)->R<()>{
        let mut l=Loan::new(self);
        if let Some(a)=self.names.vnext().and_then(|v|v.app.as_ref()){l.previous(a.span)}
        let (s,k)=l.step(self,11);
        if s!=0{return Err(l.error(self,s,k,&[],None))}
        let capabilities=l.rows.chunks_exact(3).take(k as usize).map(|r|{
            let span=l.span(self,r[2]);
            match r[0] {
                0=>AppCapability::Http(l.name(r[1]),span),
                1=>AppCapability::Routes(span),
                2=>AppCapability::Timers(span),
                3=>AppCapability::Storage(span),
                4=>AppCapability::Named(l.name(r[1]),span),
                _=>unreachable!()
            }
        }).collect();
        self.names.vnext_mut().app=Some(AppDecl{root:l.name(l.f[10]),capabilities,span:l.span(self,l.f[1])});
        Ok(())
    }
    pub(super) fn parse_chrome_member(&mut self,comp:&str)->R<()>{
        let mut l=Loan::new(self);
        let mut values=vec![];
        loop{
            let (s,k)=l.step(self,12);
            match s{
                0=>break,
                101=>values.push(Some(if k==2{self.discarding(|p|p.expr())?}else{self.expr()?})),
                _=>return Err(l.error(self,s,k,&[],None))
            }
        }
        let mut slot=|i:usize|values.get_mut(l.rows[i] as usize).and_then(Option::take);
        let chrome=ChromeDecl{title:slot(0),tab_bar:slot(1),bar:slot(2),scroll_edge_primary:l.rows[3]!=0,span:l.span(self,l.f[1])};
        self.names.vnext_mut().chrome.insert(comp.into(),chrome);
        Ok(())
    }
    pub(super) fn parse_query_member(&mut self)->R<Binding>{
        let mut l=Loan::new(self);
        let mut values:[Option<Expr>;4]=[None,None,None,None];
        loop {
            let (s,k)=l.step(self,13);
            match s {
                0=>break,
                101=>values[k as usize]=Some(self.expr()?),
                _=>return Err(l.error(self,s,k,&[],None))
            }
        }
        let mut expr=values[0].take().unwrap();
        for (i,key) in [(1,"filter"),(2,"sortBy"),(3,"slice")] {
            if let Some(val)=values[i].take(){
                let at=l.span(self,l.f[[0,15,16,18][i]]);
                let mut args=vec![expr];
                if i==3 {args.push(Expr::Number(0.0,at));args.push(val);}
                else{
                    args.push(Expr::Arrow{params:vec![l.name(l.f[14])],body:Box::new(val),span:at});
                    if i==2 && l.f[17]!=0{args.push(Expr::Str("desc".into(),at))}
                }
                expr=Expr::Call(key.into(),args,at)
            }
        }
        Ok(Binding{name:l.name(l.f[10]),expr,span:l.span(self,l.f[1])})
    }
    pub(super) fn parse_fragment_member(&mut self,comp:&str)->R<()>{
        let mut l=Loan::new(self);
        let mut types=vec![];
        let mut body=vec![];
        let count=loop {
            let (s,k)=l.step(self,14);
            match s{
                0=>break k,
                108=>types.push(self.type_expr()?),
                110=>{
                    body=self.view_block()?;
                    if let Some(prev)=self.names.vnext_mut().fragments.get(&(comp.into(),l.name(k))){l.previous(prev.span)}
                }
                _=>return Err(l.error(self,s,k,&[],None))
            }
        };
        let row=FragmentDecl{name:l.name(l.f[10]),params:l.params(self,types,count),body,span:l.span(self,l.f[1])};
        self.names.vnext_mut().fragments.insert((comp.into(),row.name.clone()),row);
        Ok(())
    }
    pub(super) fn parse_data_decl(&mut self)->R<()>{
        let mut l=Loan::new(self);
        let mut ty=None;
        let mut inline_expr=None;
        let path=loop{
            let (s,k)=l.step(self,15);
            match s {
                108=>{
                    let name=l.name(k);
                    if let Some(prev)=self.names.vnext().and_then(|v|v.data_decls.iter().find(|d|d.name==name)){l.previous(prev.span)}
                    ty=Some(self.type_expr()?);
                }
                109=>{self.parse_optional_refinement(RefinementTarget::Data{name:l.name(k)})?;}
                101=>inline_expr=Some(self.expr()?),
                0=>break k,
                _=>return Err(l.error(self,s,k,&[],None))
            }
        };
        let (path,path_span)=if path==NONE{(String::new(),inline_expr.as_ref().unwrap().span())}else{(l.name(path),l.span(self,path))};
        let row=DataDecl{name:l.name(l.f[10]),ty:ty.unwrap(),path,path_span,inline_expr,span:l.span(self,l.f[1]),loaded:None};
        self.names.vnext_mut().data_decls.push(row);
        Ok(())
    }
}
