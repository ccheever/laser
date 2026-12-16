"""Instrument only the scratch ABI. A marker follows each checked FFI return."""
from collections import defaultdict
from pathlib import Path
import os
import re
import subprocess
import sys


def instrument(src):
    for file in ['adapter.rs','options.rs','queries.rs']:
        path=src/file
        path.write_text(re.sub(r'note\("\w+"\);','',path.read_text()))
    path=src/'mac.rs'
    path.write_text(instrument_abi(path.read_text()))
    with (src/'adapter.rs').open('a') as f:
        f.write('''
fn discarded(name:&str)->bool{
    static DISCARD:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if DISCARD.get_or_init(||std::env::var("MAC_K_DISCARD").unwrap_or_default())!=name {return false}
    note(&format!("discarded_{name}"));
    true
}
fn skipped(name:&str)->bool{
    static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if SKIP.get_or_init(||std::env::var("MAC_K_SKIP").unwrap_or_default())!=name {return false}
    note(&format!("skipped_{name}"));
    true
}
''')


def exercised(work,tree,env,log):
    """Repeat one passing case with one wrapper returning the default.
    Reject missing checked returns even if another path computed the answer.
    Keep assertion failures distinct from failures of the call requirement.
    """
    runners={}
    for line in log.read_text(errors='replace').splitlines():
        if m:=re.match(r'\s*Running .+ \((.*)\)$',line):
            binary=m[1]
        if m:=re.match(r'^test ([\w:]+) \.\.\. ok$',line):
            runners[m[1]]=binary
    by_op=defaultdict(set)
    hits=work/'k-calls.tsv'
    if not hits.exists():return {'missing':['no ABI observations']}
    for line in hits.read_text().splitlines():
        case,op=line.split('\t')
        if case in runners:by_op[op].add(case)
    probes=(work/'probe-results.txt').read_text().split()
    answer={}
    for op,cases in sorted(by_op.items()):
        # Prefer local fixture and unit tests over Swift subprocess exercises.
        def cost(name):
            return ('hostless-' in runners[name],'swift' in name,len(name),name)
        for name in sorted(cases,key=cost)[:3]:
            folder=work/'faults'/op/name
            folder.mkdir(parents=True,exist_ok=True)
            args=[runners[name],'--exact',name]
            result=subprocess.run(args,cwd=tree/'host/macos',env=dict(env,MAC_K_DIR=str(folder),MAC_K_SKIP=op),
                                  stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (folder/'output').write_bytes(result.stdout)
            markers=folder/'k-calls.tsv'
            if not markers.exists():continue
            records=markers.read_text().splitlines()
            if f'{name}\tskipped_{op}' not in records:continue
            assert f'{name}\t{op}' not in records
            failed=result.returncode!=0 and b'test result: FAILED' in result.stdout
            answer[op]=dict(case=name,caught_by='libtest' if failed else 'completion requirement')
            if failed:break
        if op in answer and answer[op]['caught_by']!='libtest':
            probe=op in probes or probe_case(work,op)
            if probe:answer[op]=dict(case='answers',caught_by='supplemental Rust assertion',
                                     stock_case=answer[op]['case'])
    missing=sorted(set(by_op)-set(answer) |
                   {op for op,entry in answer.items() if entry['caught_by']=='completion requirement'})
    # A skipped marker alone is insufficient. Requiring the first successful run's ABI entries makes a subsequent
    # uninstrumented fallback fail even if it produces matching Rust bytes.
    missing+=missing_returns(by_op,sys.platform)
    # Separate libtest witnesses for the two users of this ABI. The launch
    # case never traverses the Swift cache and vice versa.
    sites={}
    for site,case in [
        ('sources','seeded_launch_requires_declared_local_sources_and_preserves_order'),
        ('cache','llp_1258_002_dev_host_hardening_and_release_dsym_contracts_hold'),
    ]:
        if case in runners or site=='sources' or sys.platform=='darwin':
            sites[site]=case
            if case not in by_op['mac_launch_order']:
                missing.append(site+' did not call mac_launch_order')
    # A caller that invokes K only for the trace and substitutes its own
    # answer ignores a poisoned return. Run the same witness after the real
    # checked call, including every mutable loan in the returned payload.
    discarded=[]
    for op,entry in answer.items():
        if entry['caught_by']=='supplemental Rust assertion':
            caught=probe_case(work,op,discard=True)
        else:
            name=entry['case']
            folder=work/'discard'/op
            folder.mkdir(parents=True,exist_ok=True)
            result=subprocess.run([runners[name],'--exact',name],cwd=tree/'host/macos',
                env=dict(env,MAC_K_DIR=str(folder),MAC_K_DISCARD=op),
                stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (folder/'output').write_bytes(result.stdout)
            marks=(folder/'k-calls.tsv').read_text().splitlines()
            caught=(result.returncode!=0 and b'test result: FAILED' in result.stdout
                    and f'{name}\t{op}' in marks and f'{name}\tdiscarded_{op}' in marks)
        if caught:discarded.append(op)
        else:missing.append('discarded '+op)
    return dict(entries=answer,missing=missing,order_sites=sites,supplemental_assertions=probes,discarded_returns=sorted(discarded))


def missing_returns(observed,platform):
    required=set(Path('oracle/required-returns.txt').read_text().split())
    if platform=='darwin':
        required.update(Path('oracle/darwin-returns.txt').read_text().split())
    return sorted(required-set(observed))


def instrument_abi(source, order_only=False):
    def wrap(m):
        name=m['name']
        if order_only:
            if name!='mac_launch_order': return m[0]
            challenge='\n    let (left,right)=if std::env::var_os("MAC_REVERSE_ORDER").is_some(){(right,left)}else{(left,right)};'
            return m['header']+challenge+m['body']+'\n    crate::adapter::note("mac_launch_order");'+m['result']
        clear=''.join(arg+'.fill(Default::default());' for arg in re.findall(r'(\w+): &mut \[',m['header']))
        poison=f'\n    if crate::adapter::discarded("{name}") {{{clear}return Ok(Default::default());}}'
        return (m['header']+f'\n    if crate::adapter::skipped("{name}") {{return Ok(Default::default());}}'
                +m['body']+f'\n    crate::adapter::note("{name}");'+poison+m['result'])
    data,n=re.subn(r'(?P<header>^pub fn (?P<name>mac_\w+|at_selection_literal_string|cp_bytecode)\([^\n]*\{)'
                   r'(?P<body>.*?LaserError::from_status\(st\)\?;)(?P<result>\n    Ok\([^\n]+\)\n\})',
                   wrap,source,flags=re.M|re.S)
    assert n==len(re.findall(r'^pub fn (?:mac_\w+|at_selection_literal_string|cp_bytecode)\(',data,re.M))
    return data


def build_probe(work, rust, args, run):
    """Link private stock functions alongside the same fault-injected ABI."""
    src=rust/'host/macos/src'
    for name in ['probe.rs','order_check.rs','adapter/artifact.rs','adapter/features.rs','adapter/order.rs','adapter/work.rs']:
        (work/Path(name).name).write_bytes((Path('oracle')/name).read_bytes())
    (work/'probe_abi.rs').write_text(instrument_abi((work/'abi/mac.rs').read_text()))
    refs=[]
    for file,names in [('select','plan_uses_prop plan_uses_segments plan_uses_window_links uses_shared_editor plan_uses_form_controls plan_uses_menu_placement'),
                       ('build','compiler_work_dir'),('package','run_disk_image accepted'),('admit','check_clipboard')]:
        text=(src/(file+'.rs')).read_text()
        for name in names.split():
            start=text.index('fn '+name+'(')
            refs.append(text[start:text.index('\n}',start)+2])
    select_text=(src/'select.rs').read_text()
    arm=select_text[select_text.index('    let piece = match captured'):select_text.index('    let catalogue = scene_catalogue')]
    refs.append("fn stock_archive_piece(captured:Option<exact_apple_tool::build::CapturedInputs>, scroll:bool, hover:bool, pointer:bool, field_keys:bool, dialog_commands:bool, transport:bool)->&'static str {"+arm+'piece}')
    piece='selected.archive_plan.piece == "inputs"'
    assert piece in (src/'links.rs').read_text()
    refs.append('fn stock_piece(selected:&select::SelectedPlan)->bool{'+piece+'}')
    (work/'probe_stock.rs').write_text('\n'.join(refs))
    os.environ['PROBE_MACOS']=str(src.parent)
    run(*['probe.rs' if a=='harvest.rs' else 'probe' if a=='harvest' else a for a in args],'--test')
    report=run('./probe','--exact','artifact_options','--nocapture')
    assert 'test result: ok. 1 passed' in report
    count,=re.findall(r'macOS preflight cases (\d+)',report)
    (work/'preflight_count').write_text(count)
    baseline=run('./probe','--exact','answers')
    assert 'test answers ... ok' in baseline
    ops=Path('oracle/probe-returns.txt').read_text().split()
    for op in ops:
        assert probe_case(work,op),op
    (work/'probe-results.txt').write_text(' '.join(ops))
    print('Supplemental Rust assertions refused',len(ops),'individual ABI bypasses',flush=True)


def probe_case(work,op,discard=False):
    result=subprocess.run(['./probe','--exact','answers'],cwd=work,
                          env=dict(os.environ,**{("MAC_K_DISCARD" if discard else "MAC_K_SKIP"):op}),stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT,timeout=60)
    (work/(('discard-' if discard else 'probe-')+op+'.log')).write_bytes(result.stdout)
    return (result.returncode!=0 and b'test result: FAILED' in result.stdout
            and ('bypassed '+op+'\n').encode() in result.stdout
            and b'assertion ' in result.stdout)
