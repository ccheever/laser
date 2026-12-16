let file=d.put(ctx.file);
let mut pairs=Vec::new();
for (name,value) in child_subst{
    let data=[d.text(name),d.put(value)];
    pairs.push(d.row(0,0,&data));
}
let values=d.row(1,0,&pairs);
let readers=ctx.clock_readers.get_or_init(||clock_readers(ctx.file));
let mut clock=[Vec::new(),Vec::new()];
for reader in readers{
    match reader{Reader::Call(n)=>clock[0].push(n.to_string()),Reader::Derive(n)=>clock[1].push(n.to_string())}
}
let clk=d.list(&clock);
let component=d.put(c);
let plan=d.run(59,component,values,clk);
let names=d.at(plan,0);
let shared:BTreeSet<String>=d.get::<Vec<String>>(names).into_iter().collect();
if shared.is_empty(){return Ok(());}
let map=derives.iter().map(|(b,e)|(b.name.clone(),e.clone())).collect();
let mut subst=Subst::new(&map,ctx.records).with_value_only(value_names);
let x=d.list(view);
let groups=d.run(60,x,d.at(plan,1),file);
for group in d.get::<Vec<usize>>(groups){
    let mut refused=None;
    for task in d.get::<Vec<usize>>(group as u64){
        let parent=d.at(task as u64,0);
        let slot=d.at(task as u64,1) as usize;
        let expr=subst_expr(&d.get(d.at(parent,slot)),&mut subst);
        let mut reply=d.put(&expr);
        if d.run(34,reply,names,0)!=0{
            match derives::share_props(&expr,&shared,&c.name){
                Ok(e)=>reply=d.put(&e),
                Err(e)=>{refused.get_or_insert(e);}
            }
        }
        d.reply(parent,slot,reply);
    }
    if let Some(e)=refused{
        *view=Cow::Owned(d.get(x));
        return Err(e);
    }
}
*view=Cow::Owned(d.get(x));
Ok(())
