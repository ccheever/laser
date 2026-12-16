def transforms(src,replace):
    file=src/'path.rs'
    replace(file,'pub fn map_point(','''let mut dst=[0;2];
        assert!(gp_k::gp_map_point(&self.0.map(f32::to_bits),p[0].to_bits(),p[1].to_bits(),&mut dst).unwrap());
        dst.map(f32::from_bits)''')
    replace(file,'pub fn clip_to_device(','''let input=points.iter().flat_map(|p|p.map(f32::to_bits)).collect::<Vec<_>>();
        let output=crate::adapter::output(|v|gp_k::gp_device_points(&self.0.map(f32::to_bits),&input,v).unwrap()).unwrap();
        output.chunks_exact(2).map(|p|[f32::from_bits(p[0]),f32::from_bits(p[1])]).collect()''')

def blur(src,replace):
    replace(src/'blur.rs','pub(crate) fn box_pass(','''let mut words: Vec<_>=v.iter().map(|x|x.to_bits()).collect();
        let mut scratch=vec![0;len];
        assert!(gp_k::gp_box_pass(&mut words,&mut scratch,base.try_into().unwrap(),stride.try_into().unwrap(),
            left.try_into().unwrap(),right.try_into().unwrap(),cfg!(debug_assertions),steps).unwrap());
        line.clear();
        line.extend(scratch.into_iter().map(f32::from_bits));
        for (x,w) in v.iter_mut().zip(words){ *x=f32::from_bits(w); }''')

def raster(src,replace):
    file=src/'raster.rs'
    replace(file,'pub fn at(', 'gp_k::gp_row_at(self.x,x,&self.bytes).unwrap()')
    replace(file,'pub fn coverage(','''let mut cursor=gp_k::gp_Search::default();
        assert!(gp_k::gp_lookup_start(self.spans.len() as u64,&mut cursor).unwrap());
        let checked=cfg!(painter_overflow_checks) || (cfg!(debug_assertions) && !cfg!(painter_wrapping));
        while cursor.size!=0 {
            let s=&self.spans[cursor.index as usize];
            assert!(gp_k::gp_lookup_step(&mut cursor,x,y,s.x,s.y,s.width,checked).unwrap(),"attempt to add with overflow");
        }
        self.spans.get(cursor.index as usize).map_or(0, |s|gp_k::gp_lookup_byte(x,y,s.x,s.y,&s.bytes).unwrap())''')
