    let names=Names::new(parsed.iter().flatten().flat_map(|d| {
        d.tokens.iter().chain(&d.icons).map(|t|t.name.value.as_str())
            .chain(d.dials.iter().map(|x|x.name.value.as_str()))
    }));
    let mut fields=Fields::default();
    let mut put=|op,s:&str|fields.add(op,s);
    for (text,design) in texts.iter().zip(&parsed) {
        let Some(d)=design else {put(0,text); continue};
        put(1,&d.name);
        for (tag,items) in [(2,&d.tokens),(3,&d.icons),(13,&d.params)] {
            for t in items {
                put(tag,&t.name.value);
                if tag!=13 {
                    match &t.kind {None=>put(4,""),Some(k)=>put(5,k)}
                }
                let value=if tag==13 {28} else {6};
                put(value,&t.value.value);
                for w in &t.whens {
                    put(7,"");
                    for (key,v) in &w.conds {put(8,key);put(9,v);}
                    put(10,"");
                    put(value,&w.value.value);
                }
                if tag!=13 {
                    for (key,v) in &t.meta {put(11,key);put(12,v);}
                }
                put(26,"");
            }
        }
        for c in &d.components {
            put(27,&c.name.value);
            for p in &c.params {
                put(14,&p.name.value);
                put(15,&p.kind);
                put(12,&p.value.value);
                match &p.range {
                    Some((a,b))=>{put(16,a);put(17,b);}
                    None=>put(4,""),
                }
            }
            put(26,"");
        }
        put(18,"");
        for a in &d.axes {
            put(19,&a.name.value);
            for v in &a.values {put(20,v);}
            put(21,"");
        }
        put(22,"");
        for dial in &d.dials {put(20,&dial.name.value);}
        match &d.exports {
            Some(exports)=>{
                put(24,"");
                for e in exports {put(20,&e.value);}
                put(25,"");
            }
            None=>put(23,""),
        }
    }
    fields.write(&names)
