"""Run the original fixture builders and assertions in an observational harness.
The independent integration step always compiles the untouched test files.
"""
import os, re
from pathlib import Path

def fixtures(rust,work):
    parts=[]
    counts={}
    for mod in ['stamp_tests','template_icons']:
        s=(rust/f'apple/stamp/tests/{mod}.rs').read_text().replace('//!','//')
        cases=re.findall(r'#\[test\]\nfn (\w+)\(\)',s)
        assert len(cases)==s.count('#[test]')>0
        counts[mod]=len(cases)
        s=s.replace('#[test]\n','')
        if mod=='stamp_tests':
            for name in ['classify','stamp','stamp_with_signer','render_info_plist','minimum_os']:
                s=re.sub(r'(?<![\w:])'+name+r'\(', 'crate::cases::'+name+'(',s)
            s=s.replace('exact_apple_stamp::gesture::needs_gesture_bridge(', 'crate::cases::gesture(')
        else:
            s=s.replace('exact_vector::lower::template(', 'crate::cases::observe_template(').replace('needed(&p)','crate::cases::needed(&p)').replace('bake(&p)','crate::cases::bake(&p)')
        calls=''.join(f'if crate::focus("{name}") {{crate::cases::trace("case", "{name}"); {name}();}}\n' for name in cases)
        if mod=='stamp_tests':
            s+=Path(__file__).with_name('branches.rs').read_text()
            calls+='if crate::focus("branches"){ additional_branches(); }'
        parts.append('mod '+mod+' {\n'+s+'\npub fn run(){\n'+calls+'}\n}\n')
    path=work/'fixtures.rs'
    path.write_text(''.join(parts))
    os.environ['AST_FIXTURES']=str(path)
    os.environ['CARGO_MANIFEST_DIR']=str(rust/'apple/stamp')
    os.environ['AST_TRACE']=str(work/'trace.jsonl')
    return counts
