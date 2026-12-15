pub(crate) fn draw(
    enc: &Encoder,
    primitive: MTLPrimitiveType,
    c: &Command,
    index: Option<(&ProtocolObject<dyn MTLBuffer>, IndexFormat, usize)>,
    indirect_clamped: Option<(&ProtocolObject<dyn MTLBuffer>, usize)>,
    resources: &Resources,
) {
    let mut args = [0u64; 3];
    // SAFETY: validation bounds all fetched spans, instances and argument buffers.
    // K determines the subrange and the Metal selector from these validated values.
    unsafe {
        match c {
            Command::Draw(v, i) => {
                let extended = gm_draw::gm_native_draw(
                    &mut args, false, false, false, v.start, v.end, i.start, i.end, 0,
                )
                .unwrap();
                let [first, count, instances] = args.map(|n| n as usize);
                if extended {
                    enc.drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(
                        primitive,
                        first,
                        count,
                        instances,
                        i.start as usize,
                    );
                } else {
                    enc.drawPrimitives_vertexStart_vertexCount_instanceCount(
                        primitive, first, count, instances,
                    );
                }
            }
            Command::DrawIndexed(v, base, i) => {
                let (b, f, o) = index.expect("validated index buffer");
                let ty = match f {
                    IndexFormat::Uint16 => MTLIndexType::UInt16,
                    IndexFormat::Uint32 => MTLIndexType::UInt32,
                };
                let extended = gm_draw::gm_native_draw(
                    &mut args,
                    true,
                    matches!(f, IndexFormat::Uint32),
                    *base != 0,
                    v.start,
                    v.end,
                    i.start,
                    i.end,
                    o as u64,
                )
                .unwrap();
                let [offset, count, instances] = args.map(|n| n as usize);
                if extended {
                    enc.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(
                        primitive, count, ty, b, offset, instances, *base as isize, i.start as usize,
                    );
                } else {
                    enc.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(
                        primitive, count, ty, b, offset, instances,
                    );
                }
            }
            Command::DrawIndirect(h, o) | Command::DrawIndexedIndirect(h, o) => {
                let indexed = matches!(c, Command::DrawIndexedIndirect(..));
                let (buffer, at) =
                    if gm_draw::gm_native_clamped(indexed, indirect_clamped.is_some()).unwrap() {
                        indirect_clamped.unwrap()
                    } else {
                        (&**resources.buffer(h.index), *o as usize)
                    };
                if indexed {
                    let (idx, f, offset) = index.expect("validated index buffer");
                    let ty = match f {
                        IndexFormat::Uint16 => MTLIndexType::UInt16,
                        IndexFormat::Uint32 => MTLIndexType::UInt32,
                    };
                    enc.drawIndexedPrimitives_indexType_indexBuffer_indexBufferOffset_indirectBuffer_indirectBufferOffset(
                        primitive, ty, idx, offset, buffer, at,
                    );
                } else {
                    enc.drawPrimitives_indirectBuffer_indirectBufferOffset(primitive, buffer, at);
                }
            }
            _ => unreachable!("validated draw"),
        }
    }
}
