use crate::fw;

fn digest_of_bytes(bytes:&[u8])->String {
    let mut dst=[0;64];
    assert_eq!(fw::cli_digest_of(bytes,&mut dst).unwrap(),64);
    String::from_utf8(dst.to_vec()).unwrap()
}

pub(super) fn fact_line(kind:u32,p:&Path,value:&str)->String {
    let path=p.to_string_lossy();
    let mut dst=vec![0;path.len()+value.len()+11];
    let n=fw::cli_walk_facts(kind,path.as_bytes(),value.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

impl Walk {
    fn fresh(&mut self, dir:&Path)->Fresh {
        let mut designs=false;
        for f in &mut self.files {
            let same=f.path.canonicalize().ok()==f.target;
            let mut action=fw::cli_fw_file(0,f.design,same,f.target.is_some(),!same && f.path.exists()).unwrap();
            if action==3 {
                let now=stamp(&f.path);
                let same_file=matches!((&now,&f.stamp),(Some(a),Some(b)) if a.3==b.3);
                action=fw::cli_fw_file(1,f.design,now==f.stamp,f.stamp.is_some(),same_file).unwrap();
                if action==4 {
                    action=fw::cli_fw_file(2,f.design,read(&f.path)==f.digest,false,false).unwrap();
                }
                if action==5 {f.stamp=now; continue}
            }
            match action {
                0=>(),1=>designs=true,2=>return Fresh::Stale,_=>unreachable!()
            }
        }
        let manifests=self.manifests.iter().all(|(p,d)|*d==p.is_file().then(||read(p)));
        let modules=manifests && self.modules==Walk::modules(dir);
        match fw::cli_fw_fresh(designs,self.base.is_some(),manifests,modules).unwrap() {
            0=>Fresh::Same,1=>Fresh::Designs,2=>Fresh::Stale,_=>unreachable!()
        }
    }
}
