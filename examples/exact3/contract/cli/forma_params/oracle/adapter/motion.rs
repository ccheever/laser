    let mut packet=crate::fp::Packet::new(2);
    let mut held=Vec::new();
    for c in &file.components {
        contract_syntax::Node::walk(&c.view).for_each(|n| {
            if let contract_syntax::Node::Element { attrs,span,.. }=n {
                let name=packet.string(&sources.path(*span).to_string_lossy());
                for a in attrs {
                    let mut spans=Vec::new();
                    literal_spans(&a.value,&mut spans);
                    for v in spans {
                        let path=packet.string(&sources.path(v).to_string_lossy());
                        held.push(packet.tuple(&[path,v.line,v.col,v.end_col,name,span.line,span.col]));
                    }
                }
            }
        });
    }
    let held=packet.list(&held);
    packet.put(0,held);
    let mut records=Vec::new();
    for node in &nodes {
        let mut bindings=Vec::new();
        for b in node["bindings"].as_array().into_iter().flatten(){
            let row=b["row"].as_str().map_or(u32::MAX,|s|packet.string(s));
            let attr=b["attr"].as_str().map_or(u32::MAX,|s|packet.string(s));
            let [file,l,h,c,d]=fp_place(&mut packet,&b["at"]);
            bindings.push(packet.tuple(&[row,attr,file,l,h,c,d]));
        }
        let bindings=packet.list(&bindings);
        let [file,l,h,c,d]=fp_place(&mut packet,node);
        records.push(packet.tuple(&[file,l,h,c,d,bindings]));
    }
    let records=packet.list(&records);
    packet.put(1,records);
    let start=packet.0.len();
    let mut hits=vec![0;nodes.len()];
