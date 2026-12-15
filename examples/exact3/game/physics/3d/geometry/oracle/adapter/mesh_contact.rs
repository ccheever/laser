fn cluster_patch(g:&Geometry,cluster:usize,other:&Geometry,last:V,slop:f32,s:&mut GeoScratch)->Patch {
    #[cfg(test)]
    let seed=s.span_admission_seed;
    #[cfg(not(test))]
    let seed=false;
    let [a,b]=s.capsule_travel.unwrap_or_default().map(kv);
    let request=kg::P3GeoMeshRequest{
        cluster:cluster.try_into().unwrap(),last:kv(last),slop,
        side:kv(s.side.unwrap_or_default()),has_side:s.side.is_some(),
        travel:kg::P3GeoTravel{present:s.capsule_travel.is_some(),a,b},seed,
    };
    loop {
        let result=kg::p3_mesh_contact(&k_frame(g),k_store(g),&k_frame(other),k_store(other),&request,
            &mut s.k_poly,&mut s.k_buffer,&mut s.k_hits).unwrap();
        if result.status==8 {
            let n=(s.k_poly.len()/3*2).max(8);
            s.k_poly.resize(n*3,0);
            s.k_buffer.resize(n*3,0);
            s.k_hits.resize(n*8,0);
            continue;
        }
        assert_eq!(result.status,0);
        #[cfg(test)]
        {
            s.node_visits+=u64::from(result.visits);
            s.triangle_tests+=u64::from(result.tests);
        }
        return poly::patch(result.patch)
    }
}
