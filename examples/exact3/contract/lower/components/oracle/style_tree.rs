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
