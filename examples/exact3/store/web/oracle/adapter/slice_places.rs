struct SlicePlaces {
    state:[u32;3],
    pins:Vec<[u64;4]>,
}

impl SlicePlaces {
    fn new(parts:&[Part])->Self {
        let places=parts.iter().map(|p|[p.file as u64,p.offset]).collect::<Vec<_>>();
        let mut result=Self{state:[0;3],pins:vec![[0;4];parts.len()]};
        assert!(crate::k::sw_slice_map(&mut result.state,result.pins.as_flattened_mut(),places.as_flattened()).unwrap());
        result
    }
}
