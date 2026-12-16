"""Seed only the disposable adapter. Each original CLI test must notice."""
import os
import re
import subprocess
from pathlib import Path

CASES = {
    'leaves': 'library_rules::a_librarys_knobs_are_never_literals',
    'reads': 'anatomy::variants_are_read_by_classes_and_rows',
    'slot_attrs': 'anatomy_slot::the_ir_records_the_slot_chain',
    'viewport': 'library_rules::a_library_package_never_reads_the_host',
}


def instrument(lower):
    for name, path in [('leaves','anatomy.rs'), ('reads','anatomy.rs'),
                       ('slot_attrs','anatomy/slot.rs'), ('viewport','anatomy/platform.rs')]:
        file = lower/path
        text = file.read_text()
        call = 'cl_ffi::cl_anatomy_'+name+'('
        assert text.count(call) == 1
        start = text.index(call)
        end = text.index('.unwrap()',start)+len('.unwrap()')
        body = '''{
            let seed = std::env::var("ANATOMY_SEED").unwrap_or_default();
            if seed == "skip_NAME" {
                eprintln!("seeded skip_NAME");
                0u32
            } else {
                let answer = CALL;
                if seed == "replace_NAME" {
                    eprintln!("seeded replace_NAME");
                    0u32
                } else {
                    answer
                }
            }
        }'''.replace('NAME',name).replace('CALL',text[start:end])
        file.write_text(text[:start]+body+text[end:])


def verify(run):
    import sys
    refused = []
    for name,case in CASES.items():
        for op in ('skip','replace'):
            seed = op+'_'+name
            run(sys.executable,'-B',Path(__file__),seed,case,log=seed+'.log')
            refused.append(seed)
    return refused


def challenge(seed, case):
    result = subprocess.run(['./cli_anatomy','--exact',case,'--nocapture'],
                            env=dict(os.environ, ANATOMY_SEED=seed),
                            text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    print(result.stdout)
    if not (result.returncode == 101 and 'seeded '+seed in result.stdout
            and 'test result: FAILED. 0 passed; 1 failed;' in result.stdout
            and re.search(r'panicked at .*'+case.split('::')[0]+r'\.rs:\d+',result.stdout)):
        raise SystemExit('adapter seed did not reach the expected test assertion '+seed)


if __name__ == '__main__':
    import sys
    challenge(*sys.argv[1:])
