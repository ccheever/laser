#[allow(dead_code,unused_imports)] #[path="flowabi/flow.rs"] mod flow;
fn bits(n:usize,seed:u32)->u32 {
    [0,0x80000000,0x7f800000,0xff800000,0x7fc12345,1,0x80000001,0x43480000,
     0x42c80000,0x43960000,0x43c80000,seed,seed,seed,seed,seed][n%16]
}
fn main(){
    let mut f=flow::host::Session::new(1).unwrap();
    f.create(0).unwrap();
    let mut row=[0u32;3];
    let mut wire=[0u8;28];
    assert_eq!(f.flow_step(0,0,0,0,&mut row).unwrap(),0);
    assert!(!f.flow_end(0,0,&mut wire).unwrap());
    let mut seed=0x54ad_u32;
    let mut n=0;
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    for i in 0..rounds {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let scroll_y=f32::from_bits(bits(i,seed));
        let viewport_h=f32::from_bits(bits(i/16,seed.rotate_left(11)));
        let emit_all=if i%3==1 {seed|1} else {0};
        let count=(seed>>29) as usize;
        assert!(f.flow_begin(0,count as u32,emit_all,scroll_y.to_bits(),viewport_h.to_bits()).unwrap());
        assert!(!f.flow_end(0,0,&mut wire).unwrap());
        assert_eq!(f.flow_step(0,0,0,0,&mut row[..2]).unwrap(),0);
        let vis_top=(scroll_y-100.0).max(0.0);
        let vis_bot=scroll_y+viewport_h.max(200.0)+100.;
        let mut cursor_y=0.0f32;
        let mut total_lines=0u32;
        let mut visible_count=0u32;
        let mut rows=Vec::new();
        let mut op=f.flow_step(0,0,0,0,&mut row).unwrap();
        for j in 0..count {
            assert_eq!(op,if emit_all!=0 {2} else {1},"i={i} j={j}");
            assert_eq!(row[0],j as u32);
            let lines=if j==3 {u32::MAX} else {j as u32};
            let block=if emit_all==0 {0} else {((seed>>8)%4096) as i32};
            let height=match (i+j)%8 {0=>0,1=>i32::MAX,2=>6400,_=>(seed%6000) as i32};
            let h=block.saturating_add(height) as f32/64.;
            let top=cursor_y;
            rows.push([j as u32,top.to_bits(),h.to_bits()]);
            total_lines=total_lines.saturating_add(lines);
            op=f.flow_step(0,block,height,lines,&mut row).unwrap();
            if emit_all!=0 && top+h>=vis_top && top<=vis_bot {
                assert_eq!(op,3);
                assert_eq!(row,rows[j]);
                visible_count+=1;
                op=f.flow_step(0,0,0,0,&mut row).unwrap();
            }
            cursor_y+=h+10.;
        }
        if emit_all==0 {
            for &r in &rows {
                if f32::from_bits(r[1])+f32::from_bits(r[2])<vis_top {continue;}
                if f32::from_bits(r[1])>vis_bot {break;}
                assert_eq!(op,4,"i={i} {r:?}");
                assert_eq!(row,r);
                visible_count+=1;
                op=f.flow_step(0,0,0,0,&mut row).unwrap();
            }
        }
        assert_eq!(op,5,"i={i} scroll={scroll_y:?} viewport={viewport_h:?} row={row:?} seed={seed}");
        assert_eq!(f.flow_step(0,0,0,0,&mut row).unwrap(),0);
        assert!(!f.flow_end(0,0,&mut wire[..27]).unwrap());
        let reflow_ns=u64::from(seed)*0x100000001;
        assert!(f.flow_end(0,reflow_ns,&mut wire).unwrap());
        assert!(!f.flow_end(0,0,&mut wire).unwrap());
        let mut expected=[0;28];
        // HEADER
        assert_eq!(wire,expected,"i={i} scroll={scroll_y:?} view={viewport_h:?}");
        n+=1;
    }
    println!("{n}");
}
