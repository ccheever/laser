// An extremum belongs only to the first index. Each corner has a different
// colour. The red channel is on opposite sides of the two rounding divisors.
fn triangle(seed: u32) -> Model {
    let v = |x, y, colour| Vertex {
        position: Vec3 { x, y, z: 0. },
        colour,
    };
    Model {
        vertices: vec![
            v(-10. - (seed % 8) as f32, -20., [55, 17, 255, 255]),
            v(1., 2., [42, 195, 32, 255]),
            v(4., 5., [255, 0, 9, 65]),
        ],
        indices: match seed % 3 {
            0 => vec![0, 1, 2],
            1 => vec![2, 0, 1],
            _ => vec![1, 2, 0],
        },
        parts: vec![Part {
            indices: 0..3,
            pose: Pose::IDENTITY,
            tint: [79, 255, 255, 255],
        }],
    }
}
fn render_triangle<G: Game<Args = u32>>(mut renderer: Renderer, tint: u32, wash: u32) -> Vec<u32> {
    let mut sim = Sim::new::<G>(1, 1, Identity::default()).unwrap();
    let mut view = View::new(
        ViewId(0),
        Size {
            width: 256.,
            height: 256.,
        },
        1.,
    );
    renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
    let owner = item(&sim, 0);
    sim.edit(|w| {
        w.require_mut::<Item>(owner).tint = tint;
        w.resource_mut::<Wash>().tint = wash;
    });
    let before = renderer.counters();
    renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
    let after = renderer.counters();
    let report = renderer.report(&sim, &view, 1.);
    assert_eq!(report.seen.len(), 1);
    let seen = &report.seen[0];
    let batches = draws(&renderer.frame(&sim, &view, 1., target()));
    assert_eq!(batches.len(), 1);
    let (start, end, base, instances) = batches[0];
    let mut words = vec![
        0,
        tint,
        0,
        wash,
        1,
        (after.records_removed - before.records_removed)
            .try_into()
            .unwrap(),
        (after.payloads_written - before.payloads_written)
            .try_into()
            .unwrap(),
    ];
    words.extend([0., 0., 0., 0., 0., 0., 1., 1., 1., 1.].map(f32::to_bits));
    words.extend([start, end - start, base as u32, instances]);
    words.extend(seen.record.words);
    words.extend(seen.placed.rect.map(f32::to_bits));
    words.extend([
        seen.placed.depth.to_bits(),
        u32::from_le_bytes(seen.placed.tint),
    ]);
    words
}
fn original_triangle(m: Model, tint: u32, wash: u32) -> Vec<u32> {
    let mut meshes = Meshes::new();
    meshes.model(m);
    let mut renderer = Renderer::new(Capabilities::default(), 1, 1);
    renderer.add(meshes);
    render_triangle::<Shelf>(renderer, tint, wash)
}
