    fn draw_bounds(
        &self,
        pipeline: &PipelineDesc,
        indexed: bool,
        end: u32,
        instances: u32,
    ) -> Result<(), String> {
        #[cfg(test)]
        if self.skip_bounds {
            return Ok(());
        }
        let (fmt, size) = self.indexed.unwrap_or((IndexFormat::Uint16,0));
        let check = |rows:&[u64]| -> Result<(),String> {
            match gm_validation::gm_validation_draw(indexed,fmt==IndexFormat::Uint32,size,end,instances,rows).unwrap() {
                0 => Ok(()),
                1 => Err("draw index buffer bounds; fix: keep indices inside the bound slice".into()),
                2 => Err("draw vertex buffer bounds; fix: keep vertices inside the bound slice".into()),
                3 => Err("draw instance buffer bounds; fix: keep instances inside the bound slice".into()),
                _ => unreachable!()
            }
        };
        check(&[])?;
        // Each loan is a complete layout, split at attribute boundaries.
        // No allocation or cap on the number of layouts or attributes.
        for (slot, layout) in pipeline.vertices.iter().enumerate() {
            let mut row = [layout.step as u64, layout.stride, self.vertices[slot].unwrap_or_default(), 0, 0, 0];
            if layout.attributes.is_empty() {
                check(&row[..4])?;
            }
            for attr in &layout.attributes {
                row[3]=1;
                row[4]=attr.format as u64;
                row[5]=attr.offset;
                check(&row)?;
            }
        }
        Ok(())
    }
}
