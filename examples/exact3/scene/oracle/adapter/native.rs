fn native_packet(table:&serde_json::Value, cfg:bool) -> Vec<u8> {
    use serde_json::Value;
    fn number(b:&mut Vec<u8>,n:usize){b.extend(u32::try_from(n).unwrap().to_le_bytes())}
    fn text(b:&mut Vec<u8>,s:&str){number(b,s.len());b.extend(s.as_bytes())}
    fn name(v:&Value)->&str{v.as_str().or(v["name"].as_str()).unwrap()}
    let mut b=vec![];
    number(&mut b,cfg as usize);
    let tables=table["tables"].as_array().unwrap();
    number(&mut b,tables.len());
    for row in tables {text(&mut b,row["feature"].as_str().unwrap_or_default())}
    for key in ["scope_schemes","scope_accents","native_events","native_field_events"] {
        let rows=table[key].as_array();
        number(&mut b,rows.map_or(u32::MAX as usize,Vec::len));
        for row in rows.into_iter().flatten(){
            if row.is_array(){
                number(&mut b,row[1].as_u64().unwrap() as usize);
                text(&mut b,name(&row[0]));
            }else{text(&mut b,name(row))}
        }
    }
    let commands=table["native_commands"].as_object();
    number(&mut b,commands.map_or(u32::MAX as usize,|m|m.len()));
    for (name,id) in commands.into_iter().flatten(){
        text(&mut b,name);
        number(&mut b,id.as_u64().unwrap() as usize);
    }
    let traits=table["field_traits"].as_object().unwrap();
    number(&mut b,traits.len());
    for (key,rows) in traits{
        text(&mut b,key);
        let rows=rows.as_array().unwrap();
        number(&mut b,rows.len());
        for row in rows{
            text(&mut b,row[0].as_str().unwrap());
            text(&mut b,name(&row[1]));
            text(&mut b,row[2].as_str().unwrap_or_default());
        }
    }
    b
}
