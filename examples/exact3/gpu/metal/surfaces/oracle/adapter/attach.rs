        let wire=gm_surfaces::GmSurfaceConfig {
            width:config.width, height:config.height, format:config.format as u32,
            allows_next_drawable_timeout:config.allows_next_drawable_timeout as u32,
        };
        match gm_surfaces::gm_surface_attach(self.layers.contains_key(&surface),layer.hosted(),wire,self.max_dimension).unwrap() {
            0 => (),
            1 => return Err("Metal layer already attached; fix: detach before attaching".into()),
            2 => return Err("invalid drawable extent; fix: supply supported nonzero dimensions".into()),
            3 => return Err("unsupported layer format; fix: render into a BGRA8 or RGBA16Float target".into()),
            _ => unreachable!()
        }
        let mut claimed=None;
        drive(40,layer.hosted() as u64,0,|op| {
            match op {
                40 => claimed=Some(layer.claim()?),
                41 => configure_raw_layer(layer.raw().unwrap(),&self.raw,config)?,
                42 => layer.release_claim(claimed.as_ref().unwrap())?,
                43 => (),
                _ => unreachable!()
            }
            Ok(0)
        })?;
        let claim=claimed.unwrap();
