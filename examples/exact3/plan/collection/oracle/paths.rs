use exact_plan::{builder::PlanBuilder, collection::*, TypeKind};
include!(env!("PATHS_BINDINGS"));

struct Seed(u64);

impl Seed {
    fn draw(&mut self, n:usize)->usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize)%n
    }

    fn path(&mut self) -> String {
        let chunks=["~0","~1","~01","~","~2","0","123","/","","雪","é","a","b","/x","//",
                    "errors","errors0","/errors","/data","\0","\n","\r\n","９","١","❤","🍓"];
        let mut path=String::from(["/","/errors","/123","/a","","/","/"][self.draw(7)]);
        if self.draw(64)==0 {
            path.push_str(&"/".repeat(124+self.draw(6)));
        }
        for _ in 0..self.draw(14) { path.push_str(chunks[self.draw(chunks.len())]); }
        path
    }
}

fn put(out:&mut Vec<u8>,s:&[u8]) {
    out.extend((s.len() as u32).to_le_bytes());
    out.extend(s);
}

fn main() {
    let mut b=PlanBuilder::new(1,2);
    let s=b.primitive(TypeKind::String);
    let n=b.primitive(TypeKind::Number);
    let t=b.primitive(TypeKind::Bool);
    let opt=b.option(s);
    let unit=b.primitive(TypeKind::Unit);
    let normal=b.record("Row",&[("a",s),("b",opt),("c",n),("d",t),("x/y",n)]);
    let odd=b.record("Odd",&[("a",unit),("b",s)]);
    let plan=b.plan();
    let wire=plan.encode();
    let mut seed=Seed(0xe4c3b9ab2c91fd57);
    let pool=["","/a","/b","/a/b","/a/","/","/x~1y","/x/y","/x","/雪/","/~3","/雪","/c","/x",""];
    let mut counts=[0usize;5];
    for batch in 0..2000 {
        let mut input=Vec::new();
        let mut expected=Vec::new();
        let mut offsets=Vec::new();
        for case in 0..500 {
            offsets.push((input.len(),expected.len()));
            let mut path=seed.path().into_bytes();
            if seed.draw(8)==0 {
                let i=seed.draw(path.len()+1);
                path.insert(i,(batch*500+case) as u8);
            }
            put(&mut input,&path);
            let valid=std::str::from_utf8(&path).ok();
            let graph=valid.is_some_and(served_graphql_pointer);
            expected.push(graph as u8);
            counts[0]+=1;
            counts[1]+=graph as usize;
            counts[2]+=valid.is_none() as usize;
            if let Some(tokens)=valid.and_then(parse_field_pointer) {
                counts[3]+=1;
                expected.extend((tokens.len() as u32).to_le_bytes());
                for part in tokens { put(&mut expected,part.as_bytes()); }
            } else {
                expected.extend(u32::MAX.to_le_bytes());
            }
            let shape=if seed.draw(6)==0 {odd} else {normal};
            let count=seed.draw(9);
            input.extend(shape.0.to_le_bytes());
            input.extend((count as u32).to_le_bytes());
            let mut ptrs=Vec::new();
            for _ in 0..count {
                let p=if seed.draw(6)==0 {seed.path()} else {pool[seed.draw(pool.len())].to_string()};
                put(&mut input,p.as_bytes());
                ptrs.push(p);
            }
            let bad=invalid_field_pointer(plan,shape,&ptrs);
            counts[4]+=bad.is_some() as usize;
            expected.extend(bad.map_or(u32::MAX,|i| i as u32).to_le_bytes());
        }
        let mut out=vec![0;expected.len()];
        let n=ffi::plan_paths_batch(&wire,&input,&mut out).unwrap() as usize;
        if out!=expected || n!=out.len() {
            let at=expected.iter().zip(&out).position(|(a,b)|a!=b).unwrap_or(n.min(out.len()));
            let case=offsets.partition_point(|&(_,end)|end<=at).saturating_sub(1);
            let start=offsets[case].0;
            let end=offsets.get(case+1).map_or(input.len(),|pair|pair.0);
            std::fs::write("different-paths.bin",&input).unwrap();
            panic!("batch {batch} case {case} at {at}, got {n} of {}, input {:?}",out.len(),&input[start..end]);
        }
    }
    println!("{counts:?}");
}
