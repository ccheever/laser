"""Keep the ABI declarations and the original test module verbatim."""
from pathlib import Path
import os, shutil
here=Path(__file__).parent
p=Path('cli/op/src/lib.rs')
src=p.read_text()
tests=src[src.index('#[cfg(test)]'):]
for name,end in [('Request','/// A command to run next'),('Outcome',"/// What the command's findings"),
                 ('Verdict','/// What ran'),('Envelope','#[cfg(test)]')]:
    src=src[:src.index('impl '+name+' {')]+src[src.index(end):]
src=src[:-len(tests)].replace(', Serialize)]',')]').replace(', Default)]',')]')
src=src.replace('#[serde(rename_all = "kebab-case")]','').replace('#[serde(skip)]','').replace('Action, Applicability, Class, Diagnostic, Severity', 'Action, Applicability, Diagnostic').replace('use serde::Serialize;', 'use serde::Serialize;\n#[cfg(test)] use exact_diag::{Class, Severity};')
v=(here.parent/'vectors.rs').read_text()
pack=v[v.index('fn pack('):v.index('fn sample(')].replace('[2, p]', '[2, display(p)]').replace('&r.cwd','display(&r.cwd)')
(Path(os.environ["K_ABI"])/"adapter.rs").write_text(pack+(here/'lib.rs').read_text())
p.write_text(src+'include!(concat!(env!("K_ABI"), "/adapter.rs"));\n'+tests)
manifest=p.parents[1]/'Cargo.toml'
manifest.write_text(manifest.read_text().replace('serde_json = "1"','serde_json = { version="1", features=["raw_value"] }'))
shutil.copy(here/'k_op.rs','cli/governs/tests')
