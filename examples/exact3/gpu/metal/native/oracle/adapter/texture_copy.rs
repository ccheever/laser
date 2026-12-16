impl TextureCopy<'_> {
    pub fn encode(&self, blit: &ProtocolObject<dyn MTLBlitCommandEncoder>, read: bool) {
        // Slots 1 and 2 name only this call's retained buffer and texture.
        let copy = gm_copy::GmTextureCopy {
            buffer: 1,
            offset: self.offset as u64,
            pitch: self.pitch as u64,
            texture: 2,
            rect: 0,
            layer: self.layer,
            level: self.level,
        };
        let rect = gm_copy::GdRect {
            x: self.rect.x,
            y: self.rect.y,
            width: self.rect.width,
            height: self.rect.height,
        };
        let mut packet = [0; 13];
        let action = gm_copy::gm_texture_request(&copy, &[rect], read, &mut packet).unwrap();
        // SAFETY: D2 validates the rectangle, subresource and staging loan.
        // K emits those arguments in selector order. Resolve both tokens
        // against the original borrows before issuing the native message.
        unsafe {
            match (action, packet.map(|v| v as usize)) {
                (
                    1,
                    [
                        2,
                        layer,
                        level,
                        x,
                        y,
                        z,
                        width,
                        height,
                        depth,
                        1,
                        offset,
                        pitch,
                        image,
                    ],
                ) => {
                    blit.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(
                        self.texture, layer, level, MTLOrigin { x, y, z },
                        MTLSize { width, height, depth }, self.buffer, offset, pitch, image,
                    );
                }
                (
                    2,
                    [
                        1,
                        offset,
                        pitch,
                        image,
                        width,
                        height,
                        depth,
                        2,
                        layer,
                        level,
                        x,
                        y,
                        z,
                    ],
                ) => {
                    blit.copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                        self.buffer, offset, pitch, image, MTLSize { width, height, depth },
                        self.texture, layer, level, MTLOrigin { x, y, z },
                    );
                }
                _ => unreachable!("invalid Metal texture copy request"),
            }
        }
    }
}
