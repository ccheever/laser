impl SwiftHooks {
    fn write_k(&self,host_only:bool,out:&mut String) {
        let (flags,splits,routes)=(self.swift_bits(),self.split_cells(),self.route_bytes());
        let contacts=self.contacts();
        out.push_str(&k::render(&flags,host_only as u32,&splits,&routes,
            self.auth.as_deref().unwrap_or("").as_bytes(),self.world_surface.as_deref().unwrap_or("").as_bytes(),&contacts));
    }
}
