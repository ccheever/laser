"""Splice only at private Rust item boundaries in a disposable source copy."""
from pathlib import Path
import os
import shutil

here=Path(__file__).resolve().parent


def code(name):
    return (here/(name+".rs")).read_text()


def replace(s,start,end,value):
    lo=s.index(start)
    hi=s.index(end,lo+len(start))
    return s[:lo]+value+"\n"+s[hi:]


def selection(s):
    s=s.replace("selection::{Absence, PresentedNode","selection::{PresentedNode")
    s=replace(s,"fn unavailable(","pub(super) fn ask_selection",code("select"))
    s=replace(s,"fn target_query(request:","pub fn select(","")
    s=replace(s,"        if let Some(expected) = &self.selected","    pub fn engine_read",'''
        match k::ses_inspect_read(self.selected.is_some(),property.is_some(),false).unwrap() {
            0=>Record::Inspect(self.address.clone()),
            1=>Record::StyleTrace{test_id:self.address.clone(),property:property.unwrap().into()},
            2=>Record::Selected{expected:self.selected.clone().unwrap(),property:property.map(str::to_owned)},
            _=>unreachable!(),
        }
    }
''')
    s=replace(s,'    if let Some(target) = &r.target','    match ask_selection(r, client, Query::Current)', '''
    match k::ses_inspect_subject(r.target.is_some(), r.host.unwrap_or_default().as_bytes()).unwrap() {
        0=>return Ok(Subject::named(target(r))),
        1=>return Err(explained(ids::SESSION_NO_TARGET,inspect_string(|dst|k::ses_inspect_present_error(0,dst)))),
        2=>(),
        _=>unreachable!()
    }''')
    s=replace(s,'        self.file\n','    pub fn check_source','''
        if k::ses_inspect_snapshot(self.file.is_some(),self.selected.is_some()).unwrap() {
            return snapshot(app,self.file.as_ref().unwrap(),&self.selected.as_ref().unwrap().source_revision).map(Some);
        }
        Ok(None)
    }
''')
    s=replace(s,'        match selected {','    })\n}', '''
        let tag=match &selected {Selection::Mounted(_)=>0, Selection::Absent{..}=>1, Selection::Stale(_)=>2};
        match k::ses_inspect_answer(0,tag).unwrap() {
            0=>Ok(answer(client,selected)),
            1=> {
                let Selection::Absent{reason}=selected else { unreachable!() };
                Err(explained(ids::SESSION_NO_TARGET, inspect_string(|dst|k::ses_inspect_absent(reason as u32,0,name.as_bytes(),dst))))
            }
            _=>Err(explained(ids::SESSION_REFUSED,describe(&selected)))
        }
''')
    s=replace(s,'            format!(\n                "{}; give a target','        )),', """
            inspect_string(|dst| k::ses_inspect_absent(reason as u32,2,b"",dst)),
""")
    s=replace(s,'        let expected = self','        ask(', """
        let expected = match k::ses_inspect_read(self.selected.is_some(),property.is_some(),true).unwrap() {
            2 => self.selected.clone().unwrap(),
            _ => return Err(internal("expected a selected node")),
        };
""")
    s=replace(s,"            let expected = selected", "            Ok(Subject {",code("present"))
    s=replace(s,"    let text = format!", "    Outcome::new(", """
    let value=describe(&selection);
    let text=inspect_string(|dst|k::ses_inspect_line_text(value.as_bytes(),dst));
""")
    s=s.replace("Query::Deselect)?", "match k::ses_deselect().unwrap() { 1=>Query::Deselect, _=>unreachable!() })?")
    return s


