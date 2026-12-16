"""Compile the pinned web decisions. Only surrounding provider calls use fixtures."""
from pathlib import Path
import hashlib, json, os


def leaves(work):
    src=Path(os.environ['RUST_TREE'])/'web/src'
    head,native,static=[(src/(f+'.rs')).read_text() for f in ('head','native_route','static_pages')]
    def body(s,fn):
        start=s.index('fn '+fn+'(')
        return s[start:s.index('\n}',start)+2]
    def between(s,a,b):
        start=s.index(a)
        return s[start:s.index(b,start)]
    def group(name,parts):
        # Resolve crate-local providers against the oracle fixture module.
        rust='\n'.join(parts).replace('crate::','self::')
        path=work/(name+'.rs')
        path.write_text(rust)
        os.environ[name.upper()]=str(path)
        return hashlib.sha256(rust.encode()).hexdigest()
    hashes={}
    msg=between(static,'    let list = if dropped.len()', '    let fallback_target')
    formats=between(static,'        format!(\n            "Previously published static URL','    )\n    .into())')
    name=between(head,'format!("head/{}.html"', ';')
    hashes['head']=group('head_source',[
        body(head,'field'),body(head,'patch_end'),body(head,'enabled'),body(head,'query_independent'),
        between(head,'pub(crate) struct KnownUrls','/// Explicit cold entries'),
        body(head,'cold_documents'),body(head,'apply_statuses'),
        'fn filename(documents:Length)->String {'+name+'}',
        'fn remedy(first:&str,fallback_target:&str,dropped:Length,fix:bool)->String {'+msg+
        'let (msg,hint)=('+formats+'); if fix {hint} else {msg}}'])
    hashes['static']=group('static_source',[body(static,n) for n in (
        'has_static_pages','is_scalar_session','live_route_arms','project_node_markup','live_node_markup')])
    hashes['graph']=group('graph_source',[body(native,n) for n in (
        'persist_tainted_slots','expr_may_change_post_boot','post_boot_written_slots','active_timer_task','authored_name')])
    visible=between(native,'            let in_list = in_list','            pending.extend')
    handler=between(native,'            if handler.event == EventKind::Navigate {','        }\n        if let Some(href)')
    pending=between(native,'    for r in &plan.resources {\n        let active','    let (mut owners, mut targets)')
    affected=between(native,'                if let Some(slot) = crate::active::access','                {\n                    return Proof::Refused(Reason::Slot')
    navigate=between(native,'    let initial = plan\n        .slots','\n}\n\npub(crate) fn settle_reasons')
    hashes['probe']=group('probe_source',[
        body(native,'authored_name'),
        'fn visibility(plan:&Plan,runner:&Runner,node:&Node,list:Option<String>,in_list:bool)->u32 { for id in [0] {',
        visible,'return if in_list {2} else {1}; } 0 }',
        'fn handle(plan:&Plan,handler:&Handler,site:Id,node:&Node,owners:&mut BTreeSet<u32>)->Proof {let (map,app)=((),());',
        handler,'Proof::Static }',
        'fn pending(plan:&Plan,runner:&Runner)->Proof {',pending,'Proof::Static }',
        'fn affected(plan:&Plan,code:&[u32],persisted:&BTreeSet<u32>)->Option<u32> {',
        affected,'{ return Some(slot); } None }',
        'fn navigate(plan:&Plan,owners:BTreeSet<u32>,targets:BTreeSet<String>,initial_slots:Vec<Value>)->Proof {',navigate,'}'])
    reasons=between(native,'#[derive(Clone, Debug, PartialEq, Eq, Serialize)]','/// What region splitting')
    from adapter.install import reason_types
    hashes['reasons']=group('reason_source',[reasons])
    group('reason_installed',[reason_types(reasons)])
    hashes['settle']=group('settle_source',[
        between(native,'#[derive(Clone, Debug, PartialEq, Eq)]\npub(crate) enum Proof','#[derive(Clone, Debug, PartialEq, Eq, Serialize)]'),
        between(native,'#[derive(Default)]\npub(crate) struct SplitOutcome','fn candidate_route('),
        body(native,'settle_reasons')])
    (work/'oracle-sources.json').write_text(json.dumps(hashes,indent=2))
