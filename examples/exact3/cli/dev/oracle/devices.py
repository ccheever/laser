"""Join the Apple device adapter to this library's symbols and public types."""
def module(oracle):
    def get(name):
        return (oracle.parent/'vendor/apple/adapter'/(name+'.rs')).read_text()
    ui=get('interactive')
    rows=ui[ui.index('fn device_set('):ui.index('impl HumanSimulator')]
    rows+=ui[ui.index('pub fn parse_ios_version('):]
    message=get('diagnostics').split('fn output(')[0]
    human=get('human').replace('crate::build::Product','exact_apple_tool::build::Product')
    human=human.replace('sim.is_booted()', 'device_ffi::at_is_booted(sim.state.as_bytes()).unwrap()')
    return """
#[allow(dead_code)]
mod interactive {
    use crate::bridge::library as device_ffi;
    use exact_apple_tool::{build::resident::Publication, interactive::{HumanSimulator,Selection}, Failure, Result};
    use std::{collections::BTreeSet,fs,path::Path,process::{Child,Command,Stdio}};
    mod simulator {
        use super::device_ffi;
        pub use exact_apple_tool::simulator::simctl;
""" + message + "}\n" + rows + get('memory') + human + "}\n"


def compare(run,w,oracle):
    src=(run.tree/'apple/tool/src/interactive.rs').read_text()
    tests=src[src.index('#[cfg(test)]'):]
    import re
    # The release dependency graph uses panic=abort. Call the original
    # functions in sequence. Keep their bodies and assertions intact.
    names=re.findall(r'#\[test\]\s+fn (\w+)\(',tests)
    assert len(names)==4
    helper="pub fn run(){"+''.join(f'{name}();' for name in names)+'}'
    tests=tests.replace('#[cfg(test)]','').replace('#[test]','').replace(
        'mod interactive_tests {','pub mod interactive_tests {'+helper)
    body=module(oracle).rstrip()[:-1]+tests+'}\n'
    source='mod bridge {pub mod library {include!("abi/manual.rs");}}\n'
    source+='mod original {use exact_apple_tool::interactive::*; use std::{fs,collections::BTreeSet};'+tests+'}\n'
    source+=body+'fn main(){original::interactive_tests::run();interactive::interactive_tests::run();}\n'
    (w/'devices.rs').write_text(source)
    run.link(w/'devices.rs','devices','-L','.','-lstatic=manual',crates=['exact_apple_tool'])
    run.run(w/'devices')
    return len(names)
