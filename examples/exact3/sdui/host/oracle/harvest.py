from setup import checkout,tree
import re
host=checkout('reference')
source='#![allow(unused)]\n'
for test in ['scene_projection','hardening_1222']:
    data=(tree/f'sdui/host/tests/{test}.rs').read_text().split('#[test]')[0]
    source+='mod '+test+' {\n'+data.replace('fn build_', 'pub fn build_')+'\n}\n'
(host/'examples/sh_record.rs').write_text(source+open('oracle/record.rs').read()+open('oracle/leaf.rs').read()+open('oracle/chart.rs').read()+open('oracle/prj.rs').read()+open('oracle/state.rs').read())
