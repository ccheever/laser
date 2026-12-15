fn flatten(value:&serde_json::Value,store:&mut Vec<u8>,cells:&mut Vec<u32>){
    use serde_json::Value::*;
    match value {
        Null=>cells.extend([0,0,0]),
        Bool(b)=>cells.extend([1+*b as u32,0,0]),
        String(s)=>{
            cells.extend([3,store.len().try_into().unwrap(),s.len().try_into().unwrap()]);
            store.extend_from_slice(s.as_bytes());
        }
        Number(n)=>{
            let (kind,bits)=if let Some(u)=n.as_u64(){(4,u)}
                else if let Some(i)=n.as_i64(){(5,i as u64)}
                else {(6,n.as_f64().unwrap().to_bits())};
            cells.extend([kind,bits as u32,(bits>>32) as u32]);
        }
        Array(items)=>{
            cells.extend([7,items.len().try_into().unwrap(),0]);
            for item in items {flatten(item,store,cells);}
        }
        Object(items)=>{
            cells.extend([8,items.len().try_into().unwrap(),0]);
            for (key,item) in items {
                flatten(&String(key.clone()),store,cells);
                flatten(item,store,cells);
            }
        }
    }
}
let mut store=vec![];
let mut cells=vec![];
for value in rows.iter().flatten(){flatten(value,&mut store,&mut cells);}
write_k(|dst|regions_k::web_regions_quote_rows(&store,&cells,dst)).unwrap()
