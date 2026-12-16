use laser_style as k;
use std::cell::RefCell;

// TLS and its unwind guard exchange opaque backing in one replacement.
// The iterator runs before borrowing TLS, even if it parses recursively.
#[derive(Default)]
struct Loans {
    names: Vec<u8>,
    files: Vec<u8>,
    bindings: Vec<k::KsDeclared>,
}
thread_local! {
    static DECLARED: RefCell<Loans> = RefCell::new(Loans::default());
}
pub struct DeclarationScope {
    previous: Loans,
    thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
pub fn declarations<'a>(
    rows: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
) -> DeclarationScope {
    let mut next = Loans::default();
    for (name, src, intent) in rows {
        next.names.resize(next.names.len() + 4 + name.len(), 0);
        next.files
            .resize(next.files.len() + src.len() + intent.len(), 0);
        next.bindings.push(Default::default());
        assert!(k::ks_declare(
            name.as_bytes(),
            src.as_bytes(),
            intent.as_bytes(),
            &mut next.names,
            &mut next.files,
            &mut next.bindings
        )
        .unwrap());
    }
    DeclarationScope {
        previous: DECLARED.replace(next),
        thread: std::marker::PhantomData,
    }
}
impl Drop for DeclarationScope {
    fn drop(&mut self) {
        DECLARED.replace(std::mem::take(&mut self.previous));
    }
}

struct Profiles {
    rows: Vec<u32>,
    pool: Vec<u8>,
    roots: Vec<Arc<ProfiledValue>>,
}
static PROFILED: std::sync::LazyLock<Mutex<Profiles>> = std::sync::LazyLock::new(|| {
    Mutex::new(Profiles {
        rows: vec![0; 2 + 11 * 1024],
        pool: Vec::new(),
        roots: Vec::new(),
    })
});

pub fn profiled(id: u16) -> Option<Arc<ProfiledValue>> {
    let table = PROFILED.lock().ok()?;
    let row = k::ks_profile_read(id.into(), &table.rows).unwrap();
    (row != 0).then(|| table.roots[id as usize].clone())
}

pub fn parse_profiled(text: &str) -> Option<ColorValue> {
    let mut tmp = vec![0; text.len()];
    let mut v = [0; 7];
    DECLARED.with_borrow(|scope| {
        let css = super::Color::k_css(|dst| {
            k::ks_profile_parse(
                text.as_bytes(),
                &scope.names,
                super::wide::limited(),
                &mut tmp,
                &mut v,
                dst,
            )
            .unwrap()
        })?;
        let mut lock = PROFILED.lock().ok()?;
        let Profiles { rows, pool, roots } = &mut *lock;
        let needed = rows[1] as usize + css.len() + scope.files.len();
        pool.resize(needed.min(u32::MAX as usize), 0);
        let change = k::ks_profile_publish(
            css.as_bytes(),
            &scope.files,
            &scope.bindings,
            &v,
            rows,
            pool,
        )
        .unwrap();
        let id = u16::try_from(change.id).ok()?;
        if change.install != 0 {
            let value = change.value;
            let take = |start: u32, end: u32| {
                std::str::from_utf8(&pool[start as usize..end as usize])
                    .unwrap()
                    .into()
            };
            let source = if value.source == 0 {
                Source::Icc {
                    src: take(change.src, change.intent),
                    intent: take(change.intent, change.end),
                }
            } else {
                Source::Named(exact_color::PROFILES[value.source as usize - 1].1)
            };
            roots.push(Arc::new(ProfiledValue {
                source,
                text: take(value.text, change.src),
                components: rows[value.first as usize..][..value.count as usize]
                    .iter()
                    .copied()
                    .map(f32::from_bits)
                    .collect(),
                alpha: f32::from_bits(value.alphaBits),
            }));
        }
        Some(ColorValue::Profiled(id))
    })
}
