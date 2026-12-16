include!("adapter.rs");
use contract::gallery::cells as reference;
include!("measurement.in");

fn v(p: &str, o: &[&str]) -> (String, Vec<String>) {
    (p.into(), o.iter().map(|s| s.to_string()).collect())
}

#[derive(Default)]
struct Text<'a> {
    strings: Vec<&'a str>,
}

impl<'a> Text<'a> {
    fn id(&mut self, s: &'a str) -> u32 {
        if let Some(i) = self.strings.iter().position(|&t| t == s) {
            return i.try_into().unwrap();
        }
        self.strings.push(s);
        (self.strings.len()-1).try_into().unwrap()
    }

    fn pack(&mut self, variants: &'a Variants) -> Vec<u32> {
        let mut words = Vec::new();
        for (p, options) in variants {
            words.push(self.id(p));
            words.push(options.len().try_into().unwrap());
            words.extend(options.iter().map(|s| self.id(s)));
        }
        words
    }
}

fn check_catalog(variants:&Variants,log:bool){
    let want=reference(variants);
    let indices:Vec<u32>=want.iter().map(|row|
        row.iter().zip(&want[0]).position(|(a,b)|a!=b).unwrap_or(row.len()) as u32).collect();
    let (got,changed)=catalog(variants);
    assert_eq!(got,want,"{variants:?}");
    assert_eq!(changed,indices,"{variants:?}");
    if !log { return; }
    let mut strings=Vec::new();
    let mut data=Vec::new();
    for (k,values) in variants {
        data.extend([strings.len(),values.len()]);
        strings.push(k);
        for value in values {
            data.push(strings.len());
            strings.push(value);
        }
    }
    let mut text=Vec::new();
    let mut ends=Vec::new();
    for s in &strings {
        text.extend_from_slice(s.as_bytes());
        ends.push(text.len());
    }
    let index=|s:&String|strings.iter().position(|&x|x==s).unwrap();
    let mut codes=vec![want[0].len()];
    for (k,v) in want.iter().flatten() {
        codes.extend([index(k),index(v)]);
    }
    println!("{text:?}\t{ends:?}\t{data:?}\t{codes:?}\t{indices:?}");
}

fn generate(count:usize) {
    let mut seed=783u32;
    let mut rand=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>8};
    let symbols=["","α","\r\n","\0","a","☃","z","a\u{301}"];
    let mut checked=0;
    for i in 0..count {
        let mut variants=vec![];
        for _ in 0..rand()%5 {
            let name=symbols[rand() as usize%symbols.len()];
            let mut values=vec![];
            for _ in 0..rand()%4 {
                let v=match rand()%3 {
                    0=>char::from_u32(rand()%0x110000).unwrap_or('\u{fffd}').to_string(),
                    1=>format!("{i}"),
                    _=>symbols[rand() as usize%symbols.len()].to_string(),
                };
                values.push(v);
            }
            variants.push((name.to_string(),values));
        }
        check_catalog(&variants,false);
        checked+=1;
    }
    println!("seed 783 pairs {checked}");
}

fn main() {
    let batch=std::env::args().nth(1).as_deref()==Some("catalog");
    let example = include!("unit.in");
    let workload = vec![v("tone",&["quiet","loud",""]),v("compact",&["false","true"]),
                        v("unused",&[]),v("tone",&["first","last"])];
    if std::env::args().nth(1).as_deref()==Some("bench") {
        assert_eq!(cells(&workload),reference(&workload));
        return measure("cells",2000,&|| reference(&workload),&|| cells(&workload));
    }
    let mut inputs = vec![example, vec![], workload, vec![v("x",&[])],
                          vec![v("名前",&["","é","é"])],vec![v("",&["a"]),v("b",&[]) ]];
    let mut seed=917u32;
    let mut draw=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); seed>>16};
    for _ in 0..24 {
        inputs.push((0..draw()%5).map(|_| ((draw()%3).to_string(),
            (0..draw()%4).map(|_|(draw()%7).to_string()).collect())).collect());
    }
    for variants in inputs {
        if batch {check_catalog(&variants,true); continue;}
        let want=reference(&variants);
        assert_eq!(cells(&variants),want);
        let mut dict=Text::default();
        let data=dict.pack(&variants);
        let mut codes=vec![want[0].len() as u32];
        for (key,val) in want.iter().flatten() {
            codes.extend([dict.id(key),dict.id(val)]);
        }
        println!("{data:?}\t{codes:?}");
    }
    if batch {generate(std::env::var("GALLERY_COUNT").ok().map(|s|s.parse().unwrap()).unwrap_or(1_000_000));}
}
