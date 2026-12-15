def transforms(src,replace):
    file=src/'path.rs'
    replace(file,'pub fn map_point(','''let mut dst=[0;2];
        assert!(gp_k::gp_map_point(&self.0.map(f32::to_bits),p[0].to_bits(),p[1].to_bits(),&mut dst).unwrap());
        dst.map(f32::from_bits)''')
    replace(file,'pub fn clip_to_device(','''let input=points.iter().flat_map(|p|p.map(f32::to_bits)).collect::<Vec<_>>();
        let output=crate::adapter::output(|v|gp_k::gp_device_points(&self.0.map(f32::to_bits),&input,v).unwrap()).unwrap();
        output.chunks_exact(2).map(|p|[f32::from_bits(p[0]),f32::from_bits(p[1])]).collect()''')
