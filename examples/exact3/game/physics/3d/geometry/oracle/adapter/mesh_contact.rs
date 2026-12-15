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
    let mut scratch=kg::p3_scratch_create(0,536870911).unwrap();
    #[cfg(test)]
    {
        scratch.nodes=s.node_visits;
        scratch.triangles=s.triangle_tests;
    }
    let result=kg::p3_owned_mesh_contact(&k_frame(g),k_store(g),&k_frame(other),k_store(other),&request,&mut scratch).unwrap();
    assert_eq!(result.status,0);
    #[cfg(test)]
    {
        s.node_visits=scratch.nodes;
        s.triangle_tests=scratch.triangles;
    }
    poly::patch(result.patch)
}
