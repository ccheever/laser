def install_manifest(body,here,read,write):
    lib=body(read("lib"),"    pub fn reads(","delivery_k::manifest::del_reads(self.min_read,self.max_read,version).unwrap()")
    lib=lib[:lib.index("fn check_envelope(")]+(here/"envelope.rs").read_text().replace("pub fn","fn")+(here/"manifest.rs").read_text()+lib[lib.index("fn check_asset_path("):]
    write("lib",lib)
    s=read("store")
    s=s[:s.index("    pub(crate) fn verify_recovery(")]+(here/"migrate.rs").read_text()+s[s.index("    pub fn quarantined("):]
    s=body(s,"    fn accept_trust(",'''
        let mut floors=[boot.root_floor,boot.targets_floor];
        let mut op=0;
        let mut error=None;
        loop{
            op=delivery_k::manifest::del_accept(&mut floors,next.root_version,next.targets_seq_floor,op,before!=next,error.is_some()).unwrap();
            error=match op{
                1=>self.write_trust(next).err(),
                2=>{
                    boot.root_floor=floors[0];
                    boot.targets_floor=floors[1];
                    self.write_boot(boot).err()
                },
                3=>return Ok(()),4=>return Err(error.unwrap()),_=>unreachable!(),
            }
        }''')
    write("store",s)
    write("record",body(read("record"),"    pub(crate) fn same_recovery(",'''
        delivery_k::manifest::del_recovery(self.activation,before.activation,self.active==before.active,
            self.healthy==before.healthy,self.stable,before.stable).unwrap()'''))
