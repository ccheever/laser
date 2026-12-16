// Marshal a preorder sequence. The small representation uses three
// words per node. Restart with a bounded writer before a size can
// narrow. The iterator stack holds references, even for wide lists.
use serde_json::Value;
enum Event<'a> {
    Item(&'a Value, u32),
    Array(std::slice::Iter<'a, Value>, u32),
    Map(serde_json::map::Iter<'a>, u32),
}
fn visit(rows: &[[Value; 3]], mut send: impl FnMut(u32,u32,u64,&str)->bool) -> bool {
    let mut todo = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        if !send(12, (i > 0) as u32, 3, "") { return false; }
        todo.push(Event::Array(row.iter(), 0));
        while let Some(event) = todo.pop() {
            match event {
                Event::Array(mut it, rel) => match it.next() {
                    Some(v) => {
                        todo.push(Event::Array(it, 1));
                        todo.push(Event::Item(v, rel));
                    }
                    None => if !send(9, 0, 0, "") { return false; },
                },
                Event::Map(mut it, rel) => match it.next() {
                    Some((key, v)) => {
                        if !send(3, rel, 0, key) { return false; }
                        todo.push(Event::Map(it, 1));
                        todo.push(Event::Item(v, 2));
                    }
                    None => if !send(10, 0, 0, "") { return false; },
                },
                Event::Item(value, rel) => {
                    let (tag,bits,text) = match value {
                        Value::Null => (0,0,""),
                        Value::Bool(b) => (1+*b as u32,0,""),
                        Value::String(s) => (3,0,s.as_str()),
                        Value::Number(n) => if let Some(u)=n.as_u64() {(4,u,"")}
                            else if let Some(i)=n.as_i64() {(5,i as u64,"")}
                            else {(6,n.as_f64().unwrap().to_bits(),"")},
                        Value::Array(a) => {
                            todo.push(Event::Array(a.iter(), 0));
                            (7,a.len() as u64,"")
                        }
                        Value::Object(o) => {
                            todo.push(Event::Map(o.iter(), 0));
                            (8,o.len() as u64,"")
                        }
                    };
                    if !send(tag,rel,bits,text) { return false; }
                }
            }
        }
    }
    true
}
let mut store = vec![];
let mut cells = vec![];
if visit(rows, |tag,_,bits,text| {
    if tag > 8 { return true; }
    if cells.len() >= REGION_PAGE || text.len() > REGION_PAGE-store.len()
        || (tag>=7 && bits>REGION_PAGE as u64) { return false; }
    if tag == 3 {
        cells.extend([3,store.len() as u32,text.len() as u32]);
        store.extend_from_slice(text.as_bytes());
    } else {
        cells.extend([tag,bits as u32,(bits>>32) as u32]);
    }
    true
}) {
    return write_k(|dst|regions_k::web_regions_quote_rows(&store,&cells,dst)).unwrap();
}
let mut writer = RegionWriter::default();
writer.emit(7,0,0,"");
visit(rows, |tag,rel,bits,text| {
    writer.emit(if tag==12 {7} else {tag},rel,bits,text);
    true
});
writer.emit(9,0,0,"");
writer.text
