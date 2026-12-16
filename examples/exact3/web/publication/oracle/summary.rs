use std::{collections::BTreeMap, hint::black_box, time::Instant};
mod k { include!(env!("BINDINGS")); }

fn rust(rows: &[String]) -> String {
    let mut counts = BTreeMap::<&str, usize>::new();
    for id in rows {
        *counts.entry(id.as_str()).or_default() += 1;
    }
    counts.into_iter().map(|(id,count)| format!("{id}: {count}")).collect::<Vec<_>>().join("; ")
}

fn laser(rows: &[String]) -> String {
    // Include the full forwarding cost, including packing the borrowed keys.
    let mut ids = Vec::new();
    let mut ends = Vec::new();
    let mut errors = Vec::new();
    for id in rows {
        ids.extend_from_slice(id.as_bytes());
        ends.push(ids.len().try_into().unwrap());
        errors.push(1);
    }
    let mut dst = vec![0; ids.len() + 16 * rows.len()];
    let n = k::web_publication_summary(&ids,&ends,&errors,&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

fn timed(rows: &[String], f: fn(&[String])->String) -> (String,u128) {
    let start=Instant::now();
    let text=black_box(f(black_box(rows)));
    (text,start.elapsed().as_nanos())
}

fn main() {
    let rounds:usize=std::env::args().nth(1).unwrap_or_else(||"1".into()).parse().unwrap();
    for n in [1000,10000,40000] {
        let mut rows: Vec<_>=(0..n).map(|i|format!("id-{i:08}")).collect();
        for i in 0..rounds {
            let (a,b)=if i%2==0 {(timed(&rows,rust),timed(&rows,laser))} else {
                let k=timed(&rows,laser);
                (timed(&rows,rust),k)
            };
            let c=timed(&rows,rust);
            assert!(a.0==b.0 && b.0==c.0,"summary mismatch n={n} pair={i}");
            println!("{n} {} {} {} {}",a.0.len(),a.1,b.1,c.1);
        }
        if rounds>1 {
            rows.reverse();
            assert!(laser(&rows)==rust(&rows),"descending n={n}");
        }
    }
}
