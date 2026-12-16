impl Pipeline {
    // Handles use the index in the immutable pipeline resource table.
    // Before registration a builder lends just one set of resources.
    fn descriptor(&self, id:u32) -> k::RcPipeline {
        k::RcPipeline {
            role:self.role as u32,vertex:id,layout:id,
            fragment:id,has_fragment:self.fragment.is_some() as u8,
            procedural:self.procedural as u8,blend:self.blend as u32,
            depth_write:self.depth_write as u8,
            samples:0,sample_count:self.samples.len().try_into().unwrap(),
            linear:self.linear as u8,cull_back:self.cull_back as u8,cull_front:self.cull_front as u8,
            bias_constant:self.bias.0,bias_slope:self.bias.1,
            back_to_front:self.back_to_front as u8,lazy:self.lazy as u8,
        }
    }

    fn option(&self, field:u32,value:u32) -> k::RcPipeline {
        let mut p=self.descriptor(0);
        assert!(k::rc_producer_option(&mut p, field, value).unwrap());
        p
    }

    fn blend_tag(tag:u32) -> Blend {
        match tag { 0=>Blend::Opaque,1=>Blend::Alpha,2=>Blend::Add,_=>unreachable!() }
    }

    pub fn new(role: Role, vertex: impl Into<Cow<'static, str>>, layout: &[VertexFormat]) -> Pipeline {
        let p=k::rc_pipeline_new(role as u32,0,0,0).unwrap();
        assert_eq!((p.has_fragment,p.sample_count),(0,0));
        Pipeline {
            role:match p.role {0=>Role::Color,1=>Role::DepthOnly,_=>unreachable!()},
            vertex:vertex.into(),layout:layout.to_vec(),fragment:None,
            procedural:p.procedural!=0,blend:Self::blend_tag(p.blend),depth_write:p.depth_write!=0,
            samples:Vec::new(),linear:p.linear!=0,cull_back:p.cull_back!=0,cull_front:p.cull_front!=0,
            bias:(p.bias_constant,p.bias_slope),back_to_front:p.back_to_front!=0,lazy:p.lazy!=0
        }
    }
