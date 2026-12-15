pub fn has_calls(plan:&Plan)->bool {
    let mut s=Vec::new();
    for row in &plan.modules { super::bridge::field(&mut s,plan.str(row.package)); }
    super::bridge::ffi::at_packages_has_local(&s).unwrap()==1
}

pub fn has_views(plan:&Plan)->bool {
    let mut s=Vec::new();
    for row in &plan.views { super::bridge::field(&mut s,plan.str(row.package)); }
    super::bridge::ffi::at_packages_has_local(&s).unwrap()==1
}

    pub fn local_views(&self)->bool {
        super::bridge::ffi::at_packages_local_views(self.bindings.len().try_into().unwrap()).unwrap()
    }

    pub fn selected(&self)->bool {
        super::bridge::ffi::at_packages_selected(self.providers.len().try_into().unwrap(),self.legacy.len().try_into().unwrap()).unwrap()
    }

    pub fn can_reuse_host(&self)->bool {
        super::bridge::ffi::at_packages_can_reuse(self.providers.len().try_into().unwrap(),self.legacy.len().try_into().unwrap(),self.legacy_root.is_some()).unwrap()
    }
