// Convert borrowed serde nodes into tagged ABI rows. Strings stay raw.
// K supplies punctuation, number formatting, quoting and inline escaping.
#[derive(Default)]
struct MutationCensus {
    rows:Vec<k::WebMutationValue>,
    bytes:Vec<u8>,
}
impl MutationCensus {
    fn word(&mut self,kind:u32,bits:u64) {
        self.rows.push(k::WebMutationValue{kind,start:0,end:0,bits});
    }
    fn text(&mut self,s:&str) {
        let start=self.bytes.len().try_into().unwrap();
        self.bytes.extend_from_slice(s.as_bytes());
        self.rows.push(k::WebMutationValue{kind:6,start,end:self.bytes.len().try_into().unwrap(),bits:0});
    }
    fn value(&mut self,v:&serde_json::Value) {
        use serde_json::Value;
        match v {
            Value::Null=>self.word(0,0),
            Value::Bool(b)=>self.word(1+*b as u32,0),
            Value::String(s)=>self.text(s),
            Value::Number(n)=> {
                if let Some(x)=n.as_u64(){self.word(3,x);}
                else if let Some(x)=n.as_i64(){self.word(4,x as u64);}
                else {self.word(5,n.as_f64().unwrap().to_bits());}
            }
            Value::Array(a)=>{
                self.word(7,a.len() as u64);
                for item in a {self.value(item);}
            }
            Value::Object(o)=>{
                self.word(8,o.len() as u64);
                for (key,item) in o {self.text(key);self.value(item);}
            }
        }
    }
}