def lookup(s):
    s=s.replace('let text = serde_json::to_string_pretty(&nodes).expect("nodes serialize");',
        'let wire=serde_json::to_vec(&nodes).expect("nodes serialize"); let text=inspect_string(|dst|k::ses_inspect_pretty(&wire,false,dst));')

    s=replace(s,"fn ios(","pub(super) fn site",'''
#[path="located.rs"]
mod located;
fn ios(host:Option<&str>)->bool {
    k::ses_inspect_family(host.unwrap_or_default().as_bytes()).unwrap()==1
}
''')
    s=replace(s,"let mut parts = subject.address","let nodes =",'''
        let p=k::ses_provenance(subject.address.as_bytes()).unwrap();
        let parsed=(p.kind==2).then(||(p.col,p.line,&subject.address[..p.file as usize]));
        ''')
    s=replace(s,"fn position(","fn web_lookup(",code("position"))
    s=replace(s,"let [line, col, end_line","let result = json!",'''
        let data=located::project(&nodes);
        let text=inspect_string(|dst|k::ses_inspect_located(file.as_bytes(),position[0],position[1],position[2],position[3],&data,dst));
        ''')
    s=s.replace('text.trim_end().to_string() + "\\n"','text')
    s=replace(s,') -> Result<contract::DevelopmentTable','fn mapped(',code("development"))
    s=replace(s,'let table = development(r, None', '.into_iter().map(|(id, at)|', 'development(r, None, None, file, line, col)?'.rstrip())
    s=s.replace('Some(&mut session))?;', 'Some(&mut session), &at.file, at.line, col)?;')
    s=s.replace('let declared = table.nodes_at(&at.file, at.line, col);','let declared = table;')
    s=replace(s,'    let changed = ||','    if verify {','''
    let changed=||failure(inspect_string(|dst|k::ses_inspect_failure(0,file.as_bytes(),dst)));''')
    s=replace(s,'    let table = contract::SourceMap::read_development_table','pub(super) fn inspection',code("declaration"))
    s=s.replace('!["text_color", "row_gap"].contains(&property)','!k::ses_inspect_binding(property.as_bytes()).unwrap()')
    s=s.replace('r.host.and_then(|host| host.split(\'#\').next()) == Some("web")',
                'k::ses_inspect_family(r.host.unwrap_or_default().as_bytes()).unwrap()==2')
    s=replace(s,"let located = match r.host {","                    let local = (|| {",'''
        let route=k::ses_inspect_route(r.host.unwrap_or_default().as_bytes(),r.host.is_some(),at.col.is_some()).unwrap();
        let located=match r.host {
            Some(_) if route==1=>web_lookup(r,client,at)?,
            Some(host)=>{
                let source_revision=if route==3 {
''')
    s=replace(s,'    let (file, site, revision) = match r.host {','            match on(client, host, Record::PublishedSite','''
    let route=k::ses_inspect_site(r.host.unwrap_or_default().as_bytes(),r.host.is_some(),r.target.is_some()).unwrap();
    let (file, site, revision) = match r.host {
        Some(host) if route==2=>{
''').replace('None if r.target.is_some() => {','None if route==0 => {')
    s=replace(s,'                format!("`{}` produced no node', '        }', """
                inspect_string(|dst| k::ses_inspect_failure(6,subject.label.as_bytes(),dst))));
""")
    s=replace(s,'            return Err(no(format!(', '        let route=k::ses_inspect_route', """
            return Err(no(inspect_string(|dst| k::ses_inspect_failure(4,subject.as_bytes(),dst))));
        };
        let absent = || no(inspect_string(|dst| k::ses_inspect_failure(5,subject.as_bytes(),dst)));
""")
    s=replace(s,'                        failure(format!(\n                            "token ', '                    })?;', """
                        failure(inspect_string(|dst| k::ses_inspect_failure(3,name.as_bytes(),dst)))
""")
    return s


