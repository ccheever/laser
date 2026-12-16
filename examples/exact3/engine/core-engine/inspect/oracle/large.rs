// Exercise the real Vec and ABI at the original 2^32-70 regression.
// Check every byte against Rust, keeping only one large image alive.
fn main(){
    let mut count=0;
    for line in include_str!("large.tsv").lines().skip(1) {
        let v:Vec<usize>=line.split_whitespace().map(|n|n.parse().unwrap()).collect();
        let (url,plan,total)=(v[0],v[1],v[2]);
        let e=CoreEngine {
            width:1.,height:2.,font:3.,url:"/".repeat(url),session:Some(Session(plan)),
            queue:Size(3),turn:7,
            window:Window{fold:Fold{posture:1,cols:2,rows:3,separating:true},
                regions:Regions{present:true},keyboard_height:4.,rooted:true,back_to_first_tab:false,
                intents:Size(4),surface_messages:Size(5)},
            view:View{generation:6,scene:Scene(false,true,true),sites:Sites{roots:()}}
        };
        let check=|c:CanonicalCore| {
            assert_eq!(c.work_bytes,total);
            assert_eq!(c.bytes.len(),total);
            assert!(c.bytes[24..24+url].iter().all(|&b|b==b'/'));
            assert!(c.bytes[37+url..37+url+plan].iter().all(|&b|b==0x5a));
            let fixed=[&c.bytes[..24],&c.bytes[24+url..37+url],&c.bytes[37+url+plan..]].concat();
            (fixed,c.opaque,c.boundary_violations,c.work_items,c.work_bytes)
        };
        let stock=check(e.canonical(Default::default()));
        eprintln!("stock {url} {plan} {}",stock.4);
        assert_eq!(stock,check(e.adapted(Default::default())));
        count+=1;
    }
    println!("{count}");
}
