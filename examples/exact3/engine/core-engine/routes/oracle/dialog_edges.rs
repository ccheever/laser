// The reader fixture supplies observations only. check.py inserts both
// pinned Rust walks, including the fallback and root ordering rules.
#![allow(dead_code)]
mod k {
    include!("abi/routes.rs");
}
use std::collections::BTreeMap;
mod exact_core_plan {
    pub mod vocab {
        pub enum PropId {
            Inert = 2,
            Disabled = 8,
        }
    }
}
mod exact_plan {
    pub enum EventKind {
        Press,
    }
}
mod exact_route {
    pub struct Top {
        pub id: u64,
    }
    pub fn top(_: &()) -> Option<Top> {
        Some(Top { id: 7 })
    }
}
enum BackGuard {
    Press(u32),
    Disabled,
}
enum StringProperty {
    NavigationBack,
    NavigationKey,
    Id,
}
struct Props {
    name: bool,
    key: bool,
    back: bool,
    flags: u32,
}
impl Props {
    fn flag(&self, mask: u16) -> Option<bool> {
        Some(self.flags & mask as u32 != 0)
    }
    fn string(&self, p: StringProperty) -> Option<&'static str> {
        match p {
            StringProperty::Id => self.name.then_some("press"),
            StringProperty::NavigationBack => self.back.then_some("press"),
            StringProperty::NavigationKey => self.key.then_some("7"),
        }
    }
    fn owned(&self, p: StringProperty) -> Result<Option<String>, ()> {
        Ok(self.string(p).map(String::from))
    }
}
#[derive(Clone, Copy)]
struct Layout {
    parent: Option<u32>,
}
struct Row {
    id: u32,
    properties: Props,
    layout: Option<Layout>,
    children: Vec<u32>,
}
struct Order<'a>(&'a [u32]);
impl Order<'_> {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn get(&self, i: usize) -> Option<u32> {
        self.0.get(i).copied()
    }
}
struct Reader(Vec<Row>);
impl Reader {
    fn get(&self, slot: u32) -> Option<&Row> {
        self.0.get(slot.checked_sub(1)? as usize)
    }
    fn child_order(&self, slot: u32) -> Order<'_> {
        Order(self.get(slot).map_or(&[], |r| &r.children))
    }
    fn len(&self) -> usize {
        self.0.len()
    }
    fn node_at(&self, i: usize) -> Option<&Row> {
        self.0.get(i)
    }
    fn number(&self, id: u32) -> Option<u32> {
        self.get(id).map(|r| r.id * 100)
    }
    fn ancestor(&self, mut s: u32, mut f: impl FnMut(u32) -> bool) -> Option<u32> {
        loop {
            if f(s) {
                return Some(s);
            }
            s = self.get(s)?.layout?.parent?;
        }
    }
    fn reader(&self) -> &Self {
        self
    }
    fn route(&self) -> Option<(&Self, ())> {
        Some((self, ()))
    }
    fn router(&self, _: ()) -> Option<()> {
        Some(())
    }
    fn handler(&self, s: u32, _: exact_plan::EventKind) -> Option<()> {
        (self.get(s)?.properties.flags & 4 != 0).then_some(())
    }
}
struct Numbers;
impl Numbers {
    fn held(&self, _: u32) -> Option<u32> {
        None
    }
    fn id(&self, n: u32) -> Option<u32> {
        (n != 0).then_some(n)
    }
}
struct Sites {
    roots: Vec<u32>,
}
struct Entry {
    node: u32,
    outlet: u32,
}
struct Sides {
    entries: BTreeMap<u64, (Entry, ())>,
}
struct Tables {
    sides: Sides,
}
struct Last {
    tables: Tables,
}
struct View {
    numbers: Numbers,
    sites: Sites,
    last: Option<Last>,
}
impl View {
    fn slot_inert(&self, r: &Reader, s: u32) -> bool {
        r.get(s).is_some_and(|x| x.properties.flags & 16 != 0)
    }
    fn is_active_modal_slot(&self, r: Option<&&Reader>, s: u32) -> bool {
        r.and_then(|r| r.get(s))
            .is_some_and(|x| x.properties.flags & 32 != 0)
    }
}
struct Engine {
    session: Option<Reader>,
    view: View,
}
impl Engine {
    fn inspected_detail(&self, _: u64) -> Option<u64> {
        Some(8)
    }
    fn lookup(&self) -> Option<u32> {
        let reader = self.session.as_ref()?;
        let numbers = &self.view.numbers;
        // STOCK LOOKUP
        by_id.get("press").copied()
    }
    // STOCK GUARD
}
fn case(
    rows: &[u32],
    children: &[u32],
    roots: &[u32],
    front: u32,
    outlet: u32,
    detail: u32,
) -> Engine {
    let nodes = rows
        .chunks_exact(8)
        .enumerate()
        .map(|(i, a)| Row {
            id: i as u32 + 1,
            layout: Some(Layout {
                parent: (a[2] != 0).then_some(a[2]),
            }),
            properties: Props {
                name: a[3] != 0,
                key: a[4] != 0,
                back: a[5] != 0,
                flags: a[6],
            },
            children: children[a[0] as usize..(a[0] + a[1]) as usize].to_vec(),
        })
        .collect();
    let entries = BTreeMap::from([
        (
            7,
            (
                Entry {
                    node: front,
                    outlet,
                },
                (),
            ),
        ),
        (
            8,
            (
                Entry {
                    node: detail,
                    outlet,
                },
                (),
            ),
        ),
    ]);
    Engine {
        session: Some(Reader(nodes)),
        view: View {
            numbers: Numbers,
            sites: Sites {
                roots: roots.to_vec(),
            },
            last: Some(Last {
                tables: Tables {
                    sides: Sides { entries },
                },
            }),
        },
    }
}
fn main() {
    let rows = [
        0, 1, 0, 0, 0, 0, 0, 100, 1, 1, 1, 7, 0, 0, 64, 200, 0, 0, 2, 7, 0, 0, 64, 300,
    ];
    let mut lookups = 0;
    for roots in [
        vec![1],
        vec![1, 0],
        vec![1, 1],
        vec![1, 2],
        vec![0, 0],
        vec![1; 64],
    ] {
        let expected = case(&rows, &[2, 3], &roots, 0, 0, 0).lookup();
        let mut ids = [0x300000007];
        let mut pending = [0];
        let mut d = k::CeRoutesFlight {
            selected: true,
            names: 1,
            ..Default::default()
        };
        assert!(
            k::ce_routes_dispatch(
                &rows,
                &[2, 3],
                &roots,
                &[],
                &mut [0; 6],
                &mut ids,
                &mut [0],
                &mut pending,
                &mut d
            )
            .unwrap(),
            "{roots:?}"
        );
        assert_eq!(
            (d.pending > 0).then_some(pending[0] as u32),
            expected,
            "{roots:?}"
        );
        if roots[0] == 1 {
            assert_eq!(expected, Some(300))
        }
        lookups += 1;
    }
    let mut guards = 0;
    let mut compare = |rows: &[u32], children: &[u32], front, outlet, detail| {
        let e = case(rows, children, &[], front, outlet, detail);
        let expected = match e.find_active_back_guard() {
            None => 0,
            Some(BackGuard::Disabled) => u32::MAX,
            Some(BackGuard::Press(s)) => s,
        };
        let pos = |n| {
            e.view.numbers.id(n).map_or(0, |s| {
                if e.session.as_ref().unwrap().get(s).is_some() {
                    s
                } else {
                    u32::MAX
                }
            })
        };
        let actual = k::ce_routes_guard(
            rows,
            children,
            pos(front),
            pos(outlet),
            pos(detail),
            &mut [0; 6],
        )
        .unwrap();
        assert_eq!(
            actual, expected,
            "front={front} outlet={outlet} detail={detail} rows={rows:?}"
        );
        guards += 1;
    };
    let mut rows = [
        0, 2, 0, 0, 0, 77, 0, 0, 2, 1, 1, 0, 1, 0, 1, 0, 0, 0, 2, 77, 0, 0, 4, 0, 0, 0, 1, 77, 0,
        0, 4, 0,
    ];
    for control in [0, 4, 12] {
        rows[30] = control;
        for front in [0, 2, 99] {
            for outlet in [0, 1, 99] {
                for detail in [0, 1, 3, 99] {
                    compare(&rows, &[2, 4, 3], front, outlet, detail);
                }
            }
        }
    }
    let rows = [
        0, 1, 0, 0, 0, 77, 0, 0, 1, 1, 1, 0, 0, 0, 16, 0, 2, 1, 2, 0, 0, 0, 0, 0, 0, 0, 3, 77, 0,
        0, 4, 0,
    ];
    for detail in [0, 1, 3] {
        compare(&rows, &[2, 3, 4], 3, 1, detail);
    }
    println!("{lookups} {guards}");
}
