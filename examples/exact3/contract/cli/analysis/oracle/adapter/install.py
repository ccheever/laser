"""Overlay only the four modules in a private stock copy."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import re
from placement import apply

work = Path.cwd()
src = Path(os.environ['RUST_TREE'])/'contract/cli/src'
dest = work/'tree/contract/cli/src'
here = Path(__file__).resolve().parent
modules = sys.argv[1:]
skip_probes = '--skip-probes' in modules
if skip_probes:
    modules.remove('--skip-probes')
assert (work/'tree/.cli-scratch-copy').is_file()
assert dest.resolve()!=src.resolve()
link=[]
used=set()
exports=set()
for m in modules:
    link.append(f'#[path="abi/{m}.rs"] mod raw_{m};')
    link.append(f'pub mod {m} {{ use super::raw_{m}::ffi::LaserError;')
    for match in re.finditer(r'pub fn (cli_\w+)\((.*?)\) -> (Result<.*?>) \{',(work/f'abi/{m}.rs').read_text()):
        name,params,result=match.groups()
        exports.add(name)
        args=','.join(a.split(':')[0] for a in params.split(','))
        link.append(f'pub fn {name}({params}) -> {result} {{')
        # Corrupt only the selected return after a real K call. A caller
        # discarding the K result would still pass the selected Rust test.
        bad={'cli_entry_table':'-2','cli_entry_text':'-2','cli_hole_index':'-2',
             'cli_hole_find':'-2','cli_advice_ranks':'-2','cli_analysis_types':'2','cli_compile_loaded':'1','cli_analysis_envelope':'1',
             'cli_termination_extent':'false','cli_termination_summary':'false','cli_analysis_ordinary':'false',
             'cli_termination_warning':'0','cli_compile_file_warned':'0',
             'cli_check_termination':'0','cli_termination_gather':'0',
             'cli_analysis_views':'-1','cli_collection_error':'-1'}.get(name,'u32::MAX')
        if skip_probes:
            link.append(f'if std::env::var("CLI_ANALYSIS_SKIP").as_deref()==Ok("{name}") {{super::observe("skipped_{name}");return Ok({bad});}}')
        link.append(f'let value=super::raw_{m}::{name}({args});')
        link.append(f'super::observe("{name}");')
        link.append(f'if std::env::var("CLI_ANALYSIS_CORRUPT").as_deref()==Ok("{name}") {{return Ok({bad});}} value }}')
    link.append('}')
link.append((here/'observe.rs').read_text())
if skip_probes:
    link.append((here/'fallback.rs').read_text())
(work/'link.rs').write_text('\n'.join(link)+'\n')
subprocess.run(['rustc','--edition=2024','--crate-type=rlib','--crate-name=cli_k',
                '-O','link.rs','-Lnative=.',*['-lstatic='+m for m in modules]],check=True)
digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()


def insert(s, start, end, code):
    begin=s.index(start)
    return s[:begin]+code+'\n'+s[s.index(end,begin):]


def replace(s, before, after):
    assert s.count(before)==1,before
    return s.replace(before,after)


def lower(s):
    s=replace(s,'use super::*;', 'use super::*;\nuse cli_k::lowered as k;')
    if 'holes' in modules:
        s=insert(s,'type TypedHoles =', '#[derive(Default)]', (here/'holes.rs').read_text())
        s=insert(s,'                for (sp, info) in holes {','                res\n', '''
                out.publish(holes.into_iter().map(|(sp,info)| {
                    ((sp.source_id, sp.line, sp.col, sp.end_col),info)
                }));''')
    s=insert(s,'let boundary = if source_dir.starts_with', '    let source = sources::read_entry_source', '''
    let boundary=match k::cli_compile_publication_in(0,1,source_dir.starts_with(&root),
                                                     app.is_some(),written_inside,false).unwrap() {
        0=>&root,1=>&source_dir,_=>unreachable!()
    };''')
    s=replace(s,'sources.allow_event_streams = checking;', '''
        let mut policy=[0;4];
        let mode=if checking {2} else if matches!(tier,ComponentTier::Inline) {1} else {0};
        assert_eq!(k::cli_compile_path_warned_in(mode,!refused.errors.is_empty(),warned.is_some(),&mut policy).unwrap(),0);
        sources.allow_event_streams=policy[1]!=0;
        let checking=policy[2]!=0;
        let tier=if policy[0]==1 {ComponentTier::Inline} else {ComponentTier::Frames};''')
    s=replace(s,'if sources.manifest.is_none() {',
              'if k::cli_compile_loaded(sources.manifest.is_some(),false,false,false,false).unwrap()==21 {')
    s=replace(s,'if !sources.allow_event_streams && manifest.json.get("event_streams").is_some() {','''
    let next=k::cli_compile_loaded(true,manifest.json.get("event_streams").is_some(),
                     sources.allow_event_streams,!file.collections().is_empty(),port).unwrap();
    if next==1 {''')
    s=replace(s,'if !port && !file.collections().is_empty() {','if next==22 {')
    s=insert(s,'            match plan == *collection.plan() {','        account => account,','''
            let encoding=k::cli_analysis_envelope(false,plan!=*collection.plan(),&envelope,SERVED_PAGED_DIGEST).unwrap();
            match encoding {
                0=>LoweredPlan::Collection(collection,envelope),
                1|2=>enveloped(path,plan,&collection,envelope,encoding)?,
                _=>unreachable!(),
            }
        }''')
    s=replace(s,'    original: Vec<u8>,','    original: Vec<u8>, encoding: u32,')
    s=replace(s,'if original.get(4..12) == Some(&SERVED_PAGED_DIGEST.to_le_bytes()) {',
              'if encoding==2 {')
    s=insert(s,'let linked = sources','            let binds:', '''
        let locals=sources.views.values().collect::<Vec<_>>();
        let declared=views.iter().map(|v|u8::from(placed.contains(&v.tag))).collect::<Vec<_>>();
        let graph=locals.iter().map(|v|u8::from(placed.contains(&v.tag)) |
             (u8::from(sources.linked_locals.contains(&v.package))<<1)).collect::<Vec<_>>();
        let mut order=vec![0;declared.len()+graph.len()];
        let count=usize::try_from(k::cli_analysis_views(&declared,&graph,&mut order).unwrap()).unwrap();
        let rows=views.iter().chain(locals).collect::<Vec<_>>();
        for &index in &order[..count] {
            let v=rows[index as usize];''')
    s=insert(s,'let checked = if plan','            if let Err(e) = checked', '''
            let pages=plan.routes.iter().any(|r|plan.str(r.pages)==exact_plan::STATIC_PAGES);
            let checked=match k::cli_analysis_router(true,pages,checking).unwrap() {
                1=>exact_core_route::check_open_patterns(plan),
                2=>exact_core_route::canonical_url(plan,None).map(drop),
                0=>Ok(()),_=>unreachable!()
            };''')
    s=replace(s,'let checked = match reused {','''
    let decision=k::cli_analysis_types(verification,reused.is_some(),reused.is_some() && retained::verifying(),holes_out.is_some()).unwrap();
    let checked = match reused {''')
    s=replace(s,'if !retained::verifying() =>','if decision==0 =>')
    s=replace(s,'let fresh_result = if verification {','let fresh_result = if decision==1 {')
    s=replace(s,'} else if let Some(out) = holes_out {','} else if decision==2 { let out=holes_out.unwrap();')
    s=insert(s,'vnext::eval_asserts(&checked)?;', '            let cloned_file;', '''
            let step=|stage|k::cli_compile_file_lowered(stage,false,asset_root.is_some(),
                                        manifest.is_some(),port,finalize_account.is_some()).unwrap();
            let mut stage=step(0);
            let evaluated_pages=loop {
                match stage {
                    21=>vnext::eval_asserts(&checked)?,
                    22=>crate::assert_scenarios::eval_scenarios(&checked)?,
                    23=>break crate::route_pages::eval_route_pages(&checked)?,
                    _=>unreachable!(),
                }
                stage=step(stage);
            };
            let lower=step(stage);''')
    s=replace(s,'match (asset_root.zip(manifest), port, finalize_account) {',
              'match (lower,asset_root.zip(manifest), finalize_account) {')
    for a,b in [('(Some(assets), _, finalize)','(24,Some(assets), finalize)'),
                ('(None, true, Some(finalize))','(25,None,Some(finalize))'),
                ('(None, true, None)','(26,None,None)'),('(None, false, _)','(27,None,_)')]:
        s=replace(s,a+' =>',b+' =>')
    return replace(s,'            }\n            .map_err(|all| each(all, |e| e))',
                   '                _=>unreachable!(),\n            }\n            .map_err(|all| each(all, |e| e))')


for name in ['termination','collection','build_advice','lowered']:
    original=(src/(name+'.rs')).read_text()
    s=original
    if name=='termination':
        s=replace(s,'Site, Sites, LIST_STEP_LIMIT,','Site, Sites,')
        s=insert(s,'fn summarize(', 'fn warnings(', (here.parent/'columns.rs').read_text()+(here/'summary.rs').read_text())
    if name=='termination' and 'placement' in modules:
        s=apply(s,insert,replace)
    if name=='collection':
        s=s[:s.index('/// Compile `path`')]+(here/'collection.rs').read_text()
    if name=='build_advice':
        if not skip_probes:
            s=replace(s,'surface, warning_rank, CompileError','surface, CompileError')
        s=insert(s,'pub(crate) fn compile_in(', '/// Surface findings for a complete', (here/'advice.rs').read_text())
        s=insert(s,'/// Surface findings for a complete','fn surface_advice(', (here/'standalone.rs').read_text())
        s=insert(s,'/// Non-blocking advice for resource','fn clock_advice(', '')
    if name=='lowered':
        s=lower(s)
    used.update(re.findall(r'::(cli_\w+)\s*\(',s))
    if '#[cfg(test)]\nmod tests' in original:
        assert s.endswith(original[original.index('#[cfg(test)]\nmod tests'):])
    if skip_probes:
        from restore import restore
        s=restore(name,original,s)
        if name=='termination':
            s+='\n'+(here/'seeds.rs').read_text()
    (dest/(name+'.rs')).write_text(s+'\n// '+digest+'\n')

assert used<=exports,used-exports
(work/'entries.txt').write_text(''.join(entry+'\n' for entry in sorted(used)))
