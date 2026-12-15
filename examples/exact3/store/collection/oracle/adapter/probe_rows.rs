use col_boundary as k;
use std::sync::OnceLock;
pub(super) fn name(group: u32, tag: u32) -> &'static str {
    static NAMES: [OnceLock<String>; 16] = [const { OnceLock::new() }; 16];
    NAMES[(group * 4 + tag) as usize].get_or_init(|| {
        let mut dst = [0; 8];
        let n = k::col_probe_name(group, tag, &mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()
    })
}
// Each borrowed API array has exactly two static projections.
fn project_schema(layout: usize) -> &'static Descriptor<'static> {
    static FIELDS: [OnceLock<[Field; 3]>; 2] = [const { OnceLock::new() }; 2];
    static IDS: [OnceLock<[u32; 1]>; 2] = [const { OnceLock::new() }; 2];
    static PRIMARY: [OnceLock<[u32; 1]>; 2] = [const { OnceLock::new() }; 2];
    static ORDER: [OnceLock<[Projection; 1]>; 2] = [const { OnceLock::new() }; 2];
    static SOURCES: [OnceLock<[Source<'static>; 1]>; 2] = [const { OnceLock::new() }; 2];
    static COLLECTIONS: [OnceLock<[Collection<'static>; 1]>; 2] = [const { OnceLock::new() }; 2];
    static VIEWS: [OnceLock<Descriptor<'static>>; 2] = [const { OnceLock::new() }; 2];
    VIEWS[layout].get_or_init(|| {
        let mut w = [0; 28];
        assert!(k::col_probe_schema(layout as u32, &mut w).unwrap());
        let fields = FIELDS[layout].get_or_init(|| {
            std::array::from_fn(|i| {
                let at = 7 + 4 * i;
                Field {
                    number: w[at],
                    scalar: match w[at + 1] {
                        1 => Scalar::Unsigned,
                        5 => Scalar::Text,
                        6 => Scalar::Bytes,
                        _ => unreachable!(),
                    },
                    nullable: w[at + 2] != 0,
                    apart: if w[at + 3] == 0 { None } else { APART },
                }
            })
        });
        let order = ORDER[layout].get_or_init(|| {
            [Projection {
                field: w[22],
                descending: w[23] != 0,
            }]
        });
        let primary = PRIMARY[layout].get_or_init(|| [w[20]]);
        let collections = COLLECTIONS[layout].get_or_init(|| {
            [Collection {
                id: w[1],
                holding: match w[2] {
                    1 => Holding::Windowed,
                    _ => unreachable!(),
                },
                shape: w[3],
                version: w[4],
                prefix_len: w[5] as usize,
                fields,
                primary,
                order,
            }]
        });
        let ids = IDS[layout].get_or_init(|| [w[27]]);
        let sources = SOURCES[layout].get_or_init(|| {
            [Source {
                id: w[25],
                collections: ids,
            }]
        });
        Descriptor {
            collections,
            sources,
        }
    })
}
