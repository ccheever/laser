from pathlib import Path
import json,os,shutil,subprocess

def harvest(w):
    s=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/dev_host.rs').read_text()
    body=s[s.index('struct PackSpec'):s.index('fn emit_pack(')]
    body+='''fn make(spec:PackSpec)->Result<HostPackManifest>{
        let commit="0123456789abcdefabcdef0123456789abcdef00".to_owned();
        let host_bytes=5u64;
        let executable_sha256=sha256_hex(b"Hello");
'''
    for start,stop in [('let bundle_rel','let bundle_dst'),('let ledger_rel','fs::write('),('let manifest =','let manifest_path')]:
        i=s.index(start)
        body+=s[i:s.index(stop,i)]
    (w/'template.rs').write_text(body+'Ok(manifest)\n}\n')
    (w/'detect.rs').write_text(s[s.index('fn detect_sdk_metadata('):s.index('fn validate_commit(')])
    shutil.copy('oracle/pack.rs',w)
    subprocess.run(compile_cmd('pack'),cwd=w,check=True)
    return subprocess.check_output([w/'pack'],cwd=w,text=True)

def compile_cmd(name):
    debug=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
    libs=list((debug/'build').glob('*/*/out/*.rlib'))+list((debug/'deps').glob('*.rlib'))
    cmd=['rustc','--edition=2021','-Awarnings',name+'.rs','-o',name]
    for d in sorted(set(lib.parent for lib in libs)|set((debug/'build').glob('*/*/out'))):
        cmd+=['-Ldependency='+str(d)]
    for name in ['exact_plan','exact_apple_stamp','serde_json']:
        lib=max((lib for lib in libs if lib.name.startswith('lib'+name+'-')),key=lambda lib:lib.stat().st_mtime)
        cmd+=['--extern',name+'='+str(lib)]
    return cmd

def cases(lit):
    s=Path('oracle/pack.jsons').read_text()
    result=''
    for sim in ['true','false']:
        _,end=json.JSONDecoder().raw_decode(s)
        expected=s[:end].encode()
        s=s[end:].lstrip()
        result+=f'''
pub fn test_manifest_{sim}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,{end}]=fixed_new()
	var scratch: FixedArray[u8,128]=fixed_new()
	let size=at_prebuilt_manifest(sim: {sim},commit: b"0123456789ABCDEFabcdef0123456789abcdef00",executable: b"Hello",version: b" 26.2\\n",build: b" 23C5\\n",xcode: b"Xcode 26.2\\nBuild version 17C52\\n",edit scratch: scratch.as_mut_slice(),edit dst: dst.as_mut_slice())
	return size=={end} and dst.as_slice().eq_at(0,{lit(expected)})
'''
    assert not s
    return result

def words(lit):
    result=''
    for sim in (True,False):
        directory='apple/dev-sim/' if sim else 'apple/dev-device/'
        words=[directory+'Hello.app',directory+'ledger.json','apple/manifest.json','Hello.app','link.map','Hello',
               '_CodeSignature','hello.plan','hello.sites','hello.selections','vectors.bin',
               'iphonesimulator' if sim else 'iphoneos','xcrun','--sdk','--show-sdk-version','--show-sdk-build-version',
               'xcodebuild','-version','dev-device bundle has no parent directory']
        result+=f'\npub fn test_pack_words_{sim}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,64]=fixed_new()\n'
        for j,s in enumerate(words):
            call=f'at_prebuilt_pack_word(sim: {str(sim).lower()},index: {j},edit dst: dst.as_mut_slice()'
            result+=f'\tif {call}.take_mut({len(s)-1}))!=-{len(s)}: return false\n'
            result+=f'\tif {call})!={len(s)} or not dst.as_slice().eq_at(0,{lit(s.encode())}): return false\n'
        result+=f'\treturn at_prebuilt_pack_word(sim: {str(sim).lower()},index: 19,edit dst: dst.as_mut_slice())==0\n'
    return result

def trace(w):
    shutil.copy('oracle/pack_trace.rs',w)
    shutil.copy('oracle/adapter/dev_host.rs',w/'linked.rs')
    shutil.copy(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/dev_host.rs',w/'original.rs')
    cmd=compile_cmd('pack_trace')+['-L.','-lstatic=prebuilt']
    subprocess.run(cmd,cwd=w,check=True)
    d=w/'pack-fixture'
    d.mkdir(exist_ok=True)
    n=int(subprocess.check_output([w/'pack_trace'],cwd=d))
    assert n==24
    return n

def ledger(w):
    s=(Path(os.environ['RUST_TREE'])/'apple/tool/src/ledger.rs').read_text()
    i=s.index('fn group(')
    text=('use std::{collections::BTreeMap,path::Path};\ntype Result<T>=std::result::Result<T,String>;\n'
          +s[s.index('pub type Ledger'):s.index('const RESOURCE:')]
          +s[s.index('pub fn rust_crate'):s.index('\n}',i)+2])
    (w/'link.rs').write_text(text)
    shutil.copy('oracle/ledger.rs',w)
    subprocess.run(compile_cmd('ledger'),cwd=w,check=True)
    return subprocess.check_output([w/'ledger'],cwd=w,text=True)

def ledgers(lit):
    result=''
    for i,line in enumerate(Path('oracle/ledger.tsv').read_text().splitlines()):
        n,raw,expected=line.split('\t')
        frame=bytes.fromhex(expected)
        call=f'at_prebuilt_ledger(data: {lit(bytes.fromhex(raw))},total: {n},edit dst: dst.as_mut_slice()'
        result+=f'''
pub fn test_ledger_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,{len(frame)}]=fixed_new()
	dst[0]=11
	if {call}.take_mut({len(frame)-1}))!=-{len(frame)} or dst[0]!=11: return false
	if {call})!={len(frame)}: return false
	return dst.as_slice().eq_at(0,{lit(frame)})
'''
    return result
