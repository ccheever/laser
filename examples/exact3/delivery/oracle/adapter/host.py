def install_host(body,here,read,write):
    s=read("host")
    s=s.replace("impl HostSession {","impl HostSession {\n"+(here/"host.rs").read_text())
    s=s.replace("if prior_os_boot_id > 0 {","if delivery_k::host::del_prior(prior_os_boot_id).unwrap() {")
    s=body(s,"    pub fn status_json(","Self::json(self.launch.active,true,self.launch.boot_id,self.first_pixel_ms,self.healthy)")
    s=body(s,"    pub fn active_release_json(","Self::json(release,false,None,None,false)")
    for i,name in enumerate(["suspend","resume","report_unhealthy","mark_first_pixel","mark_healthy","mark_clean_exit","mark_abnormal_exit","abandon"],1):
        call="self.lifecycle("+str(i)+","+("reason" if i==3 else '""')+","+("now_ms" if i in (3,4,5,7) else "0")+")"
        if i==3:call+="?;Ok(self.launch.active)"
        if i==8:call+=".unwrap();"
        s=body(s,"    pub fn "+name+"(",call)
    s=s.replace("if metadata_json.len() > METADATA_JSON_LIMIT {","if delivery_k::host::del_host_input(now,metadata_json.len() as u64,false).unwrap()==2 {")
    s=s.replace("if bundle_json.len() > BUNDLE_JSON_LIMIT {","if delivery_k::host::del_host_input(stage_now,bundle_json.len() as u64,true).unwrap()==3 {")
    s=body(s,"fn require_clock(",'''
    let secs=now_secs.unwrap_or_default();
    match delivery_k::host::del_host_input(secs,0,false).unwrap(){
        1=>Err(Error::Trust(TrustError::ClockUnavailable)),
        _=>Ok(secs)
    }''')
    write("host",s)
    s=read("host")
    write("host",s[:s.index("impl CrashMarkerSlot {")]+(here/"slot.rs").read_text()+s[s.index("/// Session-owned"):])
    s=body(read("host"),"    pub fn launch_json(","Self::launch_input(0,config_json,None,None,&[],prior)")
    s=body(s,"    pub fn launch_json_in(","Self::launch_input(1,config_json,Some(base_dir),None,&[],prior)")
    s=body(s,"    pub fn launch_bootstrap_assets_json(",
           "Self::launch_input(2,bootstrap_json,None,Some((store_root,embedded_dir)),embedded_assets_json,prior)")
    write("host",s+"\nimpl HostSession {\n"+(here/"input.rs").read_text()+"}\n")
