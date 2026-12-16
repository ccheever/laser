#[allow(dead_code)]
mod k { include!(env!("LOANQ_ABI")); }

fn sample(state: &k::GcPendingRows, rows: &[k::GcPendingRow], dst: &mut Vec<u64>) {
    let mut total=0_u64;
    let mut row=k::GcPendingRow::default();
    for i in 0..state.count {
        assert!(k::gc_loanq_at(*state,rows,i,&mut row).unwrap());
        total=total.wrapping_mul(65599).wrapping_add(row.payload);
    }
    dst.extend([u64::from(state.count),total]);
}

fn main() {
    let input=std::fs::read_to_string("loanq-input.txt").unwrap();
    let src: Vec<u64>=input.split_whitespace().map(|x| x.parse().unwrap()).collect();
    assert_eq!(src.len(),90);
    let fault=std::env::var("GC_LOANQ_CONTROL").unwrap_or_default();
    let mut dst=Vec::with_capacity(128);
    for keep in [false,true] {
        let mut rows=[k::GcPendingRow::default();12];
        let mut moves=[k::GcPendingRow::default();6];
        let mut spare=rows;
        let mut queue=k::GcPendingRows{count:0,limit:12};
        let mut held=k::GcPendingRows{count:0,limit:6};
        for (i,r) in src.chunks_exact(5).enumerate() {
            let item=k::GcPendingRow{tick:r[0],player:r[1] as u8,view:r[2] as u32,tag:r[3] as u32,contact:0,payload:r[4]};
            if i<6 {
                assert!(k::gc_loanq_edit(&mut held,&mut moves,i as u32,true,&item).unwrap());
            } else {
                let rank=if fault=="skip" && i==11 { 0 } else {
                    k::gc_loanq_admit(&mut queue,&mut rows,&mut held,&mut moves,&item,keep).unwrap()
                };
                dst.push(rank as u64);
                sample(&queue,&rows,&mut dst);
                sample(&held,&moves,&mut dst);
            }
        }
        assert!(k::gc_loanq_argument(queue,&mut rows,2,83).unwrap());
        sample(&queue,&rows,&mut dst);
        let mut copy=k::GcPendingRows{count:0,limit:12};
        assert!(k::gc_loanq_copy(&mut queue,&rows,&mut copy,&mut spare,false).unwrap());
        assert!(k::gc_loanq_remove(&mut copy,&mut spare,2).unwrap());
        sample(&copy,&spare,&mut dst);
    }
    assert_eq!(dst.len(),128);
    if fault=="replace" { dst[6]^=1; }
    for word in dst { println!("{word}"); }
}
