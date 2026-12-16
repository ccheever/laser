mod wasm {
    include!("const_wasm.rs");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthorityKind {
    Production,
    #[cfg(any(test, feature = "dev-authority"))]
    Development,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildAuthority(AuthorityKind);

impl BuildAuthority {
    pub const PRODUCTION: Self = Self(AuthorityKind::Production);

    #[cfg(any(test, feature = "dev-authority"))]
    pub const fn development_linked() -> Self {
        let tag = wasm::invoke(include_bytes!("linked_development_linked.code"), &[0]);
        Self([AuthorityKind::Production, AuthorityKind::Development][tag as usize])
    }

    pub const fn is_development(self) -> bool {
        #[cfg(any(test, feature = "dev-authority"))]
        let code = include_bytes!("linked_authority.code");
        #[cfg(not(any(test, feature = "dev-authority")))]
        let code = include_bytes!("production_authority.code");
        wasm::invoke(code, &[self.0 as u32, 0]) != 0
    }
}
