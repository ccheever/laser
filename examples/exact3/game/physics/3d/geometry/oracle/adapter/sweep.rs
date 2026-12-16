pub(crate) fn sweep_regions(
    a:&Part,b:&Part,(travel,last,slop):(f32,V,f32),
    witness_eps:Option<(f32,f32)>,s:&mut GeoScratch,
    rank:impl Fn(V,[V;3],f32,f32)->(f32,f32),
    mut f:impl FnMut(V,f32,f32,f32,Option<Witness>),
)->bool{
    let (mesh,other,reverse)=match kg::p3_sweep_pair(&k_frame(a.0),&k_frame(b.0)).unwrap(){
        1=>(a,b,false),2=>(b,a,true),_=>return false,
    };
    #[cfg(test)]
    let seed=s.unbounded_regions_seed;
    #[cfg(not(test))]
    let seed=false;
    let (near,depth)=witness_eps.unwrap_or_default();
    let request=kg::P3GeoSweep{
        cluster:mesh.1.try_into().unwrap(),travel,last:kv(last),slop,
        side:kv(s.side.unwrap_or_default()),has_side:s.side.is_some(),
        reverse,seed,witness:witness_eps.is_some(),near,depth,
    };
    let (frame,store)=(k_frame(mesh.0),k_store(mesh.0));
    let (shape,points)=(k_frame(other.0),k_store(other.0));
    let mut at=0;
    let v=|row:&[u32]|V::new(f32::from_bits(row[0]),f32::from_bits(row[1]),f32::from_bits(row[2]));
    loop{
        let scan=kg::p3_sweep_scan(&frame,store,&shape,points,&request,at,&mut s.k_axes).unwrap();
        if scan.status==8{
            let n=kg::bank::p3_bank_grow(s.k_axes.len().try_into().unwrap(),128).unwrap() as usize;
            assert!(n>s.k_axes.len(),"sweep axes exceed one ABI slice");
            s.k_axes.resize(n,0);
            continue;
        }
        assert_eq!(scan.status,0);
        if scan.i==u32::MAX{return true;}
        at=scan.next;
        let t=scan.local;
        s.k_ranks.clear();
        for row in s.k_axes.chunks_exact(4).take(scan.count as usize){
            let (gap,time)=rank(v(row),[rv(t.a),rv(t.b),rv(t.c)],scan.eps,f32::from_bits(row[3]));
            s.k_ranks.extend([gap,time]);
        }
        // A short clip loan retries selection without repeating rank calls.
        let best=loop{
            let b=kg::p3_sweep_pick(&frame,store,&shape,points,&scan,&request,&s.k_axes,&s.k_ranks,
                &mut s.k_poly,&mut s.k_buffer,&mut s.k_hits).unwrap();
            if b.count!=u32::MAX {break b;}
            let grow=|n:usize,m|kg::bank::p3_bank_grow(n.try_into().unwrap(),m).unwrap() as usize;
            let poly=grow(s.k_poly.len(),24);
            let hits=grow(s.k_hits.len(),64);
            assert!(poly>s.k_poly.len() || hits>s.k_hits.len(),"clip exceeds one ABI slice");
            s.k_poly.resize(poly,0);
            s.k_buffer.resize(poly,0);
            s.k_hits.resize(hits,0);
        };
        if best.count==0 {f(rv(best.n),best.gap,scan.eps,best.share,None);}
        for hit in s.k_hits.chunks_exact(8).take(best.count as usize){
            f(rv(best.n),best.gap,scan.eps,best.share,Some(Witness{
                a:v(hit),b:v(&hit[3..]),feature:[hit[6],hit[7]],
            }));
        }
    }
}
