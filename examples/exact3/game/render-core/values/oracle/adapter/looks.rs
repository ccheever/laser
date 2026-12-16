impl PartialEq for Place {
    fn eq(&self, other: &Self) -> bool {
        fn words(p: Pose) -> [u32; 10] {
            let Pose {
                translation: t,
                rotation: q,
                scale: s,
            } = p;
            [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
        }
        crate::rc_native::rc_place_equal(&words(self.0), &words(other.0)).unwrap()
    }
}

use exact_game_core::{Class, Component, List, ListId, Listed, Look, LookEntry};
use std::sync::OnceLock;

impl Component for Place {
    const ID: u64 = RC_PLACE_ID;
    const LIST: ListId = ListId(RC_PLACE_LIST);
    const INDEX: u32 = RC_PLACE_INDEX;
    const CLASS: Class = Class::Look;
    const LISTED: Listed = Listed::by_the_list_macro();
}
impl Look for Place {}

pub fn list() -> &'static List {
    static DATA: OnceLock<([u64; 9], [u8; 96], usize)> = OnceLock::new();
    static LOOKS: OnceLock<[LookEntry; 1]> = OnceLock::new();
    static LIST: OnceLock<List> = OnceLock::new();
    let (header, text, n) = DATA.get_or_init(|| {
        let mut header = [0; 9];
        let mut names = [0; 96];
        let size = crate::rc_native::rc_list(
            cfg!(all(target_arch = "wasm32", not(debug_assertions))),
            &mut header,
            &mut names,
        )
        .unwrap();
        (header, names, size as usize)
    });
    LIST.get_or_init(|| {
        assert_eq!(
            *header,
            [
                Place::LIST.0,
                Place::ID,
                Place::INDEX.into(),
                Place::CLASS as u64,
                1,
                0,
                0,
                0,
                0
            ]
        );
        let mut names = std::str::from_utf8(&text[..*n]).unwrap().split('\0');
        let name = names.next().unwrap();
        let _path = names.next().unwrap();
        let look = names.next().unwrap();
        List {
            id: ListId(header[0]),
            name,
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            path: _path,
            looks: LOOKS.get_or_init(|| {
                [LookEntry {
                    id: header[1],
                    name: look,
                }]
            }),
            columns: &[],
            resources: &[],
            cues: &[],
            deadlines: None,
        }
    })
}
