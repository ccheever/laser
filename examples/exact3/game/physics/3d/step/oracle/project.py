from pathlib import Path
faults={"canonical":"[0.;3]","inverse":"v","charge":"Ok(0)","stamp":"0","wakes":"()",
        "transport":"Ok([0.;3])","idle":"false","batch_test":"false","rediscover":"0","retry":"false"}

def install(src,skip=False):
    p=src/"lib.rs"
    code=p.read_text().replace("[v.x, v.y, v.z].map(norm_zero)","step::canonical(v)").replace("q.inverse().rotate(v)","step::inverse(q,v)")
    p.write_text(code)
    p=src/"step.rs"
    code=p.read_text()
    bridge=Path(__file__).with_name("adapter").joinpath("bridge.rs").read_text()
    if skip:
        for name,ret in faults.items():
            at=bridge.index("{",bridge.index("fn "+name+"("))+1
            bridge=bridge[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+ret+';}'+bridge[at:]
    def replace(a,b,s):
        nonlocal code
        i=code.index(a)
        code=code[:i]+s+"\n    "+code[code.index(b,i):]
    replace("if !fresh\n        && cold.pending","scratch.clear();",
            "if idle(fresh,cold.pending!=0,!b.frontier.is_empty(),!d.movers.is_empty(),ground.pending()){")
    replace("b.epoch = b.epoch.wrapping_add","scratch\n        .gather_work",
            "let stamped=stamp(b,d.slots.len().max(d.adjacent.len()));")
    replace("let batch = b.frontier.len()", "if batch {","let batch=batch_test(b.frontier.len(),d.colliders);")
    replace("for &p in &b.tested[first..]","for &j in b.newly.iter()",
            """wakes(&b.awake,epoch,&b.tested[first..],
            |i|d.get(i).and_then(|p|p.collider).is_some_and(|c|c.sensor),&mut b.newly);""")
    replace("let admitted = l.scratch_bytes(ground.scratch()", "let soft = SoftCoeffs",
            "let admitted=charge(&l,false,ground.scratch(),b.tested.len() as u64,scratch.bodies.len() as u64)?;")
    replace("let bytes = l.scratch_bytes(admitted, sweeps", "scratch.solve(",
            "let bytes=charge(&l,true,admitted,sweeps,rows)?;")
    replace("let impulse = check_vec3(old * v.jn", "                    }",
            """let [j,x,y]=transport(old,u,t,p.n,t1,t2,[v.jn[j],v.jt1[j],v.jt2[j]],mu)?;
                        r.j[i]=j;
                        r.t[i]=[x,y];""")
    replace("expanded |= local == Some(true);","b.extra.push(p);",
            """let flags=rediscover(local,b.tested.binary_search(&p).is_ok(),b.culled.binary_search(&p).is_ok(),b.extra.contains(&p));
        expanded |= flags&1!=0;
        if flags&2!=0{""")
    code=code.replace("ground.retry() || expanded || b.extra.len() > n","retry(ground.retry(),expanded,n,b.extra.len())")
    p.write_text(code+"\n"+bridge)

# record_continuations writes the pinned inputs. Use Cargo's default
# selection, preserving the original ignored status on both sides.
checks=["--test","observe","--test","play","--test","drawn","--","--test-threads=1"]
suites=[("tick","3d",checks),("stock-tick","3d",checks),("hulls","hulls",["--","--test-threads=1"])]
