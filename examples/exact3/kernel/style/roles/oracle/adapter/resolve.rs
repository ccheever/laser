pub fn role_of(id: u8) -> Option<&'static ColorRole> {
    (k::ks_style_roles_role_of(id.into()).unwrap() != 0).then(|| &COLOR_ROLES[id as usize])
}
pub fn role_pair(id: u8, column: Column) -> ColorValue {
    unpack(k::ks_style_roles_role_pair(id.into(), column == Column::Neutral).unwrap()).unwrap()
}
pub fn role_fallback(id: u8) -> ColorValue {
    role_pair(id, column())
}
pub fn accent() -> u8 {
    k::ks_style_roles_accent().unwrap() as u8
}
pub fn tint(id: u8) -> bool {
    k::ks_style_roles_tint(id.into()).unwrap()
}
thread_local! {
    static AUTHORED: std::cell::Cell<Packed> = std::cell::Cell::new(pack(None));
}
pub struct AccentScope(
    k::KsAccentScope,
    [Packed; 2],
    std::marker::PhantomData<std::rc::Rc<()>>,
);
fn exchange_accent(next: Packed, restore: bool) -> (k::KsAccentScope, [Packed; 2]) {
    AUTHORED.with(|slot| {
        let mut values = [Packed::default(); 2];
        let guard = k::ks_roles_accent_scope(
            slot as *const _ as usize as u64,
            slot.get(),
            next,
            restore,
            &mut values,
        )
        .unwrap();
        slot.set(values[0]);
        (guard, values)
    })
}
pub fn authored_accent(accent: Option<ColorValue>) -> AccentScope {
    let (guard, values) = exchange_accent(pack(accent), false);
    AccentScope(guard, values, std::marker::PhantomData)
}
impl Drop for AccentScope {
    fn drop(&mut self) {
        let saved = self.1[self.0.previous as usize];
        exchange_accent(saved, true);
    }
}
pub fn scoped_accent() -> Option<ColorValue> {
    unpack(AUTHORED.get())
}
pub fn accented(c: ColorValue, accent: Option<ColorValue>) -> ColorValue {
    unpack(k::ks_style_roles_accented(pack(Some(c)), AUTHORED.get(), pack(accent)).unwrap())
        .unwrap()
}
pub fn painted_accent(c: ColorValue, dark: bool) -> Option<Color> {
    let a = unpack(k::ks_style_roles_painted_accent(pack(Some(c)), AUTHORED.get()).unwrap())?;
    let _scope = authored_accent(None);
    let v = pack(Some(a));
    Some(Paint::new(v, 3).resolve(v, dark))
}
#[track_caller]
fn replacement(c: ColorValue) -> Packed {
    pack(match c {
        ColorValue::Role(id) => overridden(id),
        _ => None,
    })
}
#[track_caller]
pub fn painted_override(c: ColorValue) -> Option<ColorValue> {
    let design = match c {
        ColorValue::Role(_) => overridden(accent()),
        _ => None,
    };
    unpack(k::ks_style_roles_painted_override(pack(Some(c)), replacement(c), pack(design)).unwrap())
}
impl ColorValue {
    #[track_caller]
    pub fn themed(self) -> Self {
        let value = match self {
            Self::Role(id) if tint(id) => pack(None),
            _ => replacement(self),
        };
        unpack(k::ks_color_value_themed(pack(Some(self)), value).unwrap()).unwrap()
    }
    pub fn system_name(self) -> Option<&'static str> {
        match k::ks_color_value_system_name(pack(Some(self))).unwrap() {
            1 => Some(COLOR_ROLES[pack(Some(self)).bits as usize].alias),
            2 => Some("-exact-fill"),
            _ => None,
        }
    }
    #[track_caller]
    pub fn fallback(self) -> Self {
        let c = pack(Some(self));
        let p = Paint::new(c, 2);
        unpack(k::ks_roles_clip(c, &p.rows, column() == Column::Neutral).unwrap()).unwrap()
    }
}
