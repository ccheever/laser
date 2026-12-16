fn main(){
    for line in std::fs::read_to_string("messages.tsv").unwrap().lines(){
        let v=line.split('\t').collect::<Vec<_>>();
        let key=v[1].parse::<u64>().unwrap();
        let a=v[2];let b=v[3];
        let count=v[4].parse::<u64>().unwrap();
        let icons=v[5].parse::<u64>().unwrap();
        let text=match v[0]{
            "0"=>match key{ARMS _=>unreachable!()},
            "1"=>{
                let total=key;
                let path=a;
                let axes=v[6].parse::<u64>().unwrap();
                let tuples=v[7].parse::<u64>().unwrap();
                let mut out=String::new();
                macro_rules! print {($($arg:tt)*)=>{{out=format!($($arg)*);}}}
                SUMMARY
                out
            }
            "2"=>{let started=(u128::from(count)<<64)|u128::from(icons);format!("{}-{started:x}",key)}
            "3"=>format!("forma-{}-{}.tmp",a,key),
            _=>unreachable!()
        };
        println!("{}",text.as_bytes().iter().map(|b|format!("{b:02x}")).collect::<String>());
    }
}
