"""Seed skipped calls in a scratch binding. No production source edits."""
import os
from pathlib import Path
import re
import resource
import subprocess

def instrument(abi,work):
    path=work/'probed.rs'
    def add(match):
        head,name,ty,body=match.groups()
        # End enumerations on absent rows. Never turn an iterator into a loop.
        val='u32::MAX' if name in ('cl_vocab_build_image_hint','cl_vocab_build_field',
                'cl_vocab_style_hosts','cl_vocab_build_default') else 'Default::default()'
        # Run the same differential twice. On the second pass execute
        # the real K call, then discard both return and edit effects.
        edits=re.findall(r'(\w+): &mut \[\w+\]',head)
        save=''.join(f'let saved_{a} = discard.then(|| {a}.to_vec());' for a in edits)
        restore=''.join(f'{a}.copy_from_slice(&saved_{a}.unwrap());' for a in edits)
        return head+f'''
    if std::env::var("VOCAB_SKIP").as_deref()==Ok("{name}") {{
        eprintln!("skipped {name}");
        return Ok({val});
    }}
    let discard=std::env::var("VOCAB_DISCARD").as_deref()==Ok("{name}");
    {save}
    {body}
    if discard {{
        {restore}
        eprintln!("discarded {name}");
        return Ok({val});
    }}
    Ok(out_ret)
}}
'''
    path.write_text(re.sub(r'^(pub fn ((?:cl_tags_|cl_hint_|cl_render_|base_find|cl_dataset_|cl_vocab_|cl_part_colors_|cl_editor_grammar_|cl_style_hosts_|motion_dsl_capacity)\w*)\(.*? -> Result<(\w+), LaserError> \{)([\s\S]*?)    Ok\(out_ret\)\n\}',add,abi.read_text(),flags=re.M))
    return path

def refused(command,expected,names,mode,marker):
    # Each executable is isolated. A fresh process also resets Rust's OnceLock.
    def no_core():
        resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    missed=[]
    for name in sorted(names):
        r=subprocess.run(command,env=dict(os.environ,**{mode:name}),stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE,preexec_fn=no_core,timeout=180)
        if f'{marker} {name}\n'.encode() not in r.stderr or (r.returncode==0 and r.stdout==expected):
            missed.append((name,'not reached' if marker.encode() not in r.stderr else 'equivalent output'))
    if missed:
        raise AssertionError(f'unobserved bypasses {missed}')
    print('detected bypasses',mode,len(names),flush=True)
    return sorted(names)

def skipped(command,expected,names):
    assert names
    refused(command,expected,names,'VOCAB_SKIP','skipped')
    return refused(command,expected,names,'VOCAB_DISCARD','discarded')

def build_bypasses(work,tree,abi):
    src=Path('oracle/adapter/generate.rs')
    exe=work/'probed_generator'
    subprocess.run(['rustc','--edition=2021',src,'-L',work,'-l','static=vocabulary','-o',exe],
                   env=dict(os.environ,VOCAB_ABI=str(abi)),check=True)
    command=[exe,tree/'contract/lower/src/tags.rs']
    expected=(work/'vocab.rs').read_bytes()
    assert subprocess.check_output(command)==expected
    return skipped(command,expected,set(re.findall(r'k::(cl_(?:vocab|render)_\w+)',src.read_text())))
