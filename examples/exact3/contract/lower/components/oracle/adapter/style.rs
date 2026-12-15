fn tree<'a>(root:&'a Expr,keys:&mut BTreeMap<&'a str,u32>,rows:&mut Vec<u32>,nodes:&mut Vec<&'a Expr>){
    let mut id=u32::MAX;
    let kind=match root{
        Expr::Ternary(..)|Expr::Match{..}=>1,
        Expr::Let{..}=>2,
        Expr::Ident(n,_)=>{
            let next=keys.len() as u32;
            id=*keys.entry(n).or_insert(next);3
        },
        Expr::Str(..)|Expr::Template(..)=>4,
        Expr::Member(..)=>5,_=>0,
    };
    let p=rows.len();
    nodes.push(root);
    rows.extend([kind,0,id]);
    for e in root.operands(){tree(e,keys,rows,nodes);}
    rows[p+1]=nodes.len() as u32;
}

pub(crate) fn style_results(value:&Expr)->impl Iterator<Item=&Expr>{
    let (mut rows,mut nodes)=(Vec::new(),Vec::new());
    tree(value,&mut BTreeMap::new(),&mut rows,&mut nodes);
    let mut ids=vec![0;nodes.len()];
    let n=cl_ffi::ffi::cl_components_results(&rows,&mut ids).unwrap();
    assert_ne!(n,u32::MAX);
    ids.into_iter().take(n as usize).map(move |i|nodes[i as usize])
}
pub(crate) fn style_prop_reads<'a>(value:&'a Expr,derives:&BTreeMap<&str,&'a Expr>)->BTreeSet<&'a str>{
    let (mut rows,mut nodes,mut keys)=(Vec::new(),Vec::new(),BTreeMap::new());
    tree(value,&mut keys,&mut rows,&mut nodes);
    let mut roots=BTreeMap::new();
    for (&name,&expr) in derives{
        roots.insert(name,nodes.len() as u32);
        tree(expr,&mut keys,&mut rows,&mut nodes);
    }
    let mut refs=vec![u32::MAX;keys.len()];
    let mut mask=vec![0;keys.len()];
    for (&name,&id) in &keys{refs[id as usize]=*roots.get(name).unwrap_or(&u32::MAX);}
    assert_eq!(cl_ffi::ffi::cl_components_style_reads(&rows,&refs,&mut mask).unwrap(),0);
    keys.into_iter().filter_map(|(n,i)|(mask[i as usize]==1).then_some(n)).collect()
}

pub(crate) fn is_non_literal_symbol_expr(value:&Expr,props:&BTreeMap<&str,&Ty>,derives:&BTreeMap<&str,&Expr>)->bool{
    let base=if let Expr::Member(b,_,_)=value{Some(&**b)}else{None};
    let name=if let Some(Expr::Ident(n,_))=base{Some(n.as_str())}else{None};
    cl_ffi::ffi::cl_components_symbol(base.is_some(),name.is_some(),name.is_some_and(|n|props.contains_key(n)),
        name.is_some_and(|n|derives.contains_key(n))).unwrap()
}
pub(crate) fn is_numeric_only_sides_expr(value:&Expr,props:&BTreeMap<&str,&Ty>,read_names:&BTreeSet<&str>)->bool{
    let mut rows=Vec::new();
    tree(value,&mut BTreeMap::new(),&mut rows,&mut Vec::new());
    let types:Vec<_>=read_names.iter().map(|n|match props.get(n){Some(Ty::Number)=>1,Some(_)=>2,None=>0}).collect();
    cl_ffi::ffi::cl_components_numeric(&rows,&types).unwrap()
}

pub(crate) fn bundled_family(file:&contract_syntax::File,family_tokens:&BTreeMap<String,Vec<String>>,attrs:&[Attr])->bool{
    use cl_ffi::ffi::cl_components_family;
    let family=|rows:&[Attr]|match rows.iter().find(|a|a.name=="font-family"){
        None=>0,
        Some(a) if crate::Lowerer::literal_family_arms(&a.value)=>1,
        Some(_)=>2,
    };
    let explicit=family(attrs);
    let mut resolved=0;
    let mut class=None;
    let mut usage=0;
    loop{
        match cl_components_family(explicit,resolved,usage).unwrap(){
            0=>return false,1=>return true,
            2=>{
                let style=|name:&str|file.styles.iter().rfind(|s|s.name==name).map(|s|s.attrs.as_slice());
                match crate::class::rows(attrs,&style,&[]){
                    Ok(found)=>{
                        class=found;
                        resolved=1+family(class.as_ref().map_or(attrs,|(_,r)|r.as_slice()));
                    }
                    Err(_)=>resolved=4,
                }
            }
            3=>{
                let rows=class.as_ref().map_or(attrs,|(_,r)|r.as_slice());
                usage=match crate::fonts::font_uses(rows,
                    |n|family_tokens.get(n.trim()).cloned().map(|s|(exact_forma::Kind::Family,s)),
                    |n|file.fonts.iter().any(|f|f.name.eq_ignore_ascii_case(n)).then_some(())){
                    Ok(items) if items.is_empty()=>1,Ok(_)=>2,Err(_)=>3
                };
            }
            _=>panic!("unexpected family response")
        }
    }
}
