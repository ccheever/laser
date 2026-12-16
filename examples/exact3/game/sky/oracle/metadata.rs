use exact_game_post::{Effect, ParameterKind};
use exact_game_render_core::Blend;
use exact_game_sky::VolumetricVortex as V;
fn label(slot: usize, s: &str) {
    println!("\tif sky_label(slot:{slot},edit dst:buf.as_mut_slice())!={} or not buf.as_slice().eq_at(0,b{s:?}): return false",s.len());
}
pub fn emit() {
    println!("pub fn test_sky_descriptor() -> bool:\n\tvar buf:FixedArray[u8,32]=fixed_new()\n\tvar row:FixedArray[u8,5]=fixed_new()");
    let flags =
        V::DEPTH as u32 + 2 * V::GLOBALS as u32 + 4 * V::TIME as u32 + 8 * V::SCENE_COVERAGE as u32;
    println!("\tif sky_effect()!={flags}: return false");
    let meta = V::STEPS.unwrap();
    label(0, V::NAME);
    label(1, meta.vertex);
    label(2, meta.single);
    assert_eq!(meta.steps.len(), 2);
    for (i, s) in meta.steps.iter().enumerate() {
        label(i + 3, s.fragment);
        let (target, level) = match s.target {
            None => (0, 0),
            Some((name, n)) => {
                label(9, name);
                (9, n)
            }
        };
        assert!(matches!(s.blend, Blend::Opaque));
        println!("\tif not sky_pass(step:{i},edit row:row.as_mut_slice()): return false");
        for (j, x) in [s.level, target, level, s.filtered as u8, 0]
            .iter()
            .enumerate()
        {
            println!("\tif row[{j}]!={x}: return false");
        }
        for (variant, sources) in s.reads.iter().enumerate() {
            for (j, name) in sources.iter().enumerate() {
                let slot = if j == 0 { 5 + variant } else { 7 + j };
                label(slot, name);
                println!(
                    "\tif sky_read(step:{i},source:{variant},index:{j})!={slot}: return false"
                );
            }
            println!(
                "\tif sky_read(step:{i},source:{variant},index:{})!=0: return false",
                sources.len()
            );
        }
    }
    assert_eq!(V::FIELDS.len(), 8);
    for (j, f) in V::FIELDS.iter().enumerate() {
        assert!(matches!(f.blend, ParameterKind::Blend));
        label(10 + j, f.name);
    }
    println!("\treturn true");
}
