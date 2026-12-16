use crate::apple_k::*;
impl Registry {
    pub(crate) fn flags(&self) -> u32 {
        let fields = [
            self.open_at_creation, self.accessible, self.requests, self.account_requests,
            self.lists, self.list_seek, self.router, self.transport,
            #[cfg(all(target_vendor="apple", not(exact_core_no_std)))]
            self.settings.is_some(),
            #[cfg(not(all(target_vendor="apple", not(exact_core_no_std))))]
            false,
            #[cfg(not(target_os="android"))]
            self.row_pairs.is_some(),
            #[cfg(target_os="android")]
            false,
        ];
        apple_registry_read(&fields.map(u8::from)).unwrap()
    }
    pub(crate) fn project(&mut self, bits: u32) {
        let mut fields = [0; 8];
        assert!(apple_registry_write(bits, &mut fields).unwrap());
        [self.open_at_creation, self.accessible, self.requests, self.account_requests,
         self.lists, self.list_seek, self.router, self.transport] = fields.map(|v| v != 0);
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
        let bits = apple_links_select(self.flags(), action, cfg!(all(target_vendor="apple", not(exact_core_no_std)))).unwrap();
        self.project(bits);
        let request = apple_links_install(action, cfg!(all(target_vendor="apple", not(exact_core_no_std)))).unwrap();
        let hook = apple_registry_hook(request, cfg!(target_os="android")).unwrap();
        #[cfg(not(target_os="android"))]
        if hook == 105 {
            self.row_pairs = Some(crate::default_row_pairs());
        }
        #[cfg(all(target_vendor="apple", not(exact_core_no_std)))]
        if hook == 101 {
            self.settings = Some(crate::settings::install);
        }
    }
    pub fn select_requests(&mut self) { self.select(0) }
    pub fn select_account_requests(&mut self) { self.select(1) }
    pub fn select_lists(&mut self) { self.select(5) }
    pub fn select_seek(&mut self) { self.select(6) }
    #[cfg(not(target_os="android"))]
    pub fn configure<const PAIR: bool>(&self, engine: &mut crate::CoreEngine) {
        let mut op = 0;
        loop {
            op = apple_links_configure(self.flags(), self.border_grid.is_some() as u32, PAIR, op).unwrap();
            match op {
                0 => return,
                1 => engine.set_border_grid(self.border_grid.unwrap()),
                2 => {
                    engine.set_row_pairs(self.row_pairs);
                    if std::env::var_os("APPLE_TRACE").is_some() { eprintln!("Effect:set_row_pairs"); }
                },
                #[cfg(all(target_vendor="apple", not(exact_core_no_std)))]
                3 => self.settings.unwrap()(engine),
                _ => unreachable!(),
            }
        }
    }
    #[cfg(not(exact_core_no_std))]
    fn diagnostic(code: u32) -> Result<(), String> {
        if code == 0 { return Ok(()) }
        let mut text = vec![0; apple_links_diagnostic(code, &mut []).unwrap() as usize];
        let n = apple_links_diagnostic(code, &mut text).unwrap();
        assert_eq!(n as usize, text.len());
        Err(String::from_utf8(text).unwrap())
    }
    #[cfg(not(exact_core_no_std))]
    pub fn check_session_bytes(&self, bytes: &[u8]) -> Result<(), String> {
        if !apple_links_session(self.flags()).unwrap() { return Ok(()) }
        const TABLES: u128 = crate::core_product::LINKS.admitted_tables_mask();
        Self::diagnostic(crate::apple_wire::check(bytes, TABLES)?)
    }
    #[cfg(not(exact_core_no_std))]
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

#[cfg(not(any(exact_core_product, target_os="android")))]
#[no_mangle]
pub unsafe extern "C" fn exact_links_border_grid(raw: *mut c_void, scale: f32) {
    let bits = apple_links_grid(scale.to_bits()).unwrap();
    (*raw.cast::<Registry>()).border_grid = if bits == 0 { None } else {
        Some(exact_core::style_ir::BorderGrid::new(f32::from_bits(bits)).unwrap())
    };
}

#[cfg(not(exact_core_product))]
#[cfg_attr(any(not(feature="captured-archive"),exact_apple_canvas), no_mangle)]
pub unsafe extern "C" fn exact_links_create() -> *mut c_void { Registry::create(false).into_raw() }

#[cfg(not(exact_core_product))]
#[cfg_attr(any(not(feature="captured-archive"),exact_apple_canvas), no_mangle)]
pub unsafe extern "C" fn exact_links_create_deferred() -> *mut c_void { Registry::create(true).into_raw() }

macro_rules! selector {
    ($module:ident, $id:expr, $always:meta) => {
        #[cfg(not(exact_core_product))]
        pub mod $module {
            use super::*;
            #[cfg_attr(any(not(feature="captured-archive"), exact_apple_canvas, $always),export_name=concat!("exact_links_",stringify!($module)))]
            pub unsafe extern "C" fn select(raw: *mut c_void) {
                (*raw.cast::<Registry>()).select($id);
            }
        }
    };
}
