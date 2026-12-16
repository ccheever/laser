    pub fn pipeline(
        &mut self,
        raw: &ProtocolObject<dyn MTLDevice>,
        count: &mut MetalCounters,
    ) -> Result<&Obj<dyn MTLComputePipelineState>, String> {
        if gm_resources::gm_indirect_pipeline(&mut self.pool, false, false).unwrap() == 1 {
            let load = ffi::load_clamp_pipeline(raw, CLAMP_METALLIB, CLAMP_FUNCTION);
            match gm_resources::gm_indirect_pipeline(&mut self.pool, true, load.is_ok()).unwrap() {
                2 => {
                    self.pipeline = Some(load.unwrap());
                    count.libraries_loaded(1);
                    count.pipelines_created(1);
                }
                3 => return Err(load.err().unwrap()),
                _ => unreachable!(),
            }
        }
        Ok(self.pipeline.as_ref().unwrap())
    }

    pub fn acquire(
        &mut self,
        raw: &ProtocolObject<dyn MTLDevice>,
        min_bytes: usize,
        count: &mut MetalCounters,
    ) -> Result<Obj<dyn MTLBuffer>, String> {
        let mut required = [0];
        let slot = gm_resources::gm_indirect_acquire(&mut self.pool, min_bytes as u64, &mut required).unwrap();
        match slot {
            3 => {
                let buf = ffi::private_buffer(raw, required[0] as usize)?;
                count.allocations(1);
                Ok(buf)
            }
            5 => panic!("attempt to add with overflow"),
            i => Ok(self.free.swap_remove(i as usize)),
        }
    }

    pub fn recycle(&mut self, buffers: Vec<Obj<dyn MTLBuffer>>) {
        for buf in buffers {
            match gm_resources::gm_indirect_recycle(&mut self.pool, buf.length() as u64).unwrap() {
                3 => self.free.push(buf),
                4 => drop(buf),
                i => self.free[i as usize] = buf,
            }
        }
    }

    pub fn clear(&mut self) {
        let count = gm_resources::gm_indirect_clear(&mut self.pool).unwrap();
        self.free.drain(..count as usize);
    }
