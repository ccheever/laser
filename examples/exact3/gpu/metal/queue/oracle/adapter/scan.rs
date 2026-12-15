    fn preflight(&self, frame: &Frame) -> Result<FrameScan, Refusal> {
        let mut presented = std::collections::BTreeSet::new();
        let mut textures = BTreeMap::new();
        let capabilities = self.capabilities();
        let mut scan = FrameScan::default();
        let mut state = [0; 6];
        for (i, c) in frame.commands.iter().enumerate() {
            let refusal = |reason: String| Refusal {
                command_index: i as u32,
                reason,
            };
            let mut visit = |op, a, b, c, flag| -> Result<(), Refusal> {
                let why = match gm_queue::gm_queue_scan(
                    &mut state,
                    op,
                    i as u64,
                    a,
                    b,
                    c,
                    self.max_buffer,
                    self.max_dimension.into(),
                    flag,
                )
                .unwrap()
                {
                    0 => return Ok(()),
                    1 => "Metal buffer limit exceeded; fix: reduce size",
                    2 => "Metal texture limit exceeded; fix: reduce dimensions or layers",
                    3 => "Metal buffer binding offset alignment; fix: align offset to 256 bytes",
                    4 => "Metal pipeline target limit exceeded; fix: use at most eight targets",
                    5 => SOURCE_SHADER_REFUSAL,
                    6 => "ungranted BaseInstance; fix: use first instance zero",
                    7 => "Metal pass attachment count; fix: attach depth or up to eight colors",
                    8 => "Metal readback buffer limit exceeded; fix: reduce readback size",
                    9 => "surface presented twice; fix: present once per frame",
                    _ => unreachable!(),
                };
                Err(refusal(why.into()))
            };
            match c {
                Command::CreateBuffer(_, d) => visit(1, d.size, 0, 0, false)?,
                Command::CreateTexture(h, d) | Command::CreateMipTexture(h, d, _) => {
                    if capabilities.contains(Capabilities::TRANSIENT_ATTACHMENTS) {
                        let levels = match c {
                            Command::CreateMipTexture(_, _, n) => *n,
                            _ => 1,
                        };
                        validate::texture_descriptor(d, levels).map_err(refusal)?;
                    }
                    visit(
                        2,
                        d.size.width.into(),
                        d.size.height.into(),
                        d.layers.into(),
                        d.usage.contains(TextureUsage::TRANSIENT),
                    )?;
                    if !self.layers.is_empty() {
                        textures.insert(h.index, d);
                    }
                }
                Command::CreateTextureView(..)
                | Command::CreateTextureViewMip { .. }
                | Command::CreateComputePipeline(..)
                | Command::CreateSampler(..)
                | Command::CreateAnisotropicSampler(..)
                | Command::CreateBakedShaderModule(..) => visit(3, 0, 0, 0, false)?,
                Command::CreateBindGroup(_, _, entries) => {
                    visit(3, 0, 0, 0, false)?;
                    for e in entries {
                        if let BindingResource::Buffer(_, offset, _) = e.resource {
                            visit(4, offset, 0, 0, false)?;
                        }
                    }
                }
                Command::CreateRenderPipeline(_, d) => {
                    visit(5, d.targets.len() as u64, 0, 0, false)?
                }
                Command::CreateShaderModule(..) => visit(6, 0, 0, 0, false)?,
                Command::Draw(_, s) | Command::DrawIndexed(_, _, s) => visit(
                    7,
                    s.start.into(),
                    0,
                    0,
                    capabilities.contains(Capabilities::BASE_INSTANCE),
                )?,
                Command::BeginRenderPass(p) => {
                    visit(8, p.colors.len() as u64, 0, 0, p.depth.is_some())?;
                    if state[5] != 0 {
                        scan.push_pass(p.pass);
                    }
                }
                Command::BeginComputePass(p) => {
                    visit(9, 0, 0, 0, self.timestamps.is_some())?;
                    if state[5] != 0 {
                        scan.push_pass(p.pass);
                    }
                }
                Command::ReadBuffer { size, .. } => visit(10, *size, 0, 0, false)?,
                Command::WriteBuffer { bytes, .. } => visit(11, bytes.length.into(), 0, 0, false)?,
                Command::WriteTexture(..)
                | Command::WriteTextureMip(..)
                | Command::ReadTexture { .. }
                | Command::CopyTexture { .. } => visit(12, 0, 0, 0, false)?,
                Command::Present { target } => {
                    if let PresentTarget::Surface { surface, texture } = target {
                        visit(13, 0, 0, 0, !presented.insert(surface))?;
                        self.check_present_texture(*surface, *texture, &textures)
                            .map_err(refusal)?;
                    } else {
                        visit(13, 0, 0, 0, false)?;
                    }
                }
                Command::Destroy(..) => visit(14, 0, 0, 0, false)?,
                _ => {}
            }
        }
        scan.has_create = state[0] != 0;
        scan.has_gpu_work = state[1] != 0;
        scan.has_pipeline = state[2] != 0;
        scan.has_destroy = state[3] != 0;
        scan.last_present = state[4].checked_sub(1).map(|n| n as usize);
        Ok(scan)
    }
