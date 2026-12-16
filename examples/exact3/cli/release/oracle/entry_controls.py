"""Check every adapter call independently on the actual Rust comparison drivers.

The normal links and Cargo tests always use clean bindings. A second link
selects one binding at runtime and either skips it or discards its result
after the call. The public comparison must distinguish both variants.
"""
import os
from pathlib import Path
import re
import subprocess
import tempfile
import stock_controls
import presentations
import shutil

DRIVERS = {
    'kverify': 'verify', 'kupdate': 'update', 'kwhy': 'why',
    'setup_cases': 'setup', 'build_cases': 'build', 'kprobes': 'build_probes',
    'ios_cases': 'ios', 'mac_cases': 'macos', 'android_cases': 'android',
    'host_cases': 'host_pack', 'sign_cases': 'sign', 'step_cases': 'step',
    'push_cases': 'push', 'symbol_cases': 'symbols', 'migration_cases': 'migrate',
    'stderr_cases': 'stderr', 'presentation_cases': 'presentation',
}

# For calls that mutate state, perturb the observed record as well as
# the return value. No alternate call may request more space forever.
FAULT = {
    'xcli_receipt_field': 'return Ok(99);',
    'xcli_provider_commit': 'return Ok(false);',
    'xcli_migration_open': 'walk[0]=0; return Ok(false);',
    'xcli_files_begin': 'return Ok(XcliMigrationFiles{count:0,used:1});',
    'xcli_files_select': 'return Ok(Default::default());',
    'xcli_files_push': 'files.count=0; return Ok(true);',
    'xcli_step_finish': 'state.field=8; return Ok(8);',
    'xcli_android_begin': 'return Ok(Default::default());',
    'xcli_android_reply': 's.step=99; return Ok(true);',
    'xcli_android_stderr': 'return Ok(0);',
    'xcli_archive_advance': 'return Ok(false);',
    'xcli_session_next': 'return Ok(false);',
    'xcli_session_step': 'rows.committed=0; return Ok(0);',
    'xcli_replay': 'return Ok(0);',
    'xcli_why': 'return Ok(0);',
    'xcli_web_measure': 'return Ok(2);',
}


def entries(oracle):
    result={}
    for path in sorted((oracle/'adapter').glob('*.rs')):
        for fn in re.findall(r'\bk::(xcli_\w+)\(',path.read_text()):
            owner='stderr' if fn=='xcli_android_stderr' else path.stem
            assert result.setdefault(fn,owner)==owner
    for fn in re.findall(r'\bk::(xcli_\w+)\(',presentations.projection(oracle)):
        assert fn not in result
        result[fn]='presentation'
    assert set(result.values()) == set(DRIVERS.values())
    return result


def instrument(src, names):
    for fn in names:
        begin=src.index('pub fn '+fn+'(')
        brace=src.index('{',begin)
        end=src.index('\n}',brace)
        before=src[begin:brace]
        body=src[brace+1:end]
        assert body.count('Ok(out_ret)')==1, fn
        alt=FAULT.get(fn,'return Ok(0);' if 'Result<u32,' in before else 'return Ok(-2);')
        # Read the mode only in this private control binary.
        test=f'if std::env::var("XCLI_PROBE").as_deref()==Ok("{fn}")'
        hook='eprintln!("XCLI_PROBE hit"); '+alt
        pre=test+' && std::env::var_os("XCLI_SKIP").is_some(){'+hook+'}'
        before_alt,after_alt=stock_controls.alternate(fn,test)
        pre+=before_alt
        post=after_alt+test+' && std::env::var_os("XCLI_ALT").is_none() { std::hint::black_box(&out_ret); '+hook+'}'
        src=src[:brace+1]+pre+body.replace('Ok(out_ret)',post+' Ok(out_ret)')+src[end:]
    return src


def enable(run,oracle,w):
    selected=entries(oracle)
    binding=w/'test_bindings.rs'
    binding.write_text(instrument((w/'abi/manual.rs').read_text(),selected))
    results=run.report['entry_controls']={}
    link=run.link

    def compile_probe(source,binary,*args,**kw):
        link(source,binary,*args,**kw)
        if binary=='stockverify':
            (w/'stock_replay.rs').write_bytes((w/'verify.rs').read_bytes())
        if binary=='stockprobes':
            original=source.read_text().split('mod k{include!(env!("XCLI_BINDINGS"));}')[1].split('mod tests;')[0]
            (w/'stock_probes.rs').write_text(original.replace('fn has_macos_sdk','pub fn has_macos_sdk').replace('fn publish_web','pub fn publish_web'))
        if binary not in DRIVERS:
            return
        name='probe_'+binary
        separate=binary in ('ios_cases','mac_cases','kupdate')
        if not separate:
            source=stock_controls.driver(binary,source,w)
        else:
            separate_path=w/('control_'+binary+'.rs')
            separate_path.write_text(source.read_text()+'\n'+stock_controls.CONTROL)
            source=separate_path
        previous=os.environ['XCLI_BINDINGS']
        try:
            os.environ['XCLI_BINDINGS']=str(binding)
            link(source,name,*args,**kw)
        finally:
            os.environ['XCLI_BINDINGS']=previous

        def trial(fn='',skip=False,stock=False,alt=False):
            env=dict(os.environ,XCLI_PROBE=fn)
            env.pop('XCLI_SKIP',None)
            env.pop('XCLI_STOCK',None)
            env.pop('XCLI_ALT',None)
            if stock or alt:
                env['XCLI_ALT']='1'
            if stock:
                env['XCLI_STOCK']='1'
            if skip:
                env['XCLI_SKIP']='1'
            with tempfile.TemporaryDirectory(dir=w) as tmp:
                if binary=='presentation_cases':
                    shutil.copytree(w/'fixtures',Path(tmp)/'fixtures')
                result=subprocess.run([w/name],cwd=tmp,env=env,capture_output=True,timeout=60)
            if fn:
                assert b'XCLI_PROBE hit' in result.stderr, (fn,result.stderr[-200:])
            else:
                assert not result.returncode, (binary,result.stderr[-300:])
            return result

        reference=trial()
        for fn,owner in selected.items():
            if owner!=DRIVERS[binary]:
                continue
            row=results[fn]={'driver':binary}
            for mode in ('skip','replace'):
                result=trial(fn,mode=='skip')
                assert result.returncode!=0 or result.stdout!=reference.stdout, (mode,fn)
                row[mode]='rejected' if result.returncode else 'changed output'
            if not separate:
                changed=trial(fn,alt=True)
                bypass=trial(fn,stock=True)
                assert not bypass.returncode,(fn,bypass.stderr[-550:])
                assert b'XCLI_STOCK used' in bypass.stderr,fn
                # Inline drivers assert public outcomes internally. Their
                # printed K-only intermediate steps can legitimately differ.
                if binary in ('kverify','kwhy','kprobes','sign_cases','stderr_cases'):
                    assert bypass.stdout==reference.stdout,fn
                assert changed.returncode or binary in ('kverify','kwhy') and changed.stdout!=reference.stdout,fn
                row['stock_returns']=bypass.stderr.count(b'XCLI_STOCK used')
                row['bypass_refused']=True
        print('Checked adapter',binary,len(results),flush=True)
    run.link=compile_probe


def finish(run,oracle):
    records=run.report['entry_controls']
    assert set(records)==set(entries(oracle))
    for fn,row in records.items():
        assert row['skip'] and row['replace']
        if fn in run.report['adapter_controls']:
            row['bypass_refused']=run.report['adapter_controls'][fn]['bypass_refused']
        assert row['bypass_refused'],fn
