mod k { include!(env!("GV_INTERFACE")); }

fn main() {
    let path=std::env::args_os().nth(1).unwrap();
    let rows=std::fs::read_to_string(path).unwrap();
    let mut count=0;
    for line in rows.lines() {
        let mut words=line.split_ascii_whitespace();
        let name=words.next().unwrap();
        let code=words.next().unwrap().parse::<u32>().unwrap();
        let n=words.next().unwrap().parse::<usize>().unwrap();
        let mut values=words.map(|s|s.parse::<u64>().unwrap());
        let mut q:Vec<_>=values.by_ref().take(n).collect();
        let status=include!(env!("GV_CALLS"));
        assert_eq!(status.unwrap(),code,"{count} {name}");
        assert!(q.into_iter().eq(values),"{count} {name}");
        count+=1;
    }
    println!("{count}");
}
