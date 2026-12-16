        let mut property=1;
        loop {
            let (actual,want)=match property {
                1=>(texture.pixelFormat().0 as u64,pixel_format(self.format).0 as u64),
                2=>(texture.textureType().0 as u64,MTLTextureType::Type2D.0 as u64),
                3=>(texture.sampleCount() as u64,1),
                4=>(texture.isFramebufferOnly() as u64,0),
                5=>return Ok(Some((drawable,texture))),
                0=>return Ok(None),
                _=>unreachable!()
            };
            property=gm_surfaces::gm_surface_acquire(property,actual,want).unwrap();
        }
    }
