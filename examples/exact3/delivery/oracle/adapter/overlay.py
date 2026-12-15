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
    write("assets",read("assets").replace("if exact_trust::sha256_bytes(&bytes) != blob.sha256",
                      "if !delivery_k::transfer::del_hash_ok(&bytes,&blob.sha256).unwrap()"))
