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
    start=s.index("let mut links =")
    end=s.index("Ok(parts)",start)+len("Ok(parts)")
    s=s[:start]+"port_parts(self,&names,units,unit,&packages,&declared,common,prose)"+s[end:]
    s=s.replace("let mut parts = Vec::new();","")
    s=s.replace("control(p) || partial(p) || units.undeclared(p, prose)",
                "ffi::lo_receipts_classify(p.as_bytes(),units.undeclared(p,prose)).unwrap()==1")
    start=s.index("for entry in listing.split")
    end=s.index("\n        }",start)
    s=s[:start]+"port_listing(&mut inputs,root,side,&listing,deadline,work)?;"+s[end:]
    start=s.index("if !partial(path)")
    end=s.index("let text = work.capture",start)
    s=s[:start]+"""let action=ffi::lo_receipts_control(path.as_bytes(),oid.as_bytes(),self.tables.contains_key(oid)).unwrap();
        if action==0 {return Ok(());}
        """+s[end:]
    s=s.replace('if path == "Cargo.lock" {','if action==2 {',1)
    s=replace(s,"declaration_rows","port_declarations(unit,rows)")
    start=s.index("if unit.whole_tables ||")
    end=s.index("let packages = self.command_packages",start)
    s=s[:start]+"""let mode=ffi::lo_receipts_projection(path.as_bytes(),unit.whole_tables,unit.cargo_inputs,value.is_str()).unwrap();
            if mode==0 {return Some(value.to_string());}
            if mode==1 {return Some(value.as_str().unwrap().into());}
            """+s[end:]
    s=s.replace('if path == "Cargo.lock" {','if mode==2 {').replace('if path == "Cargo.toml" {','if mode==3 {').replace('if path == SETTINGS {','if mode==4 {')
    start=s.index('key != "simulator_limit"')
    end=s.index('\n                        });',start)
    s=s[:start]+'ffi::lo_receipts_setting(key.as_bytes()).unwrap()'+s[end:]
    start=s.index('let explicit = self.receipt_paths')
    end=s.index('\n    }',start)
    s=s[:start]+'''port_reads(unit,path,&self.receipt_paths(unit).collect::<Vec<_>>(),
        self.owner(path).is_some_and(|o| packages.contains(o)),false,false,false).then(String::new)'''+s[end:]
    from adapter.selection import select
    s=select(s,replace)
    from adapter.named import connect,fixture
    s=connect(src,s)
    catalog = Path("../units/oracle/report_data.rs").read_text().replace("fn lo_report_catalog", "pub(crate) fn lo_report_catalog")
    with (src/"units.rs").open("a") as f:
        f.write("\npub(crate) mod lo_catalog { use super::Units;\n"+catalog+"\n}\n")
    catalog = "use crate::units::lo_catalog::lo_report_catalog;"
    port=Path("oracle/adapter/receipt.rs").read_text()
    history=(src/"receipt/history.rs").read_text().split("impl History {")[0]
    (src/"port_history.rs").write_text(history+Path("oracle/adapter/history.rs").read_text()+"\n"+Path("oracle/adapter/history_tests.rs").read_text())
    s=s.replace('path="receipt/history.rs"','path="port_history.rs"')
    s=replace(s,"key_hash","port_key(command,tools,budget.parse().unwrap(),parts).hash")
    s=s.replace("use crate::under;","")
    contract=Path("oracle/contract.rs").read_text()
    shutil.copy("oracle/contract.json",src/"contract.json")
    shutil.copy("oracle/named.json",src/"named.json")
    probes=Path("oracle/adapter/probes.rs").read_text()+"\n"+fixture(src)
    (src/"port.rs").write_text("\n".join([s,catalog,port,Path("oracle/adapter/named.rs").read_text(),Path("oracle/adapter/parts.rs").read_text(),contract,probes]))
    # In scratch only, test both a missing call and a discarded answer.
    # For the three named-control entries also substitute a *valid* but
    # wrong answer after the call. Keep the length/status word intact.
    ffi=src/"bindings.rs"
    entries=[]
    wrong={
        "plan": "for a in actions { if *a==2 { *a=1; } }",
        "changed_readers": "if dst.len()>2+dst[0] as usize { dst[2+dst[0] as usize]^=1; }",
        "choose": "for q in decisions.chunks_exact_mut(units as usize+1) { q[0]^=1; }",
    }
    def seed(m):
        header,name,body=m.groups()
        entries.append(name)
        loans=re.findall(r"(\w+): &mut \[",header)
        clear=" ".join(f"{var}.fill(0);" for var in loans)
        skip=f'\n    if std::env::var("LO_RECEIPT_SKIP").as_deref()==Ok("{name}") {{return Ok(Default::default());}}'
        discard=f'    if std::env::var("LO_RECEIPT_DISCARD").as_deref()==Ok("{name}") {{{clear} return Ok(Default::default());}}\n'
        if name in wrong:
            discard+=f'    if std::env::var("LO_RECEIPT_WRONG").as_deref()==Ok("{name}") {{{wrong[name]}}}\n'
        return header+skip+body+discard+"    Ok(out_ret)"
    source=ffi.read_text()
    ffi.write_text(re.sub(r"^(pub fn lo_receipts_(\w+)\([^\n]+\{)(.*?\n)    Ok\(out_ret\)",seed,source,flags=re.M|re.S))
    assert len(entries)==source.count("pub fn lo_receipts_") and wrong.keys()<=set(entries)
    return entries
