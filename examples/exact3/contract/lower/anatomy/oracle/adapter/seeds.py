"""Seed only the disposable adapter. Each original CLI test must notice."""
import os
import re
import subprocess
from pathlib import Path

PARTS = 'anatomy::a_component_with_parts_compiles_and_part_reaches_no_plan'
CASES = {
    'param_diagnostic': 'library_rules::a_librarys_names_are_its_api',
    'membership': 'library_rules::a_library_package_never_reads_the_host',
    'provided': 'library_rules::a_library_package_never_reads_the_host',
    'uses': 'library_rules::a_library_package_never_reads_the_host',
    'placement': 'anatomy_slot::the_slot_is_placed_once_unconditionally_never_forwarded',
    'elements': 'anatomy::a_class_brings_a_part_only_its_groups_rows',
    'label': 'library_rules::a_library_button_is_named_and_says_the_state_its_look_shows',
    'word': PARTS,
    'group': PARTS,
    'groups_for': PARTS,
    'control_rows': 'anatomy::a_native_controls_part_is_the_control_group_alone',
    'rows_of': 'anatomy::a_class_brings_a_part_only_its_groups_rows',
    'library_knob': 'library_rules::a_librarys_knobs_are_never_literals',
    'slot_reach': 'anatomy_slot::check_slots_touched_reaches_through_aliases',
    'leaves': 'library_rules::a_librarys_knobs_are_never_literals',
    'reads': 'anatomy::variants_are_read_by_classes_and_rows',
    'slot_hosts': 'anatomy_slot::slot_chains_check_base_overrides_svg_and_package_exports',
    'slot_attrs': 'anatomy_slot::the_ir_records_the_slot_chain',
    'viewport': 'library_rules::a_library_package_never_reads_the_host',
}


def instrument(lower):
    modules = {'provided':'platform', 'uses':'platform', 'placement':'slot', 'slot_reach':'slot', 'slot_attrs':'slot', 'slot_hosts':'slot', 'viewport':'platform',
               'library_knob':'library'}
    entries = [name for file in [lower/'anatomy.rs', *(lower/'anatomy').glob('*.rs')]
               for name in re.findall(r'cl_ffi::cl_anatomy_(\w+)\(', file.read_text())]
    assert sorted(entries)==sorted(CASES), entries
    for name in CASES:
        path = 'anatomy/'+modules[name]+'.rs' if name in modules else 'anatomy.rs'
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
        if name in ('placement','param_diagnostic'):
            body = body.replace('0u32','0u64')
        if name in ('word','control_rows','library_knob'):
            body = body.replace('0u32','false')
        file.write_text(text[:start]+'('+body+')'+text[end:])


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
