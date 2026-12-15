// Flatten immutable Oxc facts. Names are lexical slots shared by the modules.
// The input contains no movement decision, rewrite, edges or output strings.
#[derive(Default)]
struct Facts {
    store: String,
    names: Vec<u32>,
    modules: Vec<u32>,
    statements: Vec<u32>,
    declared: Vec<u32>,
    uses: Vec<u32>,
    symbols: Vec<u32>,
    dispatch: Vec<u32>,
}
impl Facts {
    fn span(&mut self,s:&str)->[u32;2] {
        let start=self.store.len();
        self.store.push_str(s);
        [u32::try_from(start).unwrap(),u32::try_from(s.len()).unwrap()]
    }
    fn pack(inputs:&[Activation],extra:&[&str])->Self {
        let mut f=Self::default();
        let mut names=BTreeSet::new();
        for a in inputs {
            names.extend(a.symbols.iter().map(String::as_str));
            names.extend(a.bound.keys().map(String::as_str));
            names.extend(a.globals.iter().map(|(n,_)| n.as_str()));
        }
        names.extend(extra.iter().copied());
        let ids:BTreeMap<_,_>=names.into_iter().enumerate().map(|(i,n)|(n,i as u32)).collect();
        for name in ids.keys() {
            let span=f.span(name);
            f.names.extend(span);
        }
        for a in inputs {
            let [base,_]=f.span(&a.source);
            let start=f.statements.len() as u32/7;
            let mut uses=vec![];
            for (n,refs) in &a.bound {
                for u in refs {
                    let flags=u.write as u32 | (u.shorthand as u32)<<1 | (u.destructures as u32)<<2 | (u.callee as u32)<<3;
                    uses.push((u.at,ids[n.as_str()],flags));
                }
            }
            for (n,at) in &a.globals {uses.push((*at,ids[n.as_str()],16));}
            for n in &a.symbols {f.symbols.push(ids[n.as_str()]);}
            for (n,_) in &a.globals {f.symbols.push(ids[n.as_str()]);}
            uses.sort_unstable();
            let mut refs=uses.into_iter().peekable();
            for s in &a.statements {
                let d=f.declared.len() as u32;
                f.declared.extend(s.names.iter().map(|n|ids[n.as_str()]));
                let u=f.uses.len() as u32/3;
                while let Some(&(at,id,flags))=refs.peek() {
                    if at>=s.end {break}
                    refs.next();
                    if at>=s.start {f.uses.extend([base+at as u32,id,flags]);}
                }
                f.statements.extend([base+s.start as u32,base+s.end as u32,s.hoisted as u32+2*s.live as u32,
                    d,f.declared.len() as u32,u,f.uses.len() as u32/3]);
            }
            f.modules.extend([base+a.body.0 as u32,base+a.body.1 as u32,start,f.statements.len() as u32/7]);
            for d in &a.dispatches {
                let [p,n]=f.span(&d.test);
                f.dispatch.extend([p,n,ids[d.callee.as_str()],base+d.at as u32]);
            }
        }
        f
    }
    fn names_for(&self,values:&[&str])->Vec<u32> {
        values.iter().map(|v|self.names.chunks_exact(2).position(|r| {
            &self.store[r[0] as usize..(r[0]+r[1]) as usize]==*v
        }).unwrap() as u32).collect()
    }
}

struct ArmFacts {
    f: Facts,
    selectors: Vec<u32>,
    routes: Vec<u32>,
    keys: Vec<String>,
}

fn arm_facts(library:&str, modules:&BTreeMap<&str,String>, selectors:&BTreeMap<(String,String),String>)->Result<ArmFacts,String> {
    let body=library.strip_prefix("function regionLibrary($c){").and_then(|s|s.strip_suffix('}'))
        .ok_or("The shared library does not open as one function")?;
    let a=read(&format!("export default function($c){{{body}}}"))?;
    let extra=selectors.keys().map(|(_,c)|c.as_str()).collect::<Vec<_>>();
    let mut f=Facts::pack(&[a],&extra);
    let keys=modules.keys().copied().chain(selectors.values().map(String::as_str))
        .map(str::to_owned).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    let mut routes=vec![];
    for key in &keys {
        routes.extend(f.span(key));
        routes.push(modules.contains_key(key.as_str()) as u32);
    }
    let mut rows=vec![];
    for ((test,callee),route) in selectors {
        rows.extend(f.span(test));
        rows.extend(f.names_for(&[callee]));
        rows.push(keys.binary_search(route).unwrap() as u32);
    }
    Ok(ArmFacts{f,selectors:rows,routes,keys})
}
