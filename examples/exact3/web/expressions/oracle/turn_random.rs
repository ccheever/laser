
mod k { include!("expressions.rs"); }

// The same Rust guard and injected slot/resource facts as the fixed vectors.
// Missing and repeated hooks compete in the order of the four rewrites.
fn main() {
    let seed=0x6dac0123u64;
    let mut state=seed;
    let hooks=["entry.status='Consumed';resource.pending=false;",
        "if(!kind)resource.value=value;gates();render();return 'Accepted';",
        "if(resource.enabled)ask(index,before[index]===false);else cancel(resource);",
        "gates();render();"];
    let mut first=vec![0;8192];
    let mut second=vec![0;8192];
    let mut dst=vec![0;8192];
    let mut accepted=0;
    let mut rejected=[0usize;4];
    for i in 0..1_000_000 {
        state^=state<<13;
        state^=state>>7;
        state^=state<<17;
        let count=(state%4) as u32;
        let gated=count>0 && state&4!=0;
        let reads=state&8!=0;
        let finite=state&16!=0;
        let slots=(state>>5)%32;
        let plan=Plan {resources:(0..count).map(|_|Row{gate:vec![1;gated as usize]}).collect(),
            slots:vec![0;slots as usize],recover:count==1 && !gated && !reads};
        let mut input=format!("{i}é\n");
        for j in 0..4 {
            let index=if state&1024!=0 {3-j} else {j};
            let hook=hooks[index];
            let bits=state>>(12+6*j);
            match bits%8 {
                0=>(),
                1=>input.push_str(&hook.repeat(2)),
                2=>input.push_str(&hook[..bits as usize%hook.len()]),
                _=>input.push_str(hook)
            }
            if bits&8!=0 {input.push_str("🙂\0\n");}
        }
        let mut js=String::new();
        let want=guard_resource_turn(&plan,&mut js,input.clone(),finite);
        let n=k::web_dataset_turn(slots as u32,finite,gated,&mut dst).unwrap();
        assert_eq!(n,js.len() as i64,"turn {state} {input:?}");
        assert_eq!(&dst[..n as usize],js.as_bytes(),"turn {state} {input:?}");
        let n=k::web_dataset_guard_runtime(input.as_bytes(),count,gated,reads,&mut first,&mut second,&mut dst).unwrap();
        let (n,want)=match want {
            Ok(s)=>{accepted+=1;(n,s)}
            Err(error)=>{
                assert!((-7..=-4).contains(&n),"refusal {error} returned {n} for {state} {input:?}");
                rejected[(-4-n) as usize]+=1;
                (k::web_dataset_turn_error(n,&mut dst).unwrap(),error)
            }
        };
        assert_eq!(n,want.len() as i64,"runtime {state} {input:?}");
        assert_eq!(&dst[..n as usize],want.as_bytes(),"runtime {state} {input:?}");
    }
    println!("{{\"seed\":{seed},\"accepted\":{accepted},\"refusals\":{rejected:?}}}");
}
