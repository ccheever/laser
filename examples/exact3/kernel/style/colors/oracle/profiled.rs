use laser_style as k;
use std::cell::RefCell;

// TLS lends one arena. K owns the frame positions and packed ranges.
// The iterator runs before borrowing TLS, even if it parses recursively.
#[derive(Default)]
struct Loans {
    names: Vec<u8>,
    files: Vec<u8>,
    bindings: Vec<k::KsDeclared>,
}
struct Session {
    cursors: [u32; 3],
    frames: Vec<k::KsProfileFrame>,
    pool: Vec<u8>,
    rows: Vec<k::KsDeclared>,
}
thread_local! {
    static DECLARED: RefCell<Session> = RefCell::new(Session{
        cursors:[0;3],frames:vec![Default::default()],pool:Vec::new(),rows:Vec::new(),
    });
}
pub struct DeclarationScope {
    previous: k::KsDeclarationScope,
    thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
pub fn declarations<'a>(
    rows: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
) -> DeclarationScope {
    let mut next = Loans::default();
    for (name, src, intent) in rows {
        let name_end = next.names.len() + 4 + name.len();
        let files_end = next.files.len() + src.len() + intent.len();
        u32::try_from(name_end).expect("profile names exceed the ABI extent");
        u32::try_from(files_end).expect("profile data exceeds the ABI extent");
        next.names.resize(name_end, 0);
        next.files.resize(files_end, 0);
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
        previous: DECLARED.with_borrow_mut(|session| {
            let Session {
                cursors,
                frames,
                pool,
                rows,
            } = session;
            // At most one new row per live scope, plus the empty scope.
            let end = cursors[1] as usize + next.names.len() + next.files.len();
            u32::try_from(end).expect("declaration scopes exceed the ABI extent");
            pool.resize(end, 0);
            rows.resize(
                cursors[2] as usize + next.bindings.len(),
                Default::default(),
            );
            let attempt = |frames: &mut [k::KsProfileFrame],
                           cursors: &mut [u32],
                           pool: &mut [u8],
                           rows: &mut [k::KsDeclared]| {
                k::ks_scope_open(
                    super::wide::profile_thread(),
                    &next.names,
                    &next.files,
                    &next.bindings,
                    cursors,
                    frames,
                    pool,
                    rows,
                )
                .unwrap()
            };
            let mut guard = attempt(frames, cursors, pool, rows);
            if guard.previous == u32::MAX {
                frames.push(Default::default());
                guard = attempt(frames, cursors, pool, rows);
                assert_ne!(guard.previous, u32::MAX);
            }
            guard
        }),
        thread: std::marker::PhantomData,
    }
}
impl Drop for DeclarationScope {
    fn drop(&mut self) {
        DECLARED.with_borrow_mut(|session| {
            let Session {
                cursors,
                frames,
                pool,
                rows,
            } = session;
            assert!(k::ks_scope_close(
                super::wide::profile_thread(),
                self.previous,
                cursors,
                frames,
                pool,
                rows
            )
            .unwrap());
        });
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
    let text = super::Color::k_input(text, true)?;
    let mut tmp = vec![0; text.len()];
    let mut v = [0; 7];
    DECLARED.with_borrow(|scope| {
        let frame = k::ks_scope_current(&scope.cursors, &scope.frames).unwrap();
        let names = &scope.pool[frame.start as usize..frame.files as usize];
        let files = &scope.pool[frame.files as usize..frame.end as usize];
        let bindings = &scope.rows[frame.first as usize..][..frame.count as usize];
        let css = super::Color::k_css(|dst| {
            k::ks_profile_parse(
                text.as_bytes(),
                names,
                super::wide::limited(),
                &mut tmp,
                &mut v,
                dst,
            )
            .unwrap()
        })?;
        let mut lock = PROFILED.lock().ok()?;
        let Profiles { rows, pool, roots } = &mut *lock;
        let needed = rows[1] as usize + css.len() + files.len();
        pool.resize(needed.min(u32::MAX as usize), 0);
        let change =
            k::ks_profile_publish(css.as_bytes(), files, bindings, &v, rows, pool).unwrap();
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
