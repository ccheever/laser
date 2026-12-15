    fn new(at: usize, end: usize, depth: usize, slots: Vec<Slot>) -> Self {
        let input=slots.iter().flat_map(|s|match s {
            Slot::Held(r)=>[0,r.start,r.end],
            Slot::Fresh(r)=>[1,r.start,r.end],
            Slot::Created(_)=>unreachable!(),
        }).collect::<Vec<_>>();
        let splice=Self::original_new(at,end,depth,slots);
        let parts=splice.parts.iter().flat_map(|s|match s {
            Part::Held(r)=>[0,r.start,r.end],
            Part::Fresh(r)=>[1,r.start,r.end],
        }).collect::<Vec<_>>();
        let held=splice.held.iter().flat_map(|&(a,b,c)|[a,b,c]).collect::<Vec<_>>();
        if let Ok(path)=std::env::var("CE_SPLICE") {
            use std::io::Write as _;
            let mut f=std::fs::OpenOptions::new().append(true).open(path).unwrap();
            writeln!(f,"[{:?},{:?},{:?}]",input,parts,held).unwrap();
        }
        splice
    }
