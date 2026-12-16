from pathlib import Path

def body(s, signature, code):
    pos=s.index(signature)
    head=s.index('{\n',pos)
    depth=1
    i=head+1
    while depth:
        depth+=(s[i]=='{')-(s[i]=='}')
        i+=1
    return s[:head+1]+'\n'+code+'\n'+s[i-1:]

def put(s, old, new):
    assert s.count(old)==1, old
    return s.replace(old,new)

def overlay(src,out,lib):
    ffi='use crate::admission_abi::ffi as adm;\n'
    lib+='\nmod admission_counts;\n'+ffi
    lib=body(lib,'pub fn appkit_command','    adm::cp_appkit_command(name.as_bytes()).unwrap()')
    lib=body(lib,'fn word_property','    adm::cp_needs_property_words(b.kind == BindingKind::Prop,b.id.into(),cfg!(exact_native)).unwrap()')
    lib=body(lib,'pub fn sets_root_font','    used.keys().any(|k|adm::cp_sets_root_font(k.as_bytes()).unwrap())')
    lib=body(lib,'fn admits_pages','    adm::cp_inspect_selected(SELECT,self.property_mask,self.data.is_some_and(|link|link.paginated)).unwrap()')
    lib=body(lib,'fn target_lookup',Path('oracle/adapter/lookup.rs').read_text())
    lib=body(lib,'pub fn check_code',Path('oracle/adapter/code.rs').read_text())
    lib=body(lib,'fn admission_host',"""
        let id=adm::cp_admission_host(cfg!(exact_native),AdmissionHost::CURRENT as u32,
            self.native.map_or(u32::MAX,|unit|unit.host as u32)).unwrap();
        [AdmissionHost::Portable,AdmissionHost::UIKit,AdmissionHost::AppKit,AdmissionHost::AndroidCanvas][id as usize]
    """)
    lib=put(lib,'self.admit_on(AdmissionHost::AppKit, p, |_, _| {})',"""
        let id=adm::cp_admission_presenter(2,self.admission_host() as u32,0).unwrap();
        let host=[AdmissionHost::Portable,AdmissionHost::UIKit,AdmissionHost::AppKit,AdmissionHost::AndroidCanvas][id as usize];
        self.admit_on(host, p, |_, _| {})""")
    lib=body(lib,'pub fn admit_with_binding_sites',"""
        self.admit_with_sites(p, |row,key| {
            let (tag,x,y)=match row {
                AdmissionSite::Binding(id)=>(4,id.0,0),
                AdmissionSite::NodeBinding(node,id)=>(5,node.0,id.0),
                _=>(0,0,0)
            };
            let slot=adm::cp_admission_binding_site(tag,x,y).unwrap();
            if slot!=0 {site(exact_plan::BindingsId(slot as u32),key);}
        })
    """)
    lib=put(lib,"        inspect_selected::<DATA, SELECT>(", "        let verdict = inspect_selected::<DATA, SELECT>(")
    lib=put(lib,"            |_, _| {},\n        )\n    }", """            |_, _| {},
        );
        let loan = adm::cp_links_admit_linked(1,verdict.is_ok()).unwrap();
        match loan { 0 => Err(verdict.err().unwrap()), 1 => verdict, _ => unreachable!() }
    }""")
    (out/'lib.rs').write_text(lib)
    (out/'admission_counts.rs').write_bytes(Path('oracle/adapter/census.rs').read_bytes())
    s=(src/'admission_support.rs').read_text()
    s=body(s,'fn needs_data','    adm::cp_needs_data(plan.resources.len() as u32, plan.fetches.len() as u32).unwrap()')
    s=body(s,'fn uses_data','''    let data=|key:&[u8],pkg:&[u8]| adm::cp_uses_data(plan.resources.len() as u32,plan.fetches.len() as u32,key,pkg).unwrap();
    data(&[],&[]) || used.keys().any(|k|data(k.as_bytes(),&[])) ||
        plan.views.iter().any(|r|data(&[],plan.str(r.package).as_bytes()))''')
    s=body(s,'fn needs_failure_records','    used.keys().any(|k|adm::cp_needs_failure_records(k.as_bytes()).unwrap())')
    s=body(s,'fn boot_refused','''    use exact_core::{CoreFault, CoreVerdict, RefusalCause};
    let (layout, detail)=match e {
        CoreVerdict::Refused(RefusalCause::Fault(CoreFault::LayoutRefused(k))) => (true,k.key().to_owned()),
        e => (false,format!("{e:?}")),
    };
    let mut dst=vec![0;detail.len()+32];
    let len=adm::cp_admission_boot_refused(layout,detail.as_bytes(),&mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()''')
    s=body(s,'fn require_supported','''    let loan=adm::cp_require_supported(1,admission.missing.len().try_into().unwrap()).unwrap();
    if loan!=0 {return Ok(())}
    let mut reason=admission.require_supported().unwrap_err();
    for key in admission.missing.keys() {
        let mask=adm::cp_admission_advice(SELECT,0,key.as_bytes()).unwrap();
        if mask>>63!=0 {
            let mut bytes=[0;64];
            let n=adm::cp_admission_list_entry(&mut bytes).unwrap();
            reason.push_str(core::str::from_utf8(&bytes[..n as usize]).unwrap());
        }
    }
    if SELECT & LISTS != 0 {lists::repair::<SELECT>(&admission.missing,&mut reason);}
    Err(reason)''')
    (out/'admission_support.rs').write_text(s)
    s=(src/'inspection.rs').read_text()
    begin=s.index('    let mut mapped = |key, n|')
    end=s.index('        for row in &p.fetches',begin)
    s=s[:begin]+'''    let mut book=crate::admission_counts::Census::default();
    let mut mapped=|key,n| book.add(key,n);
    let gaps=adm::cp_admission_resource_gaps(DATA,links.data.is_some(),links.fetches.is_some(),
        p.resources.len() as u32,p.fetches.len() as u32).unwrap();
    if gaps&1!=0 {mapped("resources.unlinked".into(),1);}
    if gaps&2!=0 {mapped("fetches.unlinked".into(),1);}
    if DATA {
'''+s[end:]
    begin=s.index('    let mut opcodes = [0;')
    end=s.index('    for (op, n) in Opcode::ALL',begin)
    s=s[:begin]+Path('oracle/adapter/instructions.rs').read_text()+s[end:]
    s=put(s,'zip(opcodes)', 'zip(opcodes.map(|n|usize::try_from(n).unwrap()))')
    s=put(s,'zip(calls)', 'zip(calls.map(|n|usize::try_from(n).unwrap()))')
    begin=s.index('    let binding_gap = |')
    end=s.index('    let mut duplicate_layout',begin)
    s=s[:begin]+"""    let binding_gap=|paint:bool,closed:bool| {
        let id=adm::cp_admission_binding_gap(SELECT,links.product.is_some(),paint,
            styles.and_then(|s|s.paint?.bind).is_some(),styles.and_then(|s|s.bind).is_some(),closed).unwrap();
        ["style-binding.computed","paint.binding-unlinked","style.binding-unlinked","style.value-unlinked"][id as usize]
    };
"""+s[end:]
    begin=s.index('    if p.surface ==')
    end=s.index('    // Custom font',begin)
    s=s[:begin]+'''    if !adm::cp_admission_surface(p.surface.as_bytes(),links.style_column==Some(StyleColumn::Terminal)).unwrap() {
        mapped("surface.non-gui".into(),1);
    }
'''+s[end:]
    begin=s.index('        let kind = if timer.frame')
    end=s.index('        mapped(format!("completion.{kind}"), 1);',begin)
    s=s[:begin]+'''        let kind=["timers.frame","timers.change","timers.interval_ms"][adm::cp_admission_timer(timer.frame,timer.change).unwrap() as usize];
'''+s[end:]
    begin=s.index('        for segment in p.str')
    end=s.index('    let nodes =',begin)
    s=s[:begin]+'''        let counts=adm::cp_admission_segments(p.str(r.pattern).as_bytes()).unwrap();
        mapped("routes.pattern.parameter".into(),(counts>>32) as usize);
        mapped("routes.pattern.literal".into(),counts as u32 as usize);
    }
'''+s[end:]
    s=put(s,'    let mut a = Admission::default();','')
    begin=s.index('    for (key, &n) in &a.used {')
    end=s.index('    if let Some(check) = block_guard.filter',begin)
    providers=s.index('    if let Some((proof, _, bases)) = offsets',end)
    s=s[:begin]+"""    book.review(duplicate_layout, |key| links.supports::<DATA, SELECT>(key, &lookup, p.router.is_some(), controls()));
""" + s[end:providers].replace('a.count(', 'book.count(') + '    let mut a=book.admission();\n' + s[providers:]
    begin=s.index('    if DATA\n        && !p.fetches.is_empty()')
    end=s.index('            p.each_code',begin)
    s=s[:begin]+'''    if adm::cp_admission_failure_gap(DATA,p.fetches.len() as u32,needs_failure_records(&a.used),links.fetches.is_some(),links.fetches.is_some_and(|f|f.failure.is_some())).unwrap() {
        a.count("fetches.failure-unlinked".into(),1,false);
    }
    if SELECT & STATEFUL == 0 || links.product.is_some() {
        let op=adm::cp_admission_evaluator(SELECT,links.product.is_some(),needs_session(p,&a.used,links.opcodes),!a.missing.is_empty()).unwrap();
        if op==1 {a.count("evaluator.unlinked".into(),1,false);}
        else if op==2 {
'''+s[end:]
    (out/'inspection.rs').write_text(s)
