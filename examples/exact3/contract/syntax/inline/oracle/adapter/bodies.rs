let x=d.put(called);
let y=d.list(&compiled.iter().cloned().collect::<Vec<_>>());
let plan=d.run(56,x,y,0);
for task in d.get::<Vec<usize>>(d.at(plan,2)){
    let index=d.at(task as u64,0);
    let mut child=called.clone();
    child.components[0]=called.components[index as usize].clone();
    child.routes=d.get(d.at(task as u64,1));
    let (ex,errors)=expand_prepared(&child,capture_callers,false,Some(compiled),sites,&BTreeMap::new(),None);
    let fields=[d.put(&ex.root),d.list(&errors),d.list(&ex.instances)];
    let reply=d.row(0,0,&fields);
    let view=d.run(57,plan,index,reply);
    if view!=0{called.components[index as usize].view=d.get(view);}
}
let indices=d.get::<Vec<usize>>(d.at(plan,3));
for &idx in &indices{calls::hygiene(&mut called.components[idx].actions,records);}
d.run(58,plan,0,0);
for idx in indices{
    called.components[idx].view=d.get(d.at(d.at(d.at(plan,0),idx),16));
}
(d.get(d.at(plan,4)),d.get(d.at(plan,5)))
