"""Retain test inputs and assertions. Redirect only call sites to observers."""
from pathlib import Path
import os,re
R=Path(os.environ['R'])
D=Path(os.environ['S'])/'ref'
D.mkdir(exist_ok=True)
(D/"abi.rs").write_bytes(Path("oracle/adapter/abi.rs").read_bytes())
for f in ['Cargo.toml','Cargo.lock','harvest.rs','route.rs']:
 (D/f).write_bytes((Path('oracle')/f).read_bytes())
for name in ('strings','lists','expressions','record','format_locales','untrusted'):
 if name in ('strings','lists','expressions'):
  text=(R/'src'/f'{name}.rs').read_text().split('mod tests {',1)[1].rsplit('}',1)[0]
  text=text.replace('use super::*;', 'use super::'+name+'_observer::*;').replace('use super::rem_f64;', 'use super::rem_f64;')
 else:
  text=(R/'tests'/f'{name}.rs').read_text().replace('//!','//')
  text=text.replace('include_str!("format_locales.json")','include_str!("../../rust/engine/core-eval/tests/format_locales.json")')
  text=text.replace('use exact_core_eval::format::formatting;', 'use super::formatting;')
  text=text.replace('use exact_core_eval::{native_props, untyped};','use super::{native_props,untyped};')
  if name=='untrusted':
   text=text.replace("fn plan() -> Plan", "pub fn plan() -> Plan")
   text=text.replace('let case = format!', 'super::observe_wire(&p,&wire,0); let case = format!')
   text=text.replace('run(&lower(bytes).unwrap(), &p, &mut Snapshot)', '{ super::observe_wire(&p,bytes,0); run(&lower(bytes).unwrap(), &p, &mut Snapshot) }')
   text=text.replace('run(&lower(&bytes).unwrap(), &p, &mut Snapshot)', 'super::observe_wire(&p,&bytes,0); run(&lower(&bytes).unwrap(), &p, &mut Snapshot)')
   text=text.replace('let value = run(&steps,','super::observe_wire(&plan,plan.code(plan.derives[0].body),n); let value = run(&steps,')
   text=text.replace('#[cfg(debug_assertions)]','')
 tests=re.findall(r'#\[test\]\s*fn (\w+)',text)
 assert tests,name
 (D/f'{name}.rs').write_text(text.replace('#[test]','')+'\npub fn harvest(){\n'+''.join(f'{fn}();\n' for fn in tests)+'}\n')
# Private HTML helper is observed in the original file with visibility widened in scratch.
s=(R/'src/strings.rs').read_text().split('#[cfg(test)]')[0]
(D/'html.rs').write_text(s.replace('//!','//'))
