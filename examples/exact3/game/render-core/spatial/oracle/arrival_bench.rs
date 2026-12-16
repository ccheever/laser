// Compare the stamped representation with the same layout and callbacks in
// optimized Rust. These runs never require the optional 2^32nd slot.
mod typed {
    use super::*;
    pub struct Spatial {
        pub mesh: Vec<k::RcSpatialMesh>, pub ids: Vec<u32>, pub queued: Vec<u32>, pub arrival:u32,
    }
    impl Spatial { fn queue(&mut self,i:u32) { self.queued.push(i); } }
    fn publish_rows(rows:&mut [k::RcSpatialMesh],last:&mut k::RcSpatialMesh,extra:bool,
                    changes:&[k::RcSpatialUpdate],mode:u32,epoch:u32)->Option<u64> {
        if mode>2 || changes.is_empty() || mode==0 && changes.len()!=1 || mode==2 && epoch==0 {
            return Some(0)
        }
        if changes.iter().any(|c| c.index as usize>=rows.len()) {return Some(0)}
        let mut next=epoch;
        if mode==1 {
            next=next.wrapping_add(1);
            if next==0 {
                for row in rows.iter_mut() {row.stamp=0}
                if extra {last.stamp=0}
                next=1;
            }
        }
        for change in changes {
            rows[change.index as usize]=k::RcSpatialMesh{
                local:change.local,stamp:if mode==0 {0} else {next}};
        }
        Some(1<<32|u64::from(next))
    }
    fn subscribers(rows:&[k::RcSpatialMesh],_:&k::RcSpatialMesh,_:bool,
                   ids:&[u32],live:&[u8],batch:bool,id:u32,epoch:u32,hits:&mut [u32])->Option<u64> {
        if ids.len()!=live.len() || hits.len()<ids.len() || batch && epoch==0 {return Some(0)}
        let mut n=0;
        for (i,&index) in ids.iter().enumerate() {
            let matched=if batch {rows.get(index as usize).is_some_and(|r|r.stamp==epoch)}
                        else {index==id};
            if matched && live[i]!=0 {hits[n]=i as u32; n+=1;}
        }
        Some(1<<32|n as u64)
    }
    include!("typed.rs");
}
fn bench_arrival() {
    use std::hint::black_box;
    const N:usize=4096;
    let b=Box3{lo:-Vec3::ONE,hi:Vec3::ONE};
    let ids=(0..N as u32).map(|i|i*37%N as u32).collect::<Vec<_>>();
    let live=(0..N).map(|i|(i%8!=1).then_some(())).collect::<Vec<_>>();
    let (mut stock,mut port)=stores(b,N,ids.clone(),live.clone(),1);
    let mut other=Sink{rows:live,table:typed::Spatial{
        mesh:port.table.mesh.clone(),ids,queued:vec![],arrival:1},touched:vec![]};
    let rust_bytes=stock.table.bounds.capacity()*std::mem::size_of::<Box3>();
    let k_bytes=port.table.mesh.capacity()*std::mem::size_of::<k::RcSpatialMesh>();
    assert_eq!(rust_bytes,24*N);
    assert_eq!(k_bytes,28*N);
    let mut csv=String::from("updates,round,first,rust_ns,k_ns,control_ns,typed_ns,digest,rust_bytes,k_bytes\n");
    for size in [1,65,512] {
        let batches:Vec<Vec<_>>=(0..32).map(|round|(0..size).map(|i|{
            let index=(round*71+i*31)%N;
            (BoundId(7,0,index as u32),-Vec3::ONE,Vec3::ONE*((index+1) as f32))
        }).collect()).collect();
        macro_rules! timed {
            ($sink:expr) => {{
                let mut hash=0u64;
                let t=std::time::Instant::now();
                for step in 0..256 {
                    $sink.table.queued.clear();
                    $sink.touched.clear();
                    $sink.arriving_bounds(black_box(&batches[step%32]));
                    black_box(&$sink.table);
                    black_box(&$sink.touched);
                    for &v in &$sink.table.queued {
                        hash=hash.wrapping_mul(31).wrapping_add(u64::from(v));
                    }
                }
                (t.elapsed().as_nanos(),hash)
            }}
        }
        for round in 0..24 {
            let mut times=[0;4];
            let mut hash=[0;4];
            for pos in 0..4 {
                let arm=(round+pos)%4;
                (times[arm],hash[arm])=match arm {
                    0|2=>timed!(stock),
                    1=>timed!(port),
                    _=>timed!(other)
                };
            }
            assert!(hash.iter().all(|h|*h==hash[0]));
            check_arrival(&stock,&port);
            assert_eq!(stock.touched,other.touched);
            for (b,row) in stock.table.bounds.iter().zip(&other.table.mesh) {
                assert_eq!(bits(*b),words(row.local));
            }
            if round>=3 {
                let [a,b,c,d]=times;
                csv.push_str(&format!("{size},{},{},{a},{b},{c},{d},{},{rust_bytes},{k_bytes}\n",round-3,round%4,hash[0]));
            }
        }
    }
    std::fs::write("arrivals.csv",csv).unwrap();
}
