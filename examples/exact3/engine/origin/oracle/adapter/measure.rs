        let (offer,raw)=match request.width {
            exact_scene::text::AxisOffer::Definite(w)=>(0,w.to_bits()),
            exact_scene::text::AxisOffer::MinContent=>(1,0),
            exact_scene::text::AxisOffer::MaxContent=>(2,0),
        };
        let sizes=request.runs.iter().map(|r|r.style.font_size.to_bits()).collect::<Vec<_>>();
        let dims=k::eo_measure(&sizes,offer,raw).unwrap();
        let mut buf=vec![0;request.runs.iter().map(|r|r.text.len()).sum()];
        let mut at=0;
        for r in request.runs.iter() {
            at=k::eo_run(&mut buf,at,r.text.as_bytes()).unwrap();
        }
        assert_eq!(at as usize,buf.len());
        self.0.measure(std::str::from_utf8(&buf).unwrap(),f32::from_bits(dims as u32),f32::from_bits((dims>>32) as u32))
