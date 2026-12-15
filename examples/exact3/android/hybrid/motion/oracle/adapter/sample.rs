        let mut dst=[0;6];
        let (mask,values)=self.transform_inputs(node);
        let active=k::ah_gestures_sample_transform(mask,&values,&mut dst).unwrap();
        (dst.map(f64::from_bits),active)
