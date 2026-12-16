use super::{k, pack, reported_generation, unpack, ColorValue};
use crate::style::wide::Keep;
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicU64, Ordering};

static TICKET: AtomicU64 = AtomicU64::new(1);
#[derive(Default)]
pub(super) struct Snapshot {
    pub(super) keys: Vec<u32>,
    pub(super) tags: Vec<u32>,
    pub(super) bits: Vec<u64>,
    state: k::KsRoles,
    _held: Keep,
}

impl Snapshot {
    fn stage(old: Option<&Self>, batch: &[(u8, ColorValue)]) -> Self {
        let changes: Vec<_> = batch
            .iter()
            .map(|&(id, c)| k::KsRoleChange {
                id: id.into(),
                value: pack(Some(c)),
            })
            .collect();
        let (ids, tags, bits): (&[u32], &[u32], &[u64]) =
            old.map_or((&[], &[], &[]), |s| (&s.keys, &s.tags, &s.bits));
        let n = ids.len() + changes.len();
        let (mut keys, mut kinds, mut values, mut holds) =
            (vec![0; n], vec![0; n], vec![0; n], vec![0; n]);
        let staged = k::ks_roles_apply(
            ids,
            tags,
            bits,
            &changes,
            old.is_none(),
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut keys,
            &mut kinds,
            &mut values,
            &mut holds,
        )
        .unwrap();
        assert_eq!(staged.first, 0);
        keys.truncate(staged.count as usize);
        kinds.truncate(staged.count as usize);
        values.truncate(staged.count as usize);
        let held = Keep::of(|m| {
            for &id in &holds[..staged.kept as usize] {
                m.color(ColorValue::Wide(id as u16));
            }
        });
        let state = k::ks_roles_new(&staged, TICKET.fetch_add(1, Ordering::AcqRel)).unwrap();
        Self {
            keys,
            tags: kinds,
            bits: values,
            state,
            _held: held,
        }
    }
}

