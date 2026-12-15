pub(crate) fn preserve_viewport_rows<T,E>(
    plan:&mut exact_plan::Plan,
    specialize:impl FnOnce(&mut exact_plan::Plan)->Result<T,E>
)->Result<T,E>{
    let (names,values):(Vec<_>,Vec<_>)=plan.resources.iter().filter(|r|platform(plan,r))
        .map(|r|(r.name.0,(r.initial,r.initial_args,r.reader))).unzip();
    let result=specialize(plan)?;
    for row in &mut plan.resources {
        let i=k::web_viewport_restore(&names,row.name.0).unwrap();
        if i>=0 {(row.initial,row.initial_args,row.reader)=values[i as usize];}
    }
    Ok(result)
}
