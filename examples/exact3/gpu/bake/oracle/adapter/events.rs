fn events(frames: &[Frame]) -> (Vec<u32>, Vec<u8>, Vec<(&Frame, &Command)>) {
    let mut events = Vec::new();
    let mut hashes = Vec::new();
    let mut refs = Vec::new();
    for frame in frames {
        for cmd in &frame.commands {
            let (kind, index, generation, digest) = match cmd {
                Command::CreateBakedShaderModule(h, key, _) => (0, h.index, h.generation, key.0),
                Command::Destroy(Kind::ShaderModule, h) => (1, h.index, h.generation, [0; 32]),
                Command::CreateRenderPipeline(_, d) => (
                    2,
                    d.shader.index,
                    d.shader.generation,
                    layout_key(&d.vertices),
                ),
                Command::CreateComputePipeline(_, d) => {
                    (3, d.shader.index, d.shader.generation, layout_key(&[]))
                }
                _ => continue,
            };
            events.extend([kind, index, generation]);
            hashes.extend(digest);
            refs.push((frame, cmd));
        }
    }
    (events, hashes, refs)
}
