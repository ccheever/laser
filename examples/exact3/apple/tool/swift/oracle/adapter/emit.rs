impl SwiftHooks {
    fn write_k(&self,host_only:bool,out:&mut String){
        let bits=self.swift_bits();
        let args=k::at_swift_window_flags(&bits).unwrap();
        let [session,viewport,owner,app]=self.provider_loans(args&2!=0);
        let contacts=self.contacts();
        out.push_str(&k::string(|d| k::at_swift_hooks_emit(&bits,host_only,session.as_bytes(),
            viewport.as_bytes(),owner.as_bytes(),app.as_bytes(),self.auth.as_deref().unwrap_or("").as_bytes(),
            self.world_surface.as_deref().unwrap_or("").as_bytes(),&contacts,d)));
    }
}
