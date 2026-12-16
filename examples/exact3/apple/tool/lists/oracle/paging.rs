fn paging() {
    // The scenario, cold route and expected route come directly from
    // the two Rust walk constructors. The observations are synthetic.
    for (scenario, cold, url) in walks() {
        for development in [true, false] {
            for mode in ["offset", "drag"] {
                let walk = Walk { scenario, cold, url, development };
                let run = |paths: &[usize], frames: &[u32], pos: &[f64], flags: u32, rails: &[f64], integer: bool| {
                    let rail = |r: &[f64]| {
                        let mut v=json!(r);
                        if integer && !r.is_empty() { v[0]=json!(r[0] as i64); }
                        v
                    };
                    let rows: Vec<_> = frames.iter().enumerate().map(|(i, mask)| {
                        let visible = ["Record B","Record C","Record D","Record E"]
                            .iter().enumerate().filter(|(k,_)| mask & (1 << k) != 0)
                            .map(|(_,s)| *s).collect::<Vec<_>>();
                        let step = (0..4).find(|k| mask & (16 << k) != 0)
                            .map(|k| format!("end-{}",k+2));
                        json!({
                            "mounted":flags&1!=0, "nodePresent":flags&2!=0,
                            "sameView":flags&4!=0,"follows":flags&8!=0,
                            "chromeScroll":if flags&16!=0 { 7 } else { 0 }, "node":7,
                            "url":if flags&32!=0 { url } else { "/lost" },
                            "loading":flags&64!=0,"refusal":if flags&128!=0 { "" } else { "refused" },
                            "visibleRows":visible, "step":step,
                            "offset":pos[2*i], "maximum":pos[2*i+1],
                            "before": rail(&rails[..rails.len().min(2)]), "after": rail(&rails[rails.len().min(2)..])
                        })
                    }).collect();
                    let err = qualify(walk,mode,paths,&rows).err().map(|e| e.to_string());
                    let messages = ["no frames","expected requests","remain addressable",
                        "Record B in order","Record C in order","Record D in order","Record E in order",
                        "absent from the final","end of 2 rows","end of 3 rows","end of 4 rows","end of 5 rows",
                        "missing initial rail","missing grown rail","60-point rail change"];
                    let code = err.as_ref().map_or(0,|e|
                        messages.iter().position(|s|e.contains(s)).expect(e)+1);
                    println!("{}",json!(["walk",scenario,cold,url,development,mode,paths,frames,pos,flags,rails,integer,code,err]));
                };
                let paths = [1,2,3,4];
                let frames = [17,34,68,136];
                let pos = [100.;8];
                let rails = [250.,100.,250.,160.];
                run(&paths,&frames,&pos,255,&rails,true);
                if development || mode!="offset" { continue; }
                if scenario=="resize" {
                    run(&paths,&frames,&pos,255,&rails,false);
                    for n in 0..4 {run(&paths,&frames,&pos,255,&rails[..n],true);}
                    for (i,x) in [(0,249.),(2,251.),(3,159.49),(3,159.5),(3,160.5),(3,160.51)] {
                        let mut r = rails; r[i]=x;
                        run(&paths,&frames,&pos,255,&r,true);
                    }
                }
                if scenario!="nested" {continue;}
                run(&[],&[],&[],0,&[],true);
                for bad in [&[1,2,3][..],&[1,2,3,4,5],&[2,2,3,4],&[1,3,2,4],&[1,2,3,3]] {
                    run(bad,&frames,&pos,0,&rails,true);
                }
                for i in 0..8 { run(&paths,&frames,&pos,255^(1<<i),&rails,true); }
                for i in 0..4 {
                    let mut f=frames; f[i] &= 240;
                    run(&paths,&f,&pos,255,&rails,true);
                    f[i]=15;
                    run(&paths,&f,&pos,255,&rails,true);
                    for x in [99.49,99.5,100.5,100.51] {
                        let mut p=pos; p[2*i]=x;
                        run(&paths,&frames,&p,255,&rails,true);
                    }
                }
                run(&paths,&[31,32,68,136],&pos,255,&rails,true);
                run(&paths,&frames,&[0.;8],255,&rails,true);
            }
        }
    }
}
