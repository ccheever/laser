fn pair_request(last:V,slop:f32,s:&GeoScratch)->kg::P3GeoMeshRequest {
    #[cfg(test)]
    let seed=s.span_admission_seed;
    #[cfg(not(test))]
    let seed=false;
    let [a,b]=s.capsule_travel.unwrap_or_default().map(kv);
    kg::P3GeoMeshRequest {
        cluster:0,last:kv(last),slop,
        side:kv(s.side.unwrap_or_default()),has_side:s.side.is_some(),
        travel:kg::P3GeoTravel{present:s.capsule_travel.is_some(),a,b},seed,
    }
}
