fn declarations(texts:&[(String,String)],parse:bool)->Vec<u8>{
    let mut data=Vec::new();
    let mut rows=Vec::new();
    for (p,t) in texts {
        let mut row=json!({"path":p});
        if parse && p.ends_with(".contract") {
            if let Ok(f)=contract_syntax::parse(t) {
                row["style"]=json!(f.styles.iter().map(|x|&x.name).collect::<Vec<_>>());
                row["component"]=json!(f.components.iter().map(|x|&x.name).collect::<Vec<_>>());
            }
        }
        rows.push(row);
    }
    crate::fe_packet::pack(&mut data,&Value::Array(rows));
    data
}
