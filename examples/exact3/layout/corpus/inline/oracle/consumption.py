"""Prove the inline value-returning adapters consume the K result.

Only the scratch binding tags successful K replies. A probe must see that
tag. A second invocation calls K and then returns the original Rust body,
which must fail precisely the same probe. No original test is rewritten.
"""
import json
import re
from check import COMMANDS, OUT, RUST, run
from overlay import PRODUCERS


def entries():
    for index, (module, function) in enumerate(PRODUCERS):
        args = 'Direction::Rtl' if function=='mixed' else ''
        yield module, function, str(index), f'{function}({args})[0].0.starts_with("~")'
    yield 'inline', 'span', 'span', 'span("a").text=="~"'
    yield 'inline', 'harness', 'harness', 'harness()==CORPORA[0]'
    yield 'inline', 'control_digest', 'digest', 'control_digest("inline-pieces",&Node::default())=="~".repeat(32)'
    yield 'paragraph_edges', 'digest', 'digest', 'digest(&Node::default())=="~".repeat(32)'


def body(source, fn):
    start = re.search(r'^(?:pub\(super\) )?fn '+fn+r'\(', source, re.M).end()
    start = source.index('{', start)+1
    return start, source.index('\n}',start)


def tagged_binding():
    source = (OUT/'inline.rs').read_text()
    changes = {
        'lc_inline_case': ('index==0 && out_ret>0 && tag==group.to_string()',
                           'let end=dst[1] as usize; dst[3..end].fill(126);'),
        'lc_controls_inline_span': ('out_ret==8 && tag=="span"', 'dst[7]=126;'),
        'lc_controls_inline_harness': ('tag=="harness"', 'out_ret=0;'),
        'lc_inline_digest_inputs': ('out_ret && tag=="digest"', 'dst[..32].fill(126);'),
    }
    for name,(condition,action) in changes.items():
        pos = source.index('    Ok(out_ret)',source.index('pub fn '+name+'('))
        mark = ('    let tag=std::env::var("LC_REPLY_TAG").unwrap_or_default();\n'
                f'    if {condition} {{ {action} }}\n')
        source = source[:pos]+mark+source[pos:]
    return source


def verify(env):
    first = len(COMMANDS)
    tree = OUT/'integrated'
    src = tree/'layout/corpus/src'
    original = RUST/'layout/corpus/src/controls'
    main = src/'main.rs'
    saved = {main:main.read_bytes()}
    trials = {}
    binding = OUT/'probe_inline.rs'
    try:
        binding.write_text(tagged_binding())
        assert saved[main].count(b'"/inline.rs"')==1
        main.write_bytes(saved[main].replace(b'"/inline.rs"',b'"/probe_inline.rs"'))
        for module, fn, tag, expression in entries():
            file = src/'controls'/(module+'.rs')
            saved.setdefault(file,file.read_bytes())
            source = file.read_text()
            stock = (original/file.name).read_text()
            a,b = body(source,fn)
            c,d = body(stock,fn)
            # Keep the original production call even in the bypass. The only
            # difference is which answer leaves this function.
            text = ('\n    let answer=(|| {' + source[a:b] + '\n    })();\n'
                    '    if std::env::var_os("LC_RETURN_STOCK").is_some() {'
                    + stock[c:d]+'\n    } else { answer }')
            test = f'lc_accept_reply_{fn}'
            source = source[:a]+text+source[b:]
            source += f'\n#[test]\nfn {test}() {{ assert!({expression}, "ignored K reply"); }}\n'
            file.write_text(source)
            trials[f'controls::{module}::{test}'] = tag
        log = run('cargo','test','--offline','--locked','--no-run','--message-format=json',
                  '-p','exact-layout-corpus','--bin','exact-layout-corpus',cwd=tree,env=env)
        messages = (json.loads(line) for line in log.splitlines() if line.startswith(b'{'))
        binaries = [x['executable'] for x in messages
                    if x.get('executable') and x['profile']['test'] and x['target']['name']=='exact-layout-corpus']
        binary, = binaries
        refused = []
        for name, tag in trials.items():
            inputs = {**env, 'LC_REPLY_TAG':tag}
            cmd = [binary, '--exact', name, '--test-threads=1']
            good = run(*cmd,cwd=tree,env=inputs)
            assert b'1 passed; 0 failed' in good,name
            bad = run(*cmd,cwd=tree,env={**inputs,'LC_RETURN_STOCK':'1'},failure=True)
            assert b'0 passed; 1 failed' in bad and b'ignored K reply' in bad,(name,bad[-900:])
            refused.append(name)
        print('Refused',len(refused),'of',len(trials),'inline Rust substitutions',flush=True)
        return dict(entries=len(trials), refused=refused, tags=trials,
                    bypass='LC_RETURN_STOCK=1', commands=COMMANDS[first:])
    finally:
        for file,data in saved.items():
            file.write_bytes(data)
        binding.unlink(missing_ok=True)
