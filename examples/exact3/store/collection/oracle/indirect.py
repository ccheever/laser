"""Additional pinned-test pass to observe calls made inside the K module.

The normal suite uses the compiler's untouched archive. For this separate
control only, compile a copy of emitted C with fail-on-entry probes. This
reaches internal calls that never pass through the Rust bindings.
"""
import os
from pathlib import Path
import re
import subprocess

INTERNAL = """
ca_validate_schema col_checkpoint_read col_cover_read col_covers col_credit
col_find_cut col_jobs_cover col_nearer col_notice_actions col_notice_end
col_offer col_paged_head col_primary_valid col_probe_chunk col_probe_edit
col_probe_first col_probe_id col_probe_parse col_projection col_rank
col_reloaded col_shape_whole col_space_finish col_space_job col_space_take
col_stamp col_ticket_filter
""".split()


def instrument(native, run):
    emitted = (native/'col.c').read_text()
    for i, name in enumerate(INTERNAL):
        pattern = rf'^uint32_t laser_{name}\([^\n]*\) \{{'
        emitted, n = re.subn(pattern, lambda m: m[0] +
            f'\n    if (audit_entry({i})) return LASER_TRAP_CONTRACT;', emitted, flags=re.M)
        assert n == 1, name
    (native/'observed.c').write_text('extern int audit_entry(unsigned int);\n'+emitted)
    run('cc','-std=c11','-O2','-fPIC','-c','observed.c','-o','observed.o',cwd=native)
    (native/'libobserved.a').unlink(missing_ok=True)
    run('ar','rcs','libobserved.a','observed.o',cwd=native)


def verify(root, run):
    s = root.parent
    instrument(s/'native', run)
    base = root/'store/col-boundary'
    build, lib = base/'build.rs', base/'lib.rs'
    original, binding = build.read_text(), lib.read_text()
    hook = '''
#[no_mangle]
pub extern "C" fn audit_entry(i: u32) -> i32 {
    use std::sync::OnceLock;
    const NAMES: &[&str] = &[NAMES_HERE];
    static SKIP: [OnceLock<bool>; NAMES.len()] = [const {OnceLock::new()}; NAMES.len()];
    i32::from(*SKIP[i as usize].get_or_init(|| record(NAMES[i as usize])))
}
'''.replace('NAMES_HERE', ','.join('"inner_'+name+'"' for name in INTERNAL))
    hits = {}
    try:
        build.write_text(original.replace('libcol.a','libobserved.a').replace('static=col"','static=observed"'))
        lib.write_text(binding+hook)
        for folder, package, flags in [
                ('collection','exact-collection',['--tests']),
                ('file-host','exact-store-file-host',['--features','profile-reads','--test','collection_probe'])]:
            log = 'inner-'+folder+'.log'
            run('cargo','test','--offline','--locked','-p',package,*flags,cwd=root,log=log)
            binary = None
            for line in (s/log).read_text().splitlines():
                match = re.match(r' +Running .*?\((.*)\)$',line)
                if match:
                    binary = root/match[1]
                if line.startswith('K_CALL\tinner_'):
                    _, name, case = line.split('\t')
                    assert binary and case and case!='main', line
                    hits.setdefault(name[6:],[]).append((binary,root/'store'/folder,case))
        report = {}
        for name, cases in sorted(hits.items()):
            for binary, cwd, case in sorted(cases,key=lambda c: (len(c[2]),c[2])):
                proc = subprocess.run([binary,'--exact',case],cwd=cwd,
                    env=dict(os.environ,COL_SKIP='inner_'+name),text=True,stdout=subprocess.PIPE,
                    stderr=subprocess.STDOUT,timeout=180)
                if proc.returncode and 'skipped K inner_'+name+'\n' in proc.stdout:
                    (s/('inner-'+name+'.log')).write_text(proc.stdout)
                    report[name] = case
                    break
        print('Internal K calls rejected by pinned tests:',len(report),
              'unverified:',sorted(set(INTERNAL)-report.keys()),flush=True)
        assert set(report)==set(INTERNAL)
        return report
    finally:
        build.write_text(original)
        lib.write_text(binding)
