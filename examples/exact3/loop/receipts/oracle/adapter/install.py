from pathlib import Path
import re, shutil

def replace(s, name, body):
    marker, = re.finditer(r"^( *)(?:pub\(crate\) )?fn "+name+r"\b",s,re.M)
    start=s.index("{",marker.end())+1
    end=s.index("\n"+marker[1]+"}",start)
    return s[:start]+"\n"+body+s[end:]

def install(dst,work):
    src=dst/"loop/src"
    lib=src/"lib.rs"
    lib.write_text(lib.read_text().replace("mod receipt;",'#[path="port.rs"] mod receipt;'))
    build=dst/"loop/build.rs"
    build.write_text(build.read_text().replace("fn main() {",'''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("LO_PORT_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=receipts");'''))
    shutil.copy(work/"abi/receipts.rs",src/"bindings.rs")
    s=(src/"receipt.rs").read_text().replace('pub(crate) mod history;', '#[path="receipt/history.rs"] pub(crate) mod history;')
    for name, body in {
        "component":"port_component(value)",
        "key":"Ok(port_key(command,tools,unit.budget_ms.unwrap(),&self.input_parts(units,unit,prose)?))",
        "inputs_changed":'port_match("",self,previous.into_iter().map(|k| ("",k))) & 48 != 0',
        "differences":'''let mask=port_match("",self,std::iter::once(("",previous)));
        ["gate version","command","tools","budget","inputs"].into_iter().enumerate()
          .filter_map(|(i,s)| (mask & (1<<i)!=0).then_some(s)).collect()''',
        "rerun":"port_rerun(prior, unit, integrated, tools)",
        "changed_tools":"port_tools(prior,current)",
        "qualification_path":"port_path(cache,revision)",
        "partial":"ffi::lo_receipts_partial(path.as_bytes()).unwrap()",
        "cargo_packages":"port_cargo(command)",
        "changed_readers":"port_controls(self,units)",
        "declares_timing_input":'''let mut text=Text::default();
        let words=text.words(unit.paths.iter().map(String::as_str));
        ffi::lo_receipts_reads(path.as_bytes(),2,words.len() as u32,&words,&text.0).unwrap()==1''',
    }.items():
        s=replace(s,name,body)
    start=s.index('let reads = if file_unit')
    end=s.index('if !reads', start)
    s=s[:start]+'''let reads=port_reads(unit,path,&declared,units.owner(path).is_some_and(|o| packages.contains(o)),
        common.contains(path),self.ignored.contains(path),true);
        '''+s[end:]
    start=s.index('let explicit = self.receipt_paths')
    end=s.index('\n    }',start)
    s=s[:start]+'''port_reads(unit,path,&self.receipt_paths(unit).collect::<Vec<_>>(),
        self.owner(path).is_some_and(|o| packages.contains(o)),false,false,false).then(String::new)'''+s[end:]
    catalog = Path("../units/oracle/report_data.rs").read_text().replace("fn lo_report_catalog", "pub(crate) fn lo_report_catalog")
    with (src/"units.rs").open("a") as f:
        f.write("\npub(crate) mod lo_catalog { use super::Units;\n"+catalog+"\n}\n")
    catalog = "use crate::units::lo_catalog::lo_report_catalog;"
    port=Path("oracle/adapter/receipt.rs").read_text()
    (src/"port.rs").write_text(s+"\n"+catalog+"\n"+port)
