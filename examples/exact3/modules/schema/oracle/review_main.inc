// Re-evaluate the entire population, including all previously differing
// inputs. Check an independent digest over the historical subset's exact
// input, verdict and Rust bytes so generator drift cannot retire a case.
fn main() {
    use schema_k::*;
    use sha2::{Digest, Sha256};
    let masks: Vec<Vec<u8>> = include_str!("review-cases.hex").lines().map(|s|
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()
    ).collect();
    let mut hashes=[Sha256::new(),Sha256::new(),Sha256::new()];
    let mut totals=BTreeMap::new();
    let mut diagnostics=BTreeMap::new();
    let mut w=vec![0;4096];
    let mut t=vec![0;4096];
    let mut d=vec![0;4096];
    let mut typed=Vec::new();
    review_sources(|job,i,seed,s,rust| {
        let entry=match job {
            "parse_read"=>0, "module_schema_from_toml"=>1, "protocol_schema_from_toml"=>2,
            _=>unreachable!()
        };
        let (ok,want)=match rust {Ok(v)=>(true,v), Err(e)=>(false,e.into_bytes())};
        let counts=if seed==8888 { &mut diagnostics } else { &mut totals };
        let counts=counts.entry(job).or_insert([0_usize;3]);
        counts[usize::from(!ok)]+=1;
        let j=i+if seed==202 {500_000} else {0};
        if seed!=8888 && masks[entry][j/8] & (1<<(j%8)) != 0 {
            counts[2]+=1;
            let h=&mut hashes[entry];
            for n in [s.len(),want.len(),usize::from(ok)] { h.update((n as u32).to_le_bytes()); }
            h.update(s);
            h.update(&want);
        }
        typed.clear();
        let result=loop {
            let value=if !typed.is_empty() {
                ms_materialize(&typed,&mut w,&mut d)
            } else if entry==0 {
                ms_parse_read(s,&mut w,&mut d)
            } else if entry==1 {
                ms_module_schema_from_toml(s,&mut w,&mut t,&mut d)
            } else {
                ms_protocol_schema_from_toml(s,&mut w,&mut t,&mut d)
            }.unwrap_or_else(|e|panic!("{job} seed {seed} #{i} trapped {e:?}"));
            if value == -1 {
                let next=(w.len()*2).min(u32::MAX as usize);
                assert!(next>w.len(),"{job} exhausted ABI storage");
                w.resize(next,0); t.resize(next,0); d.resize(next,0);
            } else if entry!=0 && value>=0 && typed.is_empty() {
                assert!(ok,"unexpected acceptance {job} seed {seed} #{i}");
                typed.push(if entry==1 {27} else {29});
                typed.extend_from_slice(&d[..value as usize]);
            } else { break value }
        };
        let len=want.len() as i64;
        if result != (if ok {len} else {-3-len}) || d.get(..want.len())!=Some(want.as_slice()) {
            let n=if result>=0 {result} else {(-3-result).max(0)} as usize;
            panic!("{job} seed {seed} #{i} input {:?}\nRust {ok} {:?}\nK {result} {:?}",
                String::from_utf8_lossy(s),String::from_utf8_lossy(&want),String::from_utf8_lossy(&d[..n]));
        }
    });
    let digests=hashes.map(|h|format!("{:x}",h.finalize()));
    println!("{}",serde_json::json!({"entries":totals,"historical_sha256":digests,"seeds":[303,101,202],"diagnostic_seed":8888,"diagnostics":diagnostics}));
}
