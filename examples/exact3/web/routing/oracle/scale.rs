include!("webrouting.rs");
use std::{collections::HashSet, hint::black_box, time::Instant};

fn main() {
    for size in [10_000, 20_000, 40_000, 80_000] {
        for split in [false, true] {
            let mut text=String::new();
            let mut ends=vec![];
            for i in 0..size {
                if i!=0 && !split {text.push('/')}
                text.push_str(&format!(":p{i}"));
                if split {ends.push(text.len() as u32)}
            }
            if !split {ends.push(text.len() as u32)}
            let reference=||{
                let mut first=HashSet::new();
                let mut names=vec![];
                let mut start=0;
                for &end in &ends {
                    for name in text[start..end as usize].split('/').filter_map(|p|p.strip_prefix(':')) {
                        if first.insert(name) {names.push(name)}
                    }
                    start=end as usize;
                }
                names
            };
            let laser=||{
                let mut spans=vec![0;size*3];
                let mut work=[0;2];
                let n=ffi::web_routing_names(text.as_bytes(),&ends,u32::MAX,&mut spans,&mut work).unwrap();
                assert_eq!(n,size as i64);
                let names: Vec<_>=spans.chunks_exact(3)
                    .map(|r|&text[r[0] as usize..][..r[1] as usize]).collect();
                (names,work)
            };
            for trial in 0..5 {
                let run_r=||{let start=Instant::now();let v=black_box(reference());(v,start.elapsed().as_nanos())};
                let run_k=||{let start=Instant::now();let v=black_box(laser());(v,start.elapsed().as_nanos())};
                let ((names,r),((got,work),k))=if trial%2==0 {(run_r(),run_k())}else{let v=run_k();(run_r(),v)};
                assert_eq!(names,got);
                println!("{size} {} {trial} {r} {k} {} {} {}",ends.len(),work[0],work[1],size*12);
                assert!(work[1]<=2*size as u64,"{} chain visits for {size} names",work[1]);
            }
        }
    }
}
