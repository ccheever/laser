from pathlib import Path
import re,shutil

def cases(tree,work,run):
    # Compile the actual closure bodies for the six dynamically built inputs.
    it=tree/'contract/cli/tests/it'
    test=(it/'shared_derives.rs').read_text()
    inputs=work/'inputs'
    inputs.mkdir(exist_ok=True)
    result=[]
    for name in sorted(set(re.findall(r'plan\("([^"]+\.contract)"\)',test))):
        result.append(tree/'contract/corpus/derive-form'/name)
    a=test[test.index('    let source = |derives'):test.index('    let forward =')]
    b=test[test.index('    let source = |direct'):test.index('    let indirect =')]
    c=test[test.index('    for all_reads'):test.index('        // Leave 256')]
    rust='''use std::fs;
fn main(){
'''+a+'''
    fs::write("inputs/forward.contract",source(&declarations.concat())).unwrap();
    fs::write("inputs/reverse.contract",source(&[declarations[1],declarations[2],declarations[0]].concat())).unwrap();
'''+b+'''
    fs::write("inputs/indirect.contract",source(false)).unwrap();
    fs::write("inputs/direct.contract",source(true)).unwrap();
    let source=fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
'''+c+'''
        fs::write(format!("inputs/depth-{all_reads}.contract"),source).unwrap();
    }
}
'''
    (work/'derive.rs').write_text(rust)
    run(2,'input_generators',['rustc','--edition=2024','derive.rs'])
    run(2,'derive_inputs',['./derive',tree/'contract/corpus/derive-form/depth.contract'])
    for stem in ['forward','reverse','indirect','direct','depth-true','depth-false']:
        result.append(inputs/(stem+'.contract'))
    derive_inputs=[f.name for f in result]
    assert all(f.is_file() for f in result) and len(set(derive_inputs))==len(result)
    assert set(inputs.glob('*.contract'))==set(f for f in result if f.parent==inputs)
    for path,marker,stem in [
            (it.parent/'declarative_routing_1209.rs','let src = r#"','modal'),
            (tree/'session/verify/tests/id_and_enum.rs','let eligible_src = r#"','choice'),
            (it.parent/'llp1249_record_updates.rs','let src = r#"type Point = {','update'),
            (it/'calls/values.rs','fn lean_enum_prop_literals_emit_as_strings()','enum-prop')]:
        source=path.read_text()
        snippet=source[source.index(marker):].split('r#"',1)[1].split('"#;',1)[0]
        (inputs/(stem+'.contract')).write_text(snippet)
        result.append(inputs/(stem+'.contract'))
    ordered=inputs/'ordered.contract'
    ordered.write_text((inputs/'choice.contract').read_text().replace("Choice","ZChoice"))
    result.append(ordered)
    extra={
        'prop-types': """component App
  view
    Child(n=1, ok=true, s="literal")
component Child
  props
    n: number
    ok: bool
    s: string
  view
    text `${n} ${ok} ${s}`
""",
        'match-vocab': """component App
  state x = "foo"
  view
    Child(x="foo")
component Child
  props
    x: enum<"foo", "bar", "baz">
  view
    text match x { case "foo" | "bar" => "first", case "baz" => "other" }
""",
    }
    for name,src in extra.items():
        path=inputs/(name+'.contract')
        path.write_text(src)
        result.append(path)
    for item in ['persist/settings','timers/gated-frame','timers/change','timers/after','counter' ,'components/device-facts','components/nested','components/own-state',
                 'components/slot-in-rows','components/provide-inject','components/prop-sharing',
                 'resources/each','resources/gate','routes/tabs','mutations/send-in-branch','mutations/queue-then',
                 'timers/wait-frame','options/match-view','options/match-stmt','options/match-expr',
                 'records/length-field','localized/texts','localized-formats/formats']:
        result.append(tree/'semantics/corpus'/(item+'.contract'))
    return result,derive_inputs
