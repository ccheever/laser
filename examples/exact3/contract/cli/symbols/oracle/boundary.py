from pathlib import Path
import json, shutil

def function(s,signature):
    a=s.index(signature)
    indent=a-s.rfind('\n',0,a)-1
    end=s.index('\n'+' '*indent+'}',a)+indent+2
    return s[a:end]+'\n'

def boundary(work,rust,run):
    # These private functions have no external path. Compile the exact source
    # bodies from the pin, in addition to observing them through Contract.
    lib=rust/'contract/cli/src'
    text=(lib/'symbols/types.rs').read_text()
    hints=(lib/'symbols/hints.rs').read_text()
    partial=(lib/'symbols/partial.rs').read_text()
    src=function((lib/'typescript.rs').read_text(),'pub(crate) fn parameter(')
    src+=function((lib/"typescript.rs").read_text(),"pub(crate) fn key(")
    src+=function(text,'pub(super) fn aliases(').replace('pub(super)','')
    src+=function(text,'fn signature(')
    src+=function(hints,'fn action_type(')+function(hints,"fn suggestion<'a>(")
    src+='impl Shadow {\n'+function(partial,'pub(super) fn hides(').replace('pub(super)','')+'}\n'
    for f in ['types','partial','hints']:
        s=Path('oracle/adapter/'+f+'.rs').read_text()
        src+=s.split('fn shadow_packet(')[0].replace('super::Pack','Pack')
    (work/'original.rs').write_text(src)
    shutil.copyfile('oracle/adapter/pack.rs',work/'pack.rs')
    shutil.copyfile('oracle/boundary.rs',work/'boundary.rs')
    run(2,['rustc','@libs.args','boundary.rs','-o','boundary'])
    return [json.loads(s) for s in run(2,['./boundary']).splitlines()]
