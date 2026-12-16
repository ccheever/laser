import os,subprocess
from pathlib import Path
def read(w):
    source=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/dev_host.rs").read_text()
    (w/'detect.rs').write_text(source[source.index('fn detect_sdk_metadata('):source.index('fn validate_commit(')])
    subprocess.run(['rustc','--edition=2021',Path('oracle/sdk.rs').resolve().parent/'sdk.rs','-o',w/'sdk'],check=True)
    rows=[]
    for case in ['','Build version a','Xcode 9','Xcode 16.3.1\nBuild version 16A242d\n','Xcode 14.2\nXcode invalid.2.4.5\nBuild version a\nBuild version b  \r\n',
                 'Xcode 0.+2\nBuild version ','Xcode 4294967296.01.100','Xcode 4294967295.4294967295','Xcode  \u30008\u3000\nBuild version  è ',
                 'Xcode .bad\nBuild VERSION bad']:
        raw=case.encode()
        value=subprocess.check_output([w/'sdk'],input=raw)
        rows.append(raw.hex()+'\t'+value.hex()+'\n')
    return ''.join(rows)
def cases(lit):
    body=''
    for i,row in enumerate(Path('oracle/sdk.tsv').read_text().splitlines()):
        raw,value=map(bytes.fromhex,row.split('\t'))
        body+=f"""
pub fn test_xcode_{i}() -> bool:
	facets no_gc, fuel
	var buf: FixedArray[u8,{len(value)}]=fixed_new()
	if at_prebuilt_xcode(data: {lit(raw)},edit dst: buf.as_mut_slice())!={len(value)}: return false
	return buf.as_slice().eq_at(0,{lit(value)})
"""
    return body
