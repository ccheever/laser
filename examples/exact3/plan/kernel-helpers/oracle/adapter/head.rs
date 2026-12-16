use crate::{Read, k, views};
// K reads each reply once: the host passes only what K has not read,
// and on a request to grow (5 for q and dst, 6 for t) it resends from
// the position K returns.
fn walk<'a>(
    mode: u32,
    roots: &[u32],
    node: impl Fn(ViewId) -> Option<HeadNode<'a>>,
    parent: impl Fn(ViewId) -> Option<ViewId>,
    block: impl Fn(ViewId) -> Option<bool>,
) -> (Vec<u8>, Vec<u32>, u32) {
    let mut w = views::begin(roots);
    let mut q = vec![0; 64 + 17 * 16];
    let mut t = vec![0; 256];
    let mut dst = vec![0; 32];
    loop {
        let r = k::kh_walk(mode, &w.0, &mut q, &mut t, &mut dst).unwrap();
        let id = r as u32;
        match r >> 32 {
            0 => return (t, dst, id),
            1 => {
                w.0.clear();
                views::node(&mut w, id, node(id).as_ref())
            }
            2 => {
                w.0.clear();
                views::reply(&mut w, 2, id, parent(id))
            }
            3 => {
                w.0.clear();
                views::reply(&mut w, 3, id, block(id).map(u32::from))
            }
            5 => {
                w.0.drain(..id as usize);
                grow(&mut q);
                grow(&mut dst);
            }
            6 => {
                w.0.drain(..id as usize);
                grow(&mut t);
            }
            _ => panic!("invalid K request"),
        }
    }
}
// K's slices have u32 lengths; a walk that needs more stops here.
fn grow<T: Copy + Default>(v: &mut Vec<T>) {
    let n = v.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(n > v.len(), "K walk scratch exceeds u32::MAX entries");
    v.resize(n, T::default());
}
pub fn head_of<'a>(roots: Vec<ViewId>, node: impl Fn(ViewId) -> Option<HeadNode<'a>>) -> Head {
    let (t, v, _) = walk(0, &roots, node, |_| None, |_| None);
    let text = |i: usize| (v[i] != 0).then(|| Read(&t[v[i] as usize..]).string());
    Head {
        title: text(0),
        description: text(1),
        image: text(2),
        canonical: text(3),
        robots: text(4),
        status: v[5].try_into().ok(),
        edited: v[6] != 0,
    }
}
pub fn tab_panels<'a>(
    node: &impl Fn(ViewId) -> Option<HeadNode<'a>>,
    kids: &Children<'_>,
) -> Vec<ViewId> {
    let (_, mut v, n) = walk(
        2,
        &kids.iter().collect::<Vec<_>>(),
        node,
        |_| None,
        |_| None,
    );
    v.truncate(n as usize);
    v
}
pub fn inactive_of<'a>(
    id: ViewId,
    node: impl Fn(ViewId) -> Option<HeadNode<'a>>,
    parent: impl Fn(ViewId) -> Option<ViewId>,
    block: impl Fn(ViewId) -> Option<bool>,
) -> bool {
    walk(1, &[id], node, parent, block).2 != 0
}

#[doc(hidden)]
pub fn covered<'a>(
    id: ViewId,
    node: impl Fn(ViewId) -> Option<HeadNode<'a>>,
    parent: impl Fn(ViewId) -> Option<ViewId>,
    block: impl Fn(ViewId) -> Option<bool>,
) -> bool {
    walk(3, &[id], node, parent, block).2 != 0
}

impl Head {
    pub fn fields(&self) -> [(&'static str, Option<&str>); 5] {
        static NAMES: std::sync::OnceLock<[String; 5]> = std::sync::OnceLock::new();
        let names = NAMES.get_or_init(|| {
            std::array::from_fn(|i| {
                let mut s = vec![0; 32];
                let n = k::kh_field(i as u32, &mut s).unwrap();
                crate::text(s, n)
            })
        });
        let fields = [
            &self.title,
            &self.description,
            &self.image,
            &self.canonical,
            &self.robots,
        ];
        std::array::from_fn(|i| (names[i].as_str(), fields[i].as_deref()))
    }
}
