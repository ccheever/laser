use exact_apple_account_origin::wait_ns;
use std::time::{Duration, Instant};

fn main() {
    headers();
    let epoch = Instant::now();
    let mut seed = 417u64;
    // tests/lifecycle.rs idle_law, a_request_in_flight_with_no_deadline...
    for delta in [0,1,5_000_000, u32::MAX as u64, 1 << 42].into_iter()
        .chain((0..8).map(|_| {seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1); seed >> 10})) {
        for (at,now) in [(0,delta),(delta,0)] {
            for (s,p) in [(false,false),(true,true),(false,true),(true,false)] {
                let answer=wait_ns(s,p.then_some(epoch+Duration::from_nanos(at)),epoch+Duration::from_nanos(now));
                println!("pub fn test_ao_wait_{delta}_{now}_{s}_{p}() -> bool:\n\treturn ao_wait(settled: {s},present: {p},at: {at},now: {now})=={answer}");
            }
            if delta==0 {break}
        }
    }
}

fn literal(bytes:&[u8])->String {
    let body:String=bytes.iter().map(|b|format!("\\x{b:02x}")).collect();
    format!("b\"{body}\"")
}

fn headers() {
    use exact_apple_account_origin::{encode_headers,decode_headers};
    let mut inputs=vec![vec![],vec![255;4],b"X-Note: one\nInjected: two\n".to_vec()];
    for (id,fields) in [
        vec![("X-Note","one\nInjected: two"),("Authorization","Bearer t"),("Empty","")],
        vec![("A","b")],vec![("Location","https://elsewhere.example/")],vec![("",""),("🍎","é\0")],
    ].into_iter().enumerate(){
        let pairs:Vec<_>=fields.iter().map(|&(n,v)|(n.to_string(),v.to_string())).collect();
        let bytes=encode_headers(&pairs);
        println!("pub fn test_ao_encode_{id}() -> bool:\n\tvar dst: FixedArray[u8,{}]=fixed_new()",bytes.len());
        let mut p=0;
        for field in fields.iter().flat_map(|&(a,b)|[a,b]){
            println!("\tif ao_encode(s: {},edit dst: dst.as_mut_slice().tail_mut({p}))!={}: return false",literal(field.as_bytes()),4+field.len());
            p+=field.len()+4;
        }
        println!("\treturn dst.as_slice().eq_at(0,{})",literal(&bytes));
        if id==1 {
            for i in 1..bytes.len(){ inputs.push(bytes[..i].to_vec()); }
            let mut bad=bytes.clone(); bad[4]=255; inputs.push(bad);
            let mut bad=bytes.clone(); bad[9]=255; inputs.push(bad);
        }
        inputs.push(bytes);
    }
    for (id,bytes) in inputs.iter().enumerate(){
        let expected=decode_headers(bytes);
        println!("pub fn test_ao_decode_{id}() -> bool:\n\tvar spans: FixedArray[u64,16]=fixed_new()\n\tlet n=ao_decode(s: {},edit spans: spans.as_mut_slice())",literal(bytes));
        if let Some(fields)=expected {
            let mut start=4;
            for (i,text) in fields.iter().flat_map(|(a,b)| [a,b]).enumerate(){
                let end=start+text.len();
                println!("\tif spans[{i}]!={}: return false",start+(end<<32));
                start=end+4;
            }
            println!("\treturn n=={}",fields.len()*2);
        } else {println!("\treturn n== -1");}
    }
}
