pub(crate) fn source_contact(end:Option<usize>,a:&Part,b:&Part,(last,slop):(V,f32),s:&mut GeoScratch)->Patch{
    let mode=kg::p3_source_route(end.map_or(u32::MAX,|v|v.try_into().unwrap()),k_frame(a.0).tag,k_frame(b.0).tag).unwrap();
    let (mesh,other,reverse)=match mode{
        0=>return contact(a,b,last,slop,s),
        1=>(a,b,false),
        2=>(b,a,true),
        3=>return Patch::default(),
        _=>unreachable!()
    };
    #[cfg(test)]
    let seed=s.span_admission_seed;
    #[cfg(not(test))]
    let seed=false;
    let request=kg::P3GeoMeshRequest{
        cluster:mesh.1.try_into().unwrap(),last:kv(last),slop,
        side:kv(s.side.unwrap_or_default()),has_side:s.side.is_some(),
        travel:kg::P3GeoTravel::default(),seed,
    };
    loop{
        let r=kg::p3_source_contact(reverse,&k_frame(mesh.0),k_store(mesh.0),&k_frame(other.0),k_store(other.0),&request,
            &mut s.k_poly,&mut s.k_buffer,&mut s.k_hits).unwrap();
        if r.status==8{
            let n=(s.k_poly.len()/3*2).max(8);
            s.k_poly.resize(n*3,0);
            s.k_buffer.resize(n*3,0);
            s.k_hits.resize(n*8,0);
            continue;
        }
        assert_eq!(r.status,0);
        #[cfg(test)]
        {
            s.node_visits+=u64::from(r.visits);
            s.triangle_tests+=u64::from(r.tests);
        }
        return poly::patch(r.patch)
    }
}
