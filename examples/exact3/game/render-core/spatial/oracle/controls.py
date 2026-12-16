"""Independent faults for each boundary, including successful calls with a wrong answer."""
from collections import Counter
import os
from pathlib import Path
import re
import subprocess

# Only the diagnostic binding compiled by overlay.prepare uses this table.
# Always corrupt the result AFTER the call, preserving a successful status.
faults = {
    'rc_spatial_subscribers':'out_ret=0;',
    'rc_spatial_registered':'out_ret.index=u32::MAX;',
    'rc_spatial_batches':'out_ret.count=u32::MAX;',
    'rc_spatial_reassign':'out_ret=4;',
    'rc_spatial_match_page':'out_ret=0;',
    'rc_spatial_publish':'out_ret=0;',
    'rc_band_key':'out_ret=0;',
    'rc_box_union':'out_ret.hi_x=0x7fc00000;',
    'rc_box_valid':'out_ret=!out_ret;',
    'rc_cell_contains':'out_ret=!out_ret;',
    'rc_grid_key':'out_ret=0;',
    'rc_kept':'out_ret=u64::MAX;',
    'rc_morton':'out_ret=0;',
    'rc_outside':'out_ret=!out_ret;',
    'rc_pending':'out_ret=u32::MAX;',
    'rc_place_cell':'dst[0]=0; dst[1]=0; dst[15]=0x7fc00000;',
    'rc_planes':'dst.fill(0);',
    'rc_rebind':'out_ret=0;',
    'rc_spatial_sort':'out_ret=0;',
    'rc_width':'out_ret=!out_ret;',
    'rc_world_box':'out_ret.hi_x=0x7fc00000;',
    'rc_spatial_queue':'out_ret=0;',
    'rc_spatial_settle':'out_ret=0;',
    'rc_spatial_sync':'out_ret=7;',
    'rc_spatial_observe':'out_ret=0;',
    'rc_spatial_place':'out_ret=3;',
    'rc_spatial_entry':'out_ret.slot=u32::MAX;',
    'rc_spatial_bound':'out_ret.owner^=1;',
    'rc_spatial_named':'out_ret=!out_ret;',
    'rc_spatial_install':'out_ret=1;',
    'rc_spatial_keep':'out_ret=!out_ret;',
    'rc_spatial_view':'out_ret=!out_ret;',
    'rc_pose_admit':'out_ret=false;',
    'rc_spatial_mark':'out_ret=0;',
    'rc_spatial_compact':'out_ret=0;',
    'rc_spatial_filter':'out_ret=0;',
    'rc_spatial_plan':'out_ret=4;',
    'rc_spatial_touch':'out_ret=0;',
    'rc_spatial_refit':'out_ret=0;',
    'rc_span_step':'out_ret=0;',
    'rc_arrived':'out_ret=!out_ret;',
}


def entries(src):
    return {name for path in [src/'spatial.rs',*(src/'spatial').glob('*.rs')]
            for name in re.findall(r'\b(?:k|rc_native)::(rc_\w+)\(',path.read_text())}


def outcomes(log):
    return Counter((re.sub(r' \(line [0-9]+\)', '', n), status)
                   for n,status in re.findall(r'^test (.+) \.\.\. (ok|ignored|FAILED).*$',log,re.M))


def binaries(log):
    return {Path(p).name.split('-')[0]:p for p in re.findall(
        r'Running (?:unittests src/lib.rs|tests/suite.rs) \((.*)\)',log)
            if Path(p).name.startswith(('exact_game_render_core-', 'suite-'))}


def witnesses(run,work,log,stock_log,game,stock_game,names):
    stock=binaries(stock_log)
    calls={}
    for key,path in binaries(log).items():
        trace=run(path,'spatial','--show-output','--test-threads=1',
                  cwd=game/'render-core',mode='trace',label=Path(path).name+'.log')
        passed=set(re.findall(r'^test ([\w:]+) \.\.\. ok$',trace,re.M))
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace,re.M|re.S):
            if case not in passed: continue
            if case.startswith(('spatial_bound::','spatial_transition::')):
                assert 'ADAPTER:' in body and 'NOT RUN:' not in body,case
            for name in set(re.findall(r'ENTERED (rc_\w+)',body)) & names:
                calls.setdefault(name,[]).append(('ADAPTER:' in body,key,path,case))
    early={}
    replaced={}
    shadows={}
    assert names==calls.keys(),names-calls.keys()
    for name in sorted(calls):
        print('Control',name,flush=True)
        for _,key,path,case in sorted(calls[name]):
            args=['--exact',case,'--show-output','--test-threads=1']
            res=subprocess.run([path,*args],cwd=game/'render-core',text=True,stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,env=dict(os.environ,RC_CHECK_CALL='replace_'+name),timeout=300)
            (work/('replace-'+name+'.log')).write_text(res.stdout)
            if 'REPLACED '+name not in res.stdout or not res.returncode or 'test result: FAILED' not in res.stdout:
                continue
            skipped=run(path,*args,cwd=game/'render-core',mode=name,fail=True,label='skip-'+name+'.log')
            assert 'BYPASSED '+name in skipped and 'test result: FAILED' in skipped,name
            # Counterexample for a call whose result is thrown away. Keep
            # the actual successful ABI call and substitute the outcome of
            # the identical input in the unmodified stock test executable.
            shadow=run(stock[key],*args,cwd=stock_game/'render-core',mode='replace_'+name,
                       label='stock-'+name+'.log')
            assert 'test result: ok. 1 passed' in shadow and 'NOT RUN:' not in shadow,name
            assert 'test result: FAILED' not in shadow
            early[name]=replaced[name]=shadows[name]=case
            break
    assert names==early.keys()==replaced.keys()==shadows.keys(),sorted(names-early.keys())
    return early,replaced,shadows
