use laser_style as k;
use std::cell::RefCell;

#[derive(Default)]
struct Scope {
    names: Vec<u8>,
    sources: Vec<(Box<str>, Box<str>)>,
}
struct Session {
    current: [u32; 1],
    scopes: Vec<Option<Scope>>,
}
thread_local! {
    static DECLARED: RefCell<Session> = RefCell::new(Session {
        current: [0], scopes: vec![Some(Scope::default())],
    });
}

pub struct DeclarationScope {
    previous: u32,
    thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
pub fn declarations<'a>(
    rows: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
) -> DeclarationScope {
    let mut scope = Scope::default();
    for (name, src, intent) in rows {
        scope
            .names
            .extend_from_slice(&u32::try_from(name.len()).unwrap().to_le_bytes());
        scope.names.extend_from_slice(name.as_bytes());
        scope.sources.push((src.into(), intent.into()));
    }
    DECLARED.with_borrow_mut(|session| {
        let next = session
            .scopes
            .iter()
            .position(Option::is_none)
            .unwrap_or(session.scopes.len());
        if next == session.scopes.len() {
            session.scopes.push(None);
        }
        session.scopes[next] = Some(scope);
        DeclarationScope {
            previous: k::ks_profile_scope(next.try_into().unwrap(), &mut session.current).unwrap(),
            thread: std::marker::PhantomData,
        }
    })
}
impl Drop for DeclarationScope {
    fn drop(&mut self) {
        DECLARED.with_borrow_mut(|session| {
            let old = k::ks_profile_scope(self.previous, &mut session.current).unwrap();
            session.scopes[old as usize] = None;
        });
    }
}

struct Profiles {
    rows: Vec<u32>,
    pool: Vec<u8>,
    views: Vec<Arc<ProfiledValue>>,
}
static PROFILED: std::sync::LazyLock<Mutex<Profiles>> = std::sync::LazyLock::new(|| {
    Mutex::new(Profiles {
        rows: vec![0; 2 + 11 * 1024],
        pool: Vec::new(),
        views: Vec::new(),
    })
});

pub fn profiled(id: u16) -> Option<Arc<ProfiledValue>> {
    let table = PROFILED.lock().ok()?;
    let row = k::ks_profile_read(id.into(), &table.rows).unwrap();
    (row != 0).then(|| table.views[id as usize].clone())
}

pub fn parse_profiled(text: &str) -> Option<ColorValue> {
    let mut tmp = vec![0; text.len()];
    let mut v = [0; 7];
    DECLARED.with_borrow(|session| {
        let scope = session.scopes[session.current[0] as usize]
            .as_ref()
            .unwrap();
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
        let (src, intent) = if v[0] > 12 {
            let (s, i) = &scope.sources[v[0] as usize - 13];
            (s.as_bytes(), i.as_bytes())
        } else {
            (&[][..], &[][..])
        };
        let mut lock = PROFILED.lock().ok()?;
        let Profiles { rows, pool, views } = &mut *lock;
        let needed = rows[1] as usize + css.len() + src.len() + intent.len();
        if needed > pool.len() {
            pool.resize(needed, 0);
        }
        let id = u16::try_from(
            k::ks_profile_intern(css.as_bytes(), src, intent, &v, rows, pool).unwrap(),
        )
        .ok()?;
        if views.len() == id as usize {
            let i = k::ks_profile_read(id.into(), rows).unwrap() as usize;
            let r = &rows[i..i + 11];
            let mut p = r[1] as usize;
            let mut take = |n: u32| {
                let start = p;
                p += n as usize;
                std::str::from_utf8(&pool[start..p]).unwrap().into()
            };
            let text = take(r[2]);
            let source = if r[0] == 0 {
                Source::Icc {
                    src: take(r[3]),
                    intent: take(r[4]),
                }
            } else {
                Source::Named(exact_color::PROFILES[r[0] as usize - 1].1)
            };
            views.push(Arc::new(ProfiledValue {
                source,
                text,
                components: r[6..6 + r[5] as usize]
                    .iter()
                    .copied()
                    .map(f32::from_bits)
                    .collect(),
                alpha: f32::from_bits(r[10]),
            }));
        }
        Some(ColorValue::Profiled(id))
    })
}
