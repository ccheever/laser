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
    let mut scratch=kg::p3_scratch_create(0,536870911).unwrap();
    #[cfg(test)]
    {
        scratch.nodes=s.node_visits;
        scratch.triangles=s.triangle_tests;
    }
    let result=kg::p3_owned_source_contact(reverse,&k_frame(mesh.0),k_store(mesh.0),&k_frame(other.0),k_store(other.0),&request,&mut scratch).unwrap();
    assert_eq!(result.status,0);
    #[cfg(test)]
    {
        s.node_visits=scratch.nodes;
        s.triangle_tests=scratch.triangles;
    }
    poly::patch(result.patch)
}
