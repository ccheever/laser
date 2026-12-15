use crate::apple_k::*;
impl Registry {
    pub(crate) fn flags(&self) -> u32 {
        let mut bits = u32::from(self.open_at_creation)
            | (u32::from(self.accessible) << 1)
            | (u32::from(self.requests) << 2)
            | (u32::from(self.account_requests) << 3)
            | (u32::from(self.lists) << 4)
            | (u32::from(self.list_seek) << 5)
            | (u32::from(self.router) << 6)
            | (u32::from(self.transport) << 7);
        #[cfg(target_vendor = "apple")]
        { bits |= u32::from(self.settings.is_some()) << 8; }
        bits | (u32::from(self.row_pairs.is_some()) << 9)
    }
    pub(crate) fn project(&mut self, bits: u32) {
        self.open_at_creation = bits & 1 != 0;
        self.accessible = bits & 2 != 0;
        self.requests = bits & 4 != 0;
        self.account_requests = bits & 8 != 0;
        self.lists = bits & 16 != 0;
        self.list_seek = bits & 32 != 0;
        self.router = bits & 64 != 0;
        self.transport = bits & 128 != 0;
    }
    fn create(deferred: bool) -> Self {
        let mut r = Self::default();
        r.project(apple_links_create(deferred).unwrap());
        r
    }
    pub fn core() -> Self { Self::create(false) }
    pub fn into_raw(self) -> *mut c_void { Box::into_raw(Box::new(self)).cast() }
    pub unsafe fn take(raw: *mut c_void) -> Self {
        let mut r = if raw.is_null() { Self::default() } else { *Box::from_raw(raw.cast()) };
        r.project(apple_links_transfer(!raw.is_null(), r.flags()).unwrap());
        r
    }
    fn select(&mut self, action: u32) {
        let bits = apple_links_select(self.flags(), action, cfg!(target_vendor="apple")).unwrap();
        self.project(bits);
        let request = apple_links_install(action, cfg!(target_vendor="apple")).unwrap();
        if request == 2 {
            self.row_pairs = Some(crate::default_row_pairs());
        }
        #[cfg(target_vendor="apple")]
        if request == 3 {
            self.settings = Some(crate::settings::install);
        }
    }
    pub fn select_requests(&mut self) { self.select(0) }
    pub fn select_account_requests(&mut self) { self.select(1) }
    pub fn select_lists(&mut self) { self.select(5) }
    pub fn select_seek(&mut self) { self.select(6) }
    pub fn configure<const PAIR: bool>(&self, engine: &mut crate::CoreEngine) {
        let mut op = 0;
        loop {
            op = apple_links_configure(self.flags(), self.border_grid.is_some() as u32, PAIR, op).unwrap();
            match op {
                0 => return,
                1 => engine.set_border_grid(self.border_grid.unwrap()),
                2 => engine.set_row_pairs(self.row_pairs),
                #[cfg(target_vendor="apple")]
                3 => self.settings.unwrap()(engine),
                _ => unreachable!(),
            }
        }
    }
    fn diagnostic(code: u32) -> Result<(), String> {
        if code == 0 { return Ok(()) }
        let mut text = vec![0; apple_links_diagnostic(code, &mut []).unwrap() as usize];
        let n = apple_links_diagnostic(code, &mut text).unwrap();
        assert_eq!(n as usize, text.len());
        Err(String::from_utf8(text).unwrap())
    }
    pub fn check_session_bytes(&self, bytes: &[u8]) -> Result<(), String> {
        if !apple_links_session(self.flags()).unwrap() { return Ok(()) }
        const TABLES: u128 = crate::core_product::LINKS.admitted_tables_mask();
        Self::diagnostic(crate::apple_wire::check(bytes, TABLES)?)
    }
    pub fn check_origin_plan(&self, plan: &exact_plan::Plan,
        needs_account_classification: impl FnOnce() -> bool) -> Result<(), String> {
        let kinds: Vec<u8> = plan.nodes.iter().map(|node| node.node_type).collect();
        let mut text = Vec::new();
        let ends: Vec<u32> = plan.sources.iter().map(|s| s.name)
            .chain(plan.resources.iter().map(|r| r.source)).map(|id| {
                text.extend_from_slice(plan.str(id).as_bytes());
                text.len().try_into().unwrap()
            }).collect();
        let bits = apple_links_scan(&kinds, &ends, &text).unwrap();
        let lists = bits & 1 != 0;
        let foreign = bits & 2 != 0;
        let query = |answer| apple_links_origin(self.flags(), lists, plan.fetches.len() as u32,
            plan.mutations.len() as u32, foreign, plan.router.is_some(),
            plan.resources.len() as u32, answer).unwrap();
        let status = query(0);
        Self::diagnostic(if status == 16 { query(1 + u32::from(needs_account_classification())) } else { status })
    }
}

#[no_mangle]
pub unsafe extern "C" fn exact_links_border_grid(raw: *mut c_void, scale: f32) {
    let bits = apple_links_grid(scale.to_bits()).unwrap();
    (*raw.cast::<Registry>()).border_grid = if bits == 0 { None } else {
        Some(exact_core::style_ir::BorderGrid::new(f32::from_bits(bits)).unwrap())
    };
}

#[cfg_attr(not(feature="captured-archive"), no_mangle)]
pub unsafe extern "C" fn exact_links_create() -> *mut c_void { Registry::create(false).into_raw() }

#[cfg_attr(not(feature="captured-archive"), no_mangle)]
pub unsafe extern "C" fn exact_links_create_deferred() -> *mut c_void { Registry::create(true).into_raw() }

macro_rules! selector {
    ($module:ident, $id:expr) => {
        pub mod $module {
            use super::*;
            #[cfg_attr(not(feature="captured-archive"),export_name=concat!("exact_links_",stringify!($module)))]
            pub unsafe extern "C" fn select(raw: *mut c_void) {
                (*raw.cast::<Registry>()).select($id);
            }
        }
    };
}
