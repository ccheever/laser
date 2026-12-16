fn arm_source(library:&str)->Result<String,String> {
    super::split_write(library.len()+4,|dst|split_k::web_split_arm_source(library.as_bytes(),dst))
        .map_err(|e| if e=="split error -3" {"The shared library does not open as one function".into()} else {e})
}

pub(super) fn move_arms(library:&str,modules:&mut BTreeMap<&str,String>,selectors:&BTreeMap<(String,String),String>)->Result<String,String> {
    let ArmFacts{f,selectors,routes,keys}=arm_facts(library,modules,selectors)?;
    let mut mark=vec![0;f.names.len()*2];
    let mut graph=vec![0;f.statements.len()/7*5];
    let mut ends=vec![0;keys.len()];
    let out=super::split_write(f.store.len()+2048,|dst| split_k::web_split_arms(f.store.as_bytes(),&f.names,
        &f.modules,&f.statements,&f.declared,&f.uses,&f.symbols,&f.dispatch,&selectors,&routes,
        &mut mark,&mut graph,dst,&mut ends)).map_err(|e|match e.as_str() {
            "split error -4"=>"The library's turn is not one function declaration".to_owned(),
            _=>e
        })?;
    if out.is_empty() {return Ok(library.to_owned())}
    let mut start=0;
    for (key,end) in keys.iter().zip(ends) {
        let stop=end as usize;
        if stop>start {
            let module=modules.get_mut(key.as_str()).unwrap();
            module.push_str(&out[start..stop]);
            super::data_arms::parses(module)?;
        }
        start=stop;
    }
    super::data_arms::parses(&out[start..])?;
    Ok(out[start..].to_owned())
}
