def replace_body(s,name,body):
    i=s.index("{",s.index("fn "+name+"("))+1
    depth=1
    j=i
    while depth:
        depth+=(s[j]=="{")-(s[j]=="}")
        j+=1
    return s[:i]+body+s[j-1:]

def adapter():
    a=Path("oracle/adapter")
    # Isolate generated FFI from the two crates that forbid unsafe code.
    api=workspace/"port-api"
    api.mkdir()
    (api/"Cargo.toml").write_text('[package]\nname="port-api"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="lib.rs"\n')
    shutil.copyfile(abi/"port.rs",api/"lib.rs")
    shutil.copyfile(a/"build.rs",api/"build.rs")
    device=workspace/"device"
    with (device/"Cargo.toml").open("a") as f:
        f.write('\n[dependencies]\nport-api={path="../port-api"}\n')
    lock=workspace/"Cargo.lock"
    anchor='name = "exact-gpu-device"\nversion = "0.1.0"'
    lock.write_text(lock.read_text().replace(anchor,anchor+'\ndependencies = ["port-api"]')+'\n[[package]]\nname = "port-api"\nversion = "0.1.0"\n')
    d=device/"src"
    lib=d/"lib.rs"
    lib.write_text(lib.read_text()+'\npub mod flat;\npub use port_api::ffi as port_api;\n'.replace("pub use port_api::","pub use ::port_api::"))
    path=d/"wire.rs"
    marker="impl crate::wire::Wire for $name {"
    p,q,r=path.read_text().split(marker)
    variants=(a/"variants.in").read_text().replace('$(Self::$variant','$($(#[cfg(not(target_arch = $target))])? Self::$variant').replace('$($tag=>','$($(#[cfg(not(target_arch = $target))])? $tag=>')
    path.write_text(p+(a/"record.in").read_text()+marker+q+variants+marker+r)
    flat=(a/"flat.rs").read_text().split('pub fn schema(')[0].replace('use gd_api::ffi as k;', 'use crate::port_api as k;')
    flat=flat.replace('k::gd_encode(&mut w, &mut out, mode, false)','if cfg!(target_arch="wasm32"){k::wb_poll(&mut w, &mut out)}else{k::gd_encode(&mut w, &mut out, mode, false)}').replace('k::gd_decode(&mut w, b, mode, false)','k::wb_replies(&mut w, b)')
    flat=flat.replace('pub fn examples()', '#[cfg(not(target_arch="wasm32"))]\npub fn examples()')
    labels=re.findall('b"([^"]+)"',Path('vendor/device/wire.lsrk').read_text())
    labels+=re.findall(r'const gd_(\w+)_\w+: u32=',Path('vendor/device/schema.lsrk').read_text())
    (d/"flat.rs").write_text(flat+'\nconst LABELS:&[&str]=&'+json.dumps(sorted(set(labels)))+';\n')
    path=d/"replies.rs"
    body=replace_body(path.read_text(),"reply_examples","crate::flat::examples()")
    body=replace_body(body,"encode_replies","let mut v=vec![];crate::flat::encode(&replies.to_vec(),&mut v,2);v")
    path.write_text(replace_body(body,"decode_replies","crate::flat::decode(bytes,2)"))
    shutil.copyfile(a/"browser.rs",crate/"src/browser.rs")

def integrate():
    global section
    section=report["integration"]={}
    expected=oracle_text()
    adapter()
    test="tests/reply_codec.rs"
    assert (crate/test).read_bytes()==(rust/"gpu/web"/test).read_bytes()
    os.environ["GPU_WEB_RECORD"]=str(job)
    result=run("cargo","test",*cargo)
    assert "replies_roundtrip_and_refuse_corruption ... ok" in result
    section["own_tests"]=sum(map(int,re.findall(r"test result: ok\. (\d+) passed",result)))
    hexstr=(job/"reply-cases.hex.txt").read_text()
    assert hexstr==(rust/"gpu/web/tests/reply-cases.hex.txt").read_text().strip()
    section["damage_cases"]=len(hexstr)
    assert example("vectors")==expected
    section["host_double_tests"]=expected.count("pub fn test_request_")+expected.count("pub fn test_submit_")
    module=link_wasm()
    section["wasm_exports"]=json.loads(run("node","oracle/exports.js",module))
    path=workspace/"device/src/replies.rs"
    path.write_text(replace_body(path.read_text(),"decode_replies","Ok(vec![])"))
    failure=run("cargo","test",*cargo,"--test","reply_codec",reject=True)
    assert "replies_roundtrip_and_refuse_corruption ... FAILED" in failure
    section["skip_refused"]=True
