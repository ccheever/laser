"""Replace only mapped functions. Keep all test modules byte-identical."""
import os, re, shutil
from pathlib import Path

here=Path(__file__).resolve().parent


def body(src, signature, new):
    start=src.index("{",src.index(signature))
    end=src.index("\n"+("    " if signature.startswith("    ") else "")+"}",start)
    return src[:start+1]+"\n"+new+src[end:]


def install(rust, dst):
    if not dst.exists():
        shutil.copytree(rust,dst,symlinks=True)
    lib=dst/"delivery/src"
    shutil.copytree(rust/"delivery/src",lib,dirs_exist_ok=True)
    def read(name):
        return (lib/(name+".rs")).read_text()
    def write(name,s):
        (lib/(name+".rs")).write_text(s)
    write("lib",read("lib")+"\nmod packet;\n")
    for f in ["packet.rs","evolution_packet.rs"]:
        shutil.copy(here/f,lib/f)
    evo=read("evolution").split("impl SafeModeRefusal {")[0]
    evo=evo[:evo.index("/// Fail-closed Format-7")]+evo[evo.index("/// Directional `(min_reader_version"):]
    evo=body(evo,"    pub const fn is_valid","delivery_k::evolution::del_range_valid(self.min_reader_version,self.written_version).unwrap()")
    evo=body(evo,"    pub const fn reads","delivery_k::evolution::del_range_reads(self.min_reader_version,self.written_version,version).unwrap()")
    evo=evo.replace("const fn is_valid","fn is_valid").replace("const fn reads","fn reads")
    write("evolution",evo+(here/"evolution.rs").read_text())
    faults=body(read("faults"),"pub fn validate_telemetry_tag_key",'''
    delivery_k::faults::del_tag(key.as_bytes()).unwrap().then_some(())
        .ok_or("telemetry attribute key forbidden by schema PII exclusion")''')
    write("faults",faults)
    for t in (rust/"delivery").rglob("*.rs"):
        if "tests" in t.parts or t.name.endswith("_tests.rs"):
            assert t.read_bytes()==(dst/t.relative_to(rust)).read_bytes()
    s=read("lib").split("pub(crate) fn transfer_blob(")[0]
    s=body(s,"    pub fn encode(",'''
        let mut dst=[0;64];
        assert_eq!(delivery_k::transfer::del_hex(&digest,&mut dst).unwrap(),64);
        String::from_utf8(dst.to_vec()).unwrap()''')
    s=body(s,"    pub fn decode(",'''
        let mut dst=[0;32];
        delivery_k::transfer::del_unhex(text.as_bytes(),&mut dst).unwrap().then_some(dst)''')
    s=s.replace("if sha256_bytes(bytes) != digest", "if !delivery_k::transfer::del_hash_ok(bytes,&digest).unwrap()")
    write("lib",s+(here/"transfer.rs").read_text()+"\nmod packet;\n")
    r=read("record")
    r=r[:r.index("pub(crate) fn write_bytes(")]+(here/"record.rs").read_text()+"\n"+r[r.index("pub(crate) fn sync_dir("):]
    r=r.replace("header: &impl Serialize","header: &[u8]")
    r=body(r,"pub(crate) fn write_checkpoint",'''
        let mut bytes=vec![0;CHECKPOINT_BYTES+1+body.len()];
        if delivery_k::record::del_frame(header,body,&mut bytes).unwrap()==0 {
            return Err(crate::directory::invalid("delivery checkpoint header is oversized"));
        }
        write_bytes(path,&bytes)''')
    r=r.replace("bytes[0] != b'[' || bytes[CHECKPOINT_BYTES - 1] != b','","!delivery_k::record::del_checkpoint(&bytes).unwrap()")
    write("record",r)
    s=read("store")
    s=s[:s.index("        let mut bytes = serde_json::to_vec(boot)?;")]+'''
        let (data,len)=crate::boot::encode_boot(boot)?;
        let mut bytes=[0;record::BOOT_BYTES];
        if !delivery_k::record::del_boot_frame(&data[..len],&mut bytes).unwrap(){
            return Err(Error::LaunchRecord);
        }
'''+s[s.index("        #[cfg(test)]",s.index("        let mut bytes = serde_json::to_vec(boot)?;")):]
    write("store",s)
    s=read("store")
    s=s[:s.index("    pub fn stage_update(")]+(here/"stage.rs").read_text()+"\n"+s[s.index("    pub fn missing_blobs("):]
    s=s[:s.index("    pub fn activate_at(")]+(here/"activate.rs").read_text()+"\n"+s[s.index("    pub(crate) fn transaction("):]
    s=body(s,"    fn check_stage_trust(",'''
        match delivery_k::store::del_stage_trust(trust.owner==self.owner,
            trust.digest==stage.trust_sha256,trust.root_version,boot.root_floor,
            self.bootstrap.root_version,trust.targets_floor,boot.targets_floor,
            boot.active.map_or(0,|r|r.id.sequence),trust.time_floor,
            boot.bootstrap_time_floor,self.bootstrap.time_floor).unwrap() {
            0=>Ok(()),1=>Err(Error::StoreOwner),_=>Err(Error::StaleTrust),
        }''')
    write("store",s)
    from boot import install_boot
    install_boot(body,here,read,write)
    write("directory",(here/"directory.rs").read_text())
    write("collection",(here/"collection.rs").read_text())
    trust=dst/"trust/src"
    shutil.copytree(rust/"trust/src",trust,dirs_exist_ok=True)
    t=(trust/"lib.rs").read_text()
    p=(trust/"parse.rs").read_text()
    v=(trust/"verify.rs").read_text()
    api=t[:t.index("mod origin;")]+t[t.index("pub const ROOT_LIMIT"):t.index("impl Ed25519Verifier")]+t[t.index("/// Freshness policy"):]
    api+=p[p.index("#[derive"):p.index("fn malformed")]
    api+=v[v.index("#[derive"):v.index("fn check_domain_channel")]
    packet=(here.parent/"trust_packet.rs").read_text()
    (trust/"lib.rs").write_text(api+packet[packet.index("fn pins"):]+(here/"trust.rs").read_text())
    write("lib",body(read("lib"),"pub fn validate_origin_url(","delivery_k::trust::trust_valid_origin_url(origin.as_bytes(),true).unwrap()"))
    from host import install_host
    install_host(body,here,read,write)
    from assets import install_assets
    install_assets(body,here,read,write)
    from faults import install_faults
    install_faults(body,here,read,write)
    from manifest import install_manifest
    install_manifest(body,here,read,write)
    write("boot",read("boot")+(here/"boot_bytes.rs").read_text())
    from files import install_files
    install_files(body,here,read,write)
    from startup import install_startup
    install_startup(body,here,read,write)
    from lifecycle import install_lifecycle
    install_lifecycle(body,here,read,write)
    from handoff import install_handoff
    install_handoff(body,here,read,write)
    s=body(read("store"),"    fn write_trust(",'''
        let body=serde_json::to_vec(&TrustRecord(trust.clone()))?;
        let t=self.describe_trust(trust,&body);
        let mut header=[0;384];
        let n=delivery_k::store::del_trust_header(&t.owner,&t.digest,t.root_version,
            t.targets_floor,t.time_floor,&mut header).unwrap();
        if n==0 {return Err(Error::LaunchRecord);}
        record::write_checkpoint(&self.root.join("trust.json"),&header[..n as usize],&body)''')
    s=body(s,"    pub(crate) fn quarantine_path(",'''
        let mut path=[0;36];
        let n=delivery_k::store::del_quarantine_name(entry,&mut path).unwrap();
        self.root.join(std::str::from_utf8(&path[..n as usize]).unwrap())''')
    write("store",s+"\n"+(here/"blob_rows.rs").read_text())