def studio(s):
    s=s.replace('if request.verb == "studio declare"', 'if k::ses_inspect_start(request.verb.as_bytes()).unwrap()')
    s=replace(s, '                format!(', '            )),', """
                inspect_string(|dst|k::ses_inspect_pretty(&serde_json::to_vec(&said).expect("wire reply"),true,dst)),
""")
    s=replace(s, '                let id = match r.code', '                let fix =', """
                let name=inspect_string(|dst|k::ses_inspect_board_id(r.code as u32,dst));
                let id=*ids::ALL.iter().find(|id|id.name==name).unwrap();
""")
    s=replace(s, '            Ok(said) => Ok(Outcome::new(', '                json!', """
            Ok(said) => {
                let wire=serde_json::to_vec(&said).map_err(|e|internal(&e.to_string()))?;
                Ok(Outcome::new(
""").replace('&serde_json::to_vec(&said).expect("wire reply")','&wire').replace('            )),\n            Err(r)', '            ))},\n            Err(r)')

    s=replace(s,'        let op = match','        let said = ask','        let (op,bounds)=board(r)?;')
    return s.replace('format!("{checkpoint}\\n")','inspect_string(|dst|k::ses_inspect_checkpoint(checkpoint.as_bytes(),dst))')+code("studio")


def style(s):
    s=s.replace("use exact_style_api::{StyleOrigin, StyleRange, StyleTrace};","use exact_style_api::StyleTrace;")
    s=replace(s,"        exact_style::style_property(", "        let subject = if why", """
        let refusal=inspect_string(|dst|k::ses_inspect_property(property.as_bytes(),dst));
        if !refusal.is_empty(){return Err(explained(ids::SESSION_NO_TARGET,refusal));}
""")
    s=s.replace("    match host {", "    let route=k::ses_inspect_trace_route(host.is_some(),subject.selected.is_some()).unwrap();\n    match host {")
    s=s.replace("None if subject.selected.is_some()", "None if route==1")
    s=replace(s,"        let value = trace","        let text = text(", """
        let view=k::ses_inspect_trace_value(trace.is_empty(),why).unwrap();
        if view<0 { return Err(internal(&inspect_string(|dst|k::ses_inspect_trace_error(view,dst)))); }
        let value=trace[0].value.clone();
""").replace("let result = if why", "let result = if view==1")
    return replace(s,'fn range(','pub(super) fn read_trace',code("style").replace('mod trace;', '#[path="trace.rs"] mod trace;'))


def fixtures(tree,work):
    work.mkdir(exist_ok=True)
    for sub in ("session/src","session/tests","cli/tests/support","apps/forma-starter",
                "contract/cli/tests/fixtures/standard_modules","session/ios/tests/call-fixture"):
        shutil.copytree(tree/sub,work/sub,dirs_exist_ok=True)
    session=work/"session"
    src=session/"src"
    # The scratch helper in support uses a fixed absolute temporary directory.
    # Keep every test body in the four assigned files byte-identical.
    support=session/"tests/support/mod.rs"
    support.write_text(support.read_text().replace('PathBuf::from(format!("/tmp/exs-', 'std::env::temp_dir().join(format!("exs-'))
    # Unassigned fixture roots also use /tmp literally. Preserve test bodies
    # and assertions, redirect only those path prefixes inside the overlay.
    for fixture in (src/"state_tests.rs",session/"tests/leases.rs"):
        fixture.write_text(fixture.read_text().replace('"/tmp/', '"'+os.environ["TMPDIR"].rstrip("/")+'/'))
    for name in ["interfaces_cli","hosts_cli","build_why","build_why_standalone"]:
        rel="session/tests/"+name+".rs"
        assert (tree/rel).read_bytes()==(work/rel).read_bytes()
    return src


def prepare(tree,work,dest,run):
    src=fixtures(tree,work)
    for name,patch in (("cli/selection",selection),("lookup",lookup),("studio_cli",studio),("style",style)):
        f=src/(name+".rs")
        f.write_text(patch(f.read_text()))
    with (src/"cli.rs").open("a") as f: f.write("\n"+code("common"))
    for name in ("located","trace"):
        shutil.copyfile(here/(name+".rs"),src/(name+".rs"))
    (work/"lib.rs").write_text((dest/"inspect.rs").read_text()+'\n#[link(name="inspect",kind="static")] unsafe extern "C" {}\n')
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=inspect_k","lib.rs","-Lnative="+str(dest),cwd=work)
    os.environ.update(RUSTC_WRAPPER=str(here/"rustc.py"),INSPECT_OVERLAY=str(work),EXACT_SESSION_TEST_PREBUILT="1")