#[derive(Default)]
pub struct Roles(pub(super) RefCell<Snapshot>);
impl Roles {
    pub fn new(next: Vec<(u8, ColorValue)>) -> Rc<Self> {
        Rc::new(Self(RefCell::new(Snapshot::stage(None, &next))))
    }
    pub fn generation(&self) -> u64 {
        self.0.borrow().state.generation
    }
    pub fn overrides(&self) -> Vec<(u8, ColorValue)> {
        let s = self.0.borrow();
        s.keys
            .iter()
            .enumerate()
            .map(|(i, &key)| {
                (
                    key as u8,
                    unpack(k::ks_roles_overrides(&s.tags, &s.bits, i as u32).unwrap()).unwrap(),
                )
            })
            .collect()
    }
    pub fn set(&self, changes: &[(u8, ColorValue)]) {
        let next = Snapshot::stage(Some(&self.0.borrow()), changes);
        self.0.replace(next);
    }
}
thread_local! {
    static BOUND: RefCell<Option<Rc<Roles>>> = const {RefCell::new(None)};
    static INSTALLED: RefCell<Vec<Weak<Roles>>> = const {RefCell::new(Vec::new())};
    static HELD: RefCell<Rc<Roles>> = RefCell::new(Rc::default());
}
fn select(current: Option<Rc<Roles>>) -> (Option<Rc<Roles>>, bool) {
    INSTALLED.with_borrow(|list| {
        let live: Vec<_> = list
            .iter()
            .map(|w| u8::from(w.strong_count() > 0))
            .collect();
        let answer = k::ks_style_roles_session_bound(&live, current.is_some()).unwrap();
        let value = match answer >> 32 {
            1 => current,
            _ => (answer as u32)
                .checked_sub(1)
                .and_then(|i| list[i as usize].upgrade()),
        };
        (value, answer >> 32 == 2)
    })
}
#[track_caller]
pub fn bound() -> Rc<Roles> {
    let (value, warn) = select(BOUND.with_borrow(Clone::clone));
    if warn {
        unbound(std::panic::Location::caller())
    }
    value.unwrap_or_default()
}
pub fn installed() -> Option<Rc<Roles>> {
    select(None).0
}
pub struct RolesScope(Option<Rc<Roles>>);
fn exchange(
    slot: &mut Option<Rc<Roles>>,
    next: Option<Rc<Roles>>,
    restore: bool,
) -> Option<Rc<Roles>> {
    let action = k::ks_style_roles_session_bind(slot.is_some(), next.is_some(), restore).unwrap();
    let guard = if action & 1 != 0 { slot.take() } else { None };
    *slot = if action >> 8 == 2 { next } else { None };
    guard
}
pub fn bind(roles: &Rc<Roles>) -> RolesScope {
    RolesScope(BOUND.with_borrow_mut(|s| exchange(s, Some(roles.clone()), false)))
}
impl Drop for RolesScope {
    fn drop(&mut self) {
        let _ = BOUND.try_with(|s| {
            let _ = exchange(&mut s.borrow_mut(), self.0.take(), true);
        });
    }
}
fn register(list: &mut Vec<Weak<Roles>>, roles: &Rc<Roles>, installing: bool) {
    let handles: Vec<_> = list.iter().map(|w| w.as_ptr() as usize as u64).collect();
    let live: Vec<_> = list
        .iter()
        .map(|w| u8::from(w.strong_count() > 0))
        .collect();
    let mut order = vec![0; list.len() + 1];
    let n = k::ks_style_roles_session_install(
        &handles,
        &live,
        Rc::as_ptr(roles) as usize as u64,
        installing,
        &mut order,
    )
    .unwrap();
    list.push(Rc::downgrade(roles));
    *list = order[..n as usize]
        .iter()
        .map(|&i| list[i as usize].clone())
        .collect();
}
pub fn install(roles: &Rc<Roles>) {
    INSTALLED.with_borrow_mut(|list| register(list, roles, true))
}
pub struct Installed(Rc<Roles>);
impl Installed {
    pub fn new(roles: Rc<Roles>) -> Self {
        Self(roles)
    }
    pub fn roles(&self) -> &Rc<Roles> {
        &self.0
    }
    pub fn install(&mut self) {
        install(&self.0)
    }
    pub fn uninstall(&mut self) {
        let _ = INSTALLED.try_with(|list| register(&mut list.borrow_mut(), &self.0, false));
    }
}
impl Drop for Installed {
    fn drop(&mut self) {
        self.uninstall()
    }
}
#[track_caller]
pub fn overrides() -> Vec<(u8, ColorValue)> {
    bound().overrides()
}
#[track_caller]
pub fn generation() -> u64 {
    k::ks_roles_generation(reported_generation(), bound().generation()).unwrap()
}
pub fn set_overrides(next: Vec<(u8, ColorValue)>) -> bool {
    let roles = Roles::new(next);
    let before = bound();
    let replaced = {
        let a = before.0.borrow();
        let b = roles.0.borrow();
        k::ks_style_roles_session_set_overrides(
            &a.keys, &a.tags, &a.bits, &b.keys, &b.tags, &b.bits,
        )
        .unwrap()
    };
    install(&roles);
    HELD.with_borrow_mut(|h| *h = roles);
    replaced
}

fn unbound(at: &'static std::panic::Location<'static>) {
    static SEEN: std::sync::Mutex<(Vec<u64>, Vec<u8>)> =
        std::sync::Mutex::new((Vec::new(), Vec::new()));
    let file = at.file().as_bytes();
    let record = |sites: &mut [u64], files: &mut [u8], count: usize, used: usize, available| {
        k::ks_roles_log(
            sites,
            files,
            count.try_into().unwrap(),
            used.try_into().unwrap(),
            file,
            at.line(),
            available,
            cfg!(debug_assertions),
        )
        .unwrap()
    };
    let action = match SEEN.lock() {
        Ok(mut log) => {
            let (sites, files) = &mut *log;
            let (count, used) = (sites.len(), files.len());
            sites.resize(count + 1, 0);
            files.resize(used + file.len(), 0);
            let result = record(sites, files, count, used, true);
            if result & 1 == 0 {
                sites.truncate(count);
                files.truncate(used);
            }
            result
        }
        Err(_) => record(&mut [], &mut [], 0, 0, false),
    };
    assert_ne!(action, 0);
    if action & 1 != 0 {
        crate::diagnostic(format_args!("exact: a role resolved at {at} with no session bound while several live on this thread: the newest installed one's (LLP 1121 stage 5)"));
    }
    assert!(
        action & 2 == 0,
        "a role resolved at {at} with no session bound while several live on this thread"
    );
}
