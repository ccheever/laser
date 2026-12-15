"""Build the same private reader twice with and without adapter replacements."""
from pathlib import Path as P
import os,subprocess
import prepare

w=P(os.environ['CARGO_TARGET_DIR'])/'ibx-check'
abi=w/'replay-abi'
src=P(os.environ['RUST_TREE'])/'js/ibex/src/wire.rs'
s=src.read_text()
reader=s[s.index("struct PlanBytesReader"):s.index("    fn validate_conforms(")]
reader+=s[s.index("    fn finish(&self)"):s.index("    fn decode_to_js(")]+"}\n"
validate=s[s.index("pub(crate) fn validate_plan_list_bytes"):s.index("/// Validate canonical")]
entry="""
pub fn token(s:&[u8]) -> Result<u64,RuntimeFault> {
    Ok(PlanBytesReader(s).read_number()?.to_bits())
}
"""
prepare.src=w/'reader-bench'
prepare.src.mkdir(exist_ok=True)
p=prepare.src/'wire.rs'
p.write_text(reader)
prepare.replace_bodies('reader')
k=p.read_text()+P('oracle/adapter/read_helper.rs').read_text()
v=P("oracle/adapter/wire.rs").read_text().split('fn charge(')[0]
body='mod stock { use super::*;\n'+reader+validate+entry+'}\n'
body+='mod adapter { use super::*;\n'+k+'pub '+v+entry+'pub fn walk(bytes:&[u8])->Result<(),RuntimeFault>'+validate.split('RuntimeFault>',1)[1]+'}\n'
p.write_text(body)
os.environ.update(K_ABI=str(abi/'ibx.rs'),READERS=str(p))
exe=w/'bench_reader'
subprocess.run(['rustc','--edition=2024','-O','-Adead_code','oracle/bench_reader.rs','-L',abi,'-lstatic=ibx','-o',exe],check=True)
data=subprocess.check_output([exe],text=True)
print(data,end="")
(w/'paired-reader.txt').write_text(data)
