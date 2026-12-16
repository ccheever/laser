use super::{
    core_product::{k, Selected},
    scene_headers, swift_hooks,
};
use crate::selection as sel;
use std::path::PathBuf;

pub(crate) fn core_product_tier2_plan_check(
    plan: &exact_plan::Plan,
) -> (bool, bool, bool, String, Vec<PathBuf>) {
    let vectors = exact_apple_stamp::vectors::needed(plan);
    let images = sel::native(plan, "Image");
    let typography = sel::typography(plan);
    let hints = sel::native_hints(plan);
    let request = k::at_core_tier2_check(
        !sel::tier2_text_promotions(plan).is_empty(),
        typography,
        hints,
        sel::native(plan, "Head"),
        sel::landmarks(plan),
        sel::colour_scopes(plan),
    )
    .unwrap();
    let state = request & 255;
    let own = Selected::from_state(state);
    let tier = own.is_tier2();
    let stress = own.has_tier2_stress_lab();
    let (h, swift) =
        scene_headers::scene_headers(request >> 16 != 0, vectors, hints, typography, images, tier);
    let (eh, es) = exact_scene_images::TIER2_VECTORS_HEADERS[((request >> 8) & 255) as usize];
    let used = k::at_core_tier2_headers(
        state,
        vectors,
        h.as_bytes(),
        swift.as_bytes(),
        eh.as_bytes(),
        es.as_bytes(),
    )
    .unwrap();
    let mut links = String::new();
    swift_hooks::SwiftHooks {
        tier2_text: tier,
        tier2_stress_lab: stress,
        ..Default::default()
    }
    .emit(&mut links);
    let mut paths = vec![];
    own.mark(&mut paths);
    (tier, stress, used, links, paths)
}
