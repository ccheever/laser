"""Build the scratch overlay. Keep Cargo inputs outside these three modules intact."""
from pathlib import Path
import re, os

here=Path(__file__).resolve().parent
src=here.parent.parent
core=Path("workspace/engine/core/src")

def cut(path, delimiter):
    text=(core/path).read_text()
    assert text.count(delimiter)==1
    return text.split(delimiter)[0]

def attach(name, contents):
    (core/name).write_text(contents)

attach("vm/action.rs",cut("vm/action.rs","impl<A, E, T> ActionFault")+ (here/"action.rs").read_text())
attach("window2d.rs",cut("window2d.rs","impl Window2DDelta").replace("{collections::BTreeMap, vec::Vec}","vec::Vec") + (here/"window.rs").read_text())

# Marshal only public counters. The generated bridge keeps ABI words in
# the Rust Cell between calls. K alone decodes, publishes and reads them.
prefix=cut("table_work.rs","/// The counters a session keeps")
fields=re.findall(r"pub (\w+): u64,",prefix)
assert len(fields)==21
decode=", ".join(f"{key}: data[{i}]" for i,key in enumerate(fields))
encode="\n".join(f"\tdst[{i}]=c.{key}" for i,key in enumerate(fields))
table=(here/"table.rs").read_text()
attach("table_work.rs",prefix+table.replace("/* DECODE */",decode).replace("/* ENCODE */",", ".join("c."+k for k in fields)))
glue=(here/"table.lsrk").read_text().replace("// DECODE",decode).replace("\t// ENCODE",encode)
# Record-returning internal views are replaced with scalar ABI projections.
win=(src/"lead/window_storage.lsrk").read_text()
win=re.sub(r"\tfn (?:visible_rows|visible_cols|changes)\([^\n]*\n(?:\t\t[^\n]*\n)+","",win)
joined="".join((src/(p+".lsrk")).read_text() for p in ["types","vendor/base/text","lead/action_bits","lead/action","lead/table_work","lead/window2d"])
Path("bridge.lsrk").write_text(joined+glue+win+(here/"window.lsrk").read_text())
bits=re.search(r"CORE_ONE_NAN: u64=(\w+)",joined)[1]
Path("core_k.rs").write_text(f'#![no_std]\npub const CORE_ONE_NAN:u64={bits};\ninclude!("bridge/bridge.rs");\n')
