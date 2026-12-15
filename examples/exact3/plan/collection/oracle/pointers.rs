use exact_plan::{builder::PlanBuilder, collection::*, TypeKind};

fn bytes(out: &mut Vec<u8>, value: &[u8]) {
    out.extend((value.len() as u32).to_le_bytes());
    out.extend(value);
}

fn main() {
    let mut trace = Vec::new();
    let mut paths: Vec<String> = ["", "no", "/", "//", "///", "/0", "/123/result", "/errors",
        "/errors/x", "/errors0", "/Errors", "/data", "/a/~/b", "/a~", "/~2", "/~~1", "/~0",
        "/~1", "/~01", "/~10~01", "/~1~0//", "/a\0b", "/雪/☃", "/１２３", "/٢/3",
        "/1234a", "/a//b/", "/~1first", "/0~1", "/a/~2"].map(String::from).into();
    for depth in [126, 127, 128] {
        paths.push("/x".repeat(depth));
        paths.push("/".repeat(depth));
    }
    let mut state = 0x4127bc83u32;
    let mut draw = |m| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state as usize) % m
    };
    for _ in 0..192 {
        let mut path = String::from("/");
        for _ in 0..draw(18) {
            path.push_str(["~", "~1", "~0", "é", "x", "/", "0", "2", "7", "\0", "//"][draw(11)]);
        }
        paths.push(path);
    }
    trace.extend((paths.len() as u32).to_le_bytes());
    for path in &paths {
        bytes(&mut trace, path.as_bytes());
        trace.push(served_graphql_pointer(path) as u8);
        match parse_field_pointer(path) {
            Some(parts) => {
                trace.extend((parts.len() as u32).to_le_bytes());
                for part in parts {
                    bytes(&mut trace, part.as_bytes());
                }
            }
            None => trace.extend(u32::MAX.to_le_bytes()),
        }
    }

    let mut builder = PlanBuilder::new(1,2);
    let s = builder.primitive(TypeKind::String);
    let n = builder.primitive(TypeKind::Number);
    let b = builder.primitive(TypeKind::Bool);
    let opt = builder.option(s);
    let unit = builder.primitive(TypeKind::Unit);
    let shape = builder.record("Row", &[("a", s), ("b", opt), ("c", n), ("d", b), ("x/y", n)]);
    let other = builder.record("Odd", &[("a", unit), ("b", s)]);
    let plan = builder.plan();
    bytes(&mut trace, &plan.encode());
    let mut cases = vec![vec![], vec![""], vec!["", "", "", "", ""], vec!["", "/a"], vec!["/z","/z","/z"],
        vec!["/z", "/z", "/z/x"], vec!["/a","/ab"], vec!["/a/b",""], vec!["/c","/c",""],
        vec!["/t/x", "/s/x", "/s", "/t"], vec!["/z", "/z", "/z", "bad"], vec!["/a/b", "/a"],
        vec!["/x~1y", "", "", "", ""], vec!["/x/y","","","","","bad"], vec!["/a", "/a/~1", "/a", "/a"],
        vec!["/c", "/c", ""], vec!["/d", "/c", "/a", "/b"], vec!["", "", "/a", "/a/b"],
        vec!["//", "/", "/x", "/y"], vec!["/雪/x", "/a", "/雪", "/a/x"]];
    let pool = ["","/a","/b","/a/z","/a/a","/c","/~1","/x~1y","/x/y","/x","/","/x/","/q","/é","bad","/~3"];
    for _ in 0..137 {
        cases.push((0..draw(7)).map(|_|pool[draw(pool.len())]).collect());
    }
    for id in [shape, other] {
        trace.extend(id.0.to_le_bytes());
        trace.extend((cases.len() as u32).to_le_bytes());
        for case in &cases {
            let ptrs: Vec<_> = case.iter().map(|p| p.to_string()).collect();
            trace.extend((ptrs.len() as u32).to_le_bytes());
            for p in &ptrs {
                bytes(&mut trace, p.as_bytes());
            }
            let bad = invalid_field_pointer(plan,id,&ptrs).map_or(u32::MAX, |i|i as u32);
            trace.extend(bad.to_le_bytes());
        }
    }
    std::fs::write("pointers.bin", trace).unwrap();
}
