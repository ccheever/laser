"""Seed skipped calls in a scratch binding. No production source edits."""
import os
from pathlib import Path
import re
import resource
import subprocess

def instrument(abi,work):
    path=work/'probed.rs'
    def add(match):
        head,name,ty=match.groups()
        # End enumerations on absent rows. Never turn an iterator into a loop.
        val='u32::MAX' if name in ('cl_vocab_build_image_hint','cl_vocab_build_field',
                'cl_vocab_style_hosts','cl_vocab_build_default') else 'Default::default()'
        return head+f'''
    if std::env::var("VOCAB_SKIP").as_deref()==Ok("{name}") {{
        eprintln!("skipped {name}");
        return Ok({val});
    }}
'''
    path.write_text(re.sub(r'^(pub fn ((?:cl_dataset_|cl_vocab_|cl_part_colors_|cl_editor_grammar_|cl_style_hosts_|motion_dsl_capacity)\w*)\(.*? -> Result<(\w+), LaserError> \{)',add,abi.read_text(),flags=re.M))
    return path

def skipped(command,expected,names):
    # Each executable is isolated. A fresh process also resets Rust's OnceLock.
    def no_core():
        resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    missed=[]
    for name in sorted(names):
        r=subprocess.run(command,env=dict(os.environ,VOCAB_SKIP=name),stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE,preexec_fn=no_core,timeout=180)
        if f'skipped {name}\n'.encode() not in r.stderr or (r.returncode==0 and r.stdout==expected):
            missed.append((name,'not reached' if b'skipped ' not in r.stderr else 'equivalent output'))
    if missed:
        raise AssertionError(f'unobserved bypasses {missed}')
    print('detected bypasses',len(names),flush=True)
    return sorted(names)

def build_bypasses(work,tree,abi):
    src=Path('oracle/adapter/generate.rs')
    exe=work/'probed_generator'
    subprocess.run(['rustc','--edition=2021',src,'-L',work,'-l','static=vocabulary','-o',exe],
                   env=dict(os.environ,VOCAB_ABI=str(abi)),check=True)
    command=[exe,tree/'contract/lower/src/tags.rs']
    expected=(work/'vocab.rs').read_bytes()
    assert subprocess.check_output(command)==expected
    return skipped(command,expected,set(re.findall(r'k::(cl_vocab_\w+)',src.read_text())))
