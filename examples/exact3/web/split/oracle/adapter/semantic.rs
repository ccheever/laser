// Project one Oxc activation at a time. Names need no host dictionary.
// All names and use sites retain the order supplied by the syntax reader.
#[derive(Default)]
struct Facts {
    store:String, rows:Vec<u32>, names:Vec<u32>, modules:Vec<u32>,
    statements:Vec<u32>, declared:Vec<u32>, uses:Vec<u32>,
    symbols:Vec<u32>, dispatch:Vec<u32>, extra:Vec<u32>,
}

fn word_index(n:usize)->Result<u32,String>{
    u32::try_from(n).map_err(|_|"split input size".into())
}

impl Facts {
    fn span(&mut self,s:&str)->Result<[u32;2],String>{
        let start=word_index(self.store.len())?;
        let len=word_index(s.len())?;
        start.checked_add(len).ok_or("split input size")?;
        self.store.push_str(s);
        Ok([start,len])
    }

    fn occurrence(&mut self,name:&str,role:u32)->Result<(),String>{
        let [p,n]=self.span(name)?;
        self.rows.extend([p,n,role,0]);
        Ok(())
    }

    fn append(&mut self,a:&Activation)->Result<(),String>{
        let [base,_]=self.span(&a.source)?;
        let at=|i:usize|base.checked_add(word_index(i)?).ok_or_else(||String::from("split input size"));
        let first=word_index(self.statements.len()/7)?;
        for n in &a.symbols {
            self.occurrence(n,17)?;
            self.symbols.push(0);
        }
        for (n,refs) in &a.bound {
            let [p,len]=self.span(n)?;
            for u in refs {
                let flags=u.write as u32 | (u.shorthand as u32)<<1 | (u.destructures as u32)<<2 | (u.callee as u32)<<3;
                self.rows.extend([p,len,flags,at(u.at)?]);
                self.uses.extend([0;3]);
            }
        }
        for (n,pos) in &a.globals {
            let [p,len]=self.span(n)?;
            self.rows.extend([p,len,16,at(*pos)?]);
            self.symbols.push(0);
            self.uses.extend([0;3]);
        }
        for s in &a.statements {
            let d=word_index(self.declared.len())?;
            for n in &s.names {
                self.occurrence(n,18)?;
                self.declared.push(0);
            }
            self.statements.extend([at(s.start)?,at(s.end)?,s.hoisted as u32+2*s.live as u32,
                d,word_index(self.declared.len())?,0,0]);
        }
        self.modules.extend([at(a.body.0)?,at(a.body.1)?,first,word_index(self.statements.len()/7)?]);
        for d in &a.dispatches {
            let [p,len]=self.span(&d.test)?;
            self.occurrence(&d.callee,20)?;
            self.dispatch.extend([p,len,0,at(d.at)?]);
        }
        Ok(())
    }

    fn index(&mut self,extra:&[&str])->Result<(),String>{
        for n in extra { self.occurrence(n,19)?; }
        word_index(self.rows.len())?;
        let mut order=vec![0;self.rows.len()/4];
        self.extra.resize(extra.len(),0);
        self.names.resize(self.rows.len()/2,0);
        let n=split_k::web_split_bindings(self.store.as_bytes(),&self.rows,&mut order,
            &mut self.names,&mut self.statements,&mut self.uses,&mut self.declared,
            &mut self.symbols,&mut self.extra,&mut self.dispatch).map_err(|e|format!("{e:?}"))?;
        if n<1 {return Err(format!("split binding error {n}"))}
        self.names.truncate((n as usize-1)*2);
        self.uses.truncate(self.statements.last().copied().unwrap_or(0) as usize*3);
        Ok(())
    }
}

struct ArmFacts {
    f: Facts,
    selectors: Vec<u32>,
    routes: Vec<u32>,
    keys: Vec<String>,
}

fn arm_facts(library:&str, modules:&BTreeMap<&str,String>, selectors:&BTreeMap<(String,String),String>)->Result<ArmFacts,String> {
    let a=read(&arm_source(library)?)?;
    let extra=selectors.keys().map(|(_,c)|c.as_str()).collect::<Vec<_>>();
    let mut f=Facts::default();
    f.append(&a)?;
    f.index(&extra)?;
    let keys=modules.keys().copied().chain(selectors.values().map(String::as_str))
        .map(str::to_owned).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    let mut routes=vec![];
    for key in &keys {
        routes.extend(f.span(key)?);
        routes.push(modules.contains_key(key.as_str()) as u32);
    }
    let mut rows=vec![];
    for (i,((test,_),route)) in selectors.iter().enumerate() {
        rows.extend(f.span(test)?);
        rows.push(f.extra[i]);
        rows.push(keys.binary_search(route).unwrap() as u32);
    }
    Ok(ArmFacts{f,selectors:rows,routes,keys})
}
