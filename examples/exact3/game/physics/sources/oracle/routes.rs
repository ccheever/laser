// The unmodified crate constructs the public variants and executes the
// three receipt implementations. Compare the resulting tag and live fields.
use super::*;
use std::fmt::Write;

fn key(e: Entity) -> u64 {
    (u64::from(e.index) << 32) | u64::from(e.generation)
}

#[test]
fn routes() {
    let mut text = String::new();
    let owner = Entity {
        index: 7,
        generation: 5,
    };
    let body = Entity {
        index: 0xffffffff,
        generation: 8,
    };
    let producer = SourceError::Grid { owner };
    let solver = StepError::Overflow("test");
    let errors = [
        Refusal::from(producer),
        Refusal::from(solver),
        Refusal::Binding {
            owner,
            reason: "test",
        },
        Refusal::Domain { owner },
        Refusal::PatchSlots { owner },
        Refusal::Embedded { owner, body },
    ];
    for (tag, e) in errors.into_iter().enumerate() {
        let (code, a, b, t) = match e {
            Refusal::Source(x) if x == producer => (1, 0, 0, 9),
            Refusal::Physics(x) if x == solver => (2, 0, 0, 9),
            Refusal::Binding {
                owner,
                reason: "test",
            } => (3, key(owner), 0, 9),
            Refusal::Domain { owner } => (4, key(owner), 0, 0),
            Refusal::PatchSlots { owner } => (5, key(owner), 0, 0),
            Refusal::Embedded { owner, body } => (6, key(owner), key(body), 0),
            _ => unreachable!(),
        };
        writeln!(text,"pub fn test_ps_foreign_{tag}() -> bool:\n\tvar f: FixedArray[u64, 3]=fixed_new()\n\tif ps_failure(kind: {tag}, payload: 9, owner: {}, body: {}, edit fields: f.as_mut_slice())!={code}: return false\n\treturn f[0]=={a} and f[1]=={b} and f[2]=={t}",key(owner),key(body)).unwrap();
    }
    let binding = Binding {
        collider: owner,
        root: None,
        on: 1,
        touches: 1,
        friction: 0.,
        restitution: 0.,
    };
    let mut layer = tiles::Layer::default();
    layer.set(
        [0, 0],
        tiles::Cell {
            tile: 1,
            flags: tiles::SOLID,
        },
    );
    let mut edits = TileEdits::of(&layer);
    let mut watch = TileWatch::default();
    watch.observe(owner, &layer, &mut edits).unwrap();
    let mut heights = Heights::read(
        exact_game_core::math::Vec3::ZERO,
        1.,
        [0, 0],
        [1, 1],
        |_| 0.,
    );
    let motion = SourceMotion::Fixed;
    let mut observe = |tag, input: Input<'_>| {
        assert_eq!(input.binding(), binding);
        assert_eq!(input.motion(), motion);
        let budget = || Budget::new(1000, 1 << 20);
        let (old, first) =
            Receipt::revise_input(&input, owner, None, &mut budget(), &mut |_| {}).unwrap();
        let (_, known) =
            Receipt::revise_input(&input, owner, Some(&old), &mut budget(), &mut |_| {}).unwrap();
        let tile =
            rigid::TileReceipt::revise_input(&input, owner, None, &mut budget(), &mut |_| {})
                .is_ok();
        let height =
            rigid::HeightReceipt::revise_input(&input, owner, None, &mut budget(), &mut |_| {})
                .is_ok();
        let kind = match old {
            Receipt::Tiles { .. } => 1,
            Receipt::Heights { .. } => 2,
        };
        let concrete = matches!(input, Input::Tiles { .. } | Input::Heights { .. });
        let wrong=Receipt::revise_input(&input,body,None,&mut budget(),&mut |_|{});
        let missing=matches!(wrong,Err(Refusal::Source(SourceError::Provenance{owner:o})) if o==body);
        writeln!(text,"pub fn test_ps_rust_route_{tag}() -> bool:\n\tlet h=ps_handle(tag: {tag}, row: 29)\n\tif (h>>32)!=29 or (h&3)!={kind} or ((h&4)!=0)!={concrete}: return false\n\tlet t=ps_tag(h)\n\tif (ps_kind(store: 1, input: t, prior: 0)!=0)!={tile} or (ps_kind(store: 2, input: t, prior: 0)!=0)!={height}: return false\n\tlet rq=ps_open(store: 3, input: t, prior: 0)\n\tif rq!={} or ps_open(store: 3, input: t, prior: {kind})!={}: return false\n\tif (ps_answer(request: rq, success: true, known: false, present: true, owner: {}, seen: {})==9)!={missing}: return false\n\tif ps_answer(request: rq, success: true, known: {first}, present: true, owner: {}, seen: {})!={}: return false\n\treturn ps_answer(request: rq, success: true, known: {known}, present: true, owner: {}, seen: {})=={}", tag+1,tag+9,key(body),key(owner),key(owner),key(owner),kind+4*first as i32,key(owner),key(owner),kind+4*known as i32).unwrap();
    };
    observe(
        0,
        Input::TileSource(&rigid::RigidTiles {
            binding,
            motion,
            layer: &layer,
            edits: &edits,
            watch: &watch,
        }),
    );
    observe(
        1,
        Input::HeightSource(&rigid::RigidHeights {
            binding,
            motion,
            heights: &heights,
        }),
    );
    observe(
        2,
        Input::Tiles {
            binding,
            motion,
            layer: &layer,
            edits: &mut edits,
            watch: &watch,
        },
    );
    observe(
        3,
        Input::Heights {
            binding,
            motion,
            heights: &mut heights,
        },
    );
    std::fs::write(std::env::var_os("PS_ROUTES").unwrap(), text).unwrap();
}
