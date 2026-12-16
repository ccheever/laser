fn walk_cases() {
    for source in [
        fixture(1),fixture(3),fixture(50),
        "component App\n  view\n    column\n      text \"A\"\n      column\n        text \"B\"\n      text \"C\"\n".into(),
        "component App\n  state local = false\n  view\n    column\n      if local\n        text \"Left\"\n      else\n        text \"Right\"\n      text \"End\"\n".into(),
        "members App\n  state selected = false\n".into(),
    ] {
        for moved in [false,true] {
            let mut file=contract_syntax::parse(&source).unwrap();
            if moved {
                if file.components.is_empty(){continue;}
                file.members=file.components.pop();
            }
            let (items,members,roots,edges)=edit_node_table(&file);
            let order=nodes(&file).map(|node|items.iter().position(|v|std::ptr::eq(*v,node)).unwrap()).collect::<Vec<_>>();
            println!("{}",serde_json::json!(["walk",source,moved,members,roots,edges,order]));
        }
    }
}
