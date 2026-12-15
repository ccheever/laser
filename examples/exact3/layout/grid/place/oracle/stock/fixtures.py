"""Observe the unmodified solver tests in a separate reference build.

Append readers beside the private Rust modules, so the trace walks an
independent child cursor and can see the original phase after each step.
The adapter overlay is built separately and contains none of this code.
"""
import os
import shutil
import re
from pathlib import Path


def harvest_fixtures(run, rust, work):
    dst=work/'fixtures'
    shutil.copytree(rust,dst,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=dst/'layout/grid/src'

    def insert(name, needle, probe):
        path=src/name
        text=path.read_text()
        assert text.count(needle)==1,needle
        path.write_text(text.replace(needle, probe+'\n'+needle))

    for name in ('placement.rs','repeat.rs'):
        with (src/name).open('a') as f:
            f.write('\n'+Path('oracle/stock',name).read_text())
    insert('oof.rs','                let lines = placement.positioned_lines(',
           '                placement.observe_edges(axis,style.grid_item.placement[axis]);')
    insert('lib.rs','        let mut placement = Placement::new(','''
        let mask=style.grid_container.auto_repeat.iter().enumerate().fold(0u8, |b,(i,r)|
            b | ((r.as_ref().is_some_and(|r|r.fit) as u8)<<i));
        placement::trace(ctx,core::array::from_fn(|a| self.repeats[a].count(explicit[a])),
            style.grid_container.auto_flow,style.grid_container.track_limit,
            mask,(self.children_of)(ctx.node));''')
    insert('lib.rs','        if !self.repeats[axis].step(',
           '        self.repeats[axis].observe(style,axis,geometry,ctx.tree.calc_table());')
    insert('lanes.rs','        if self.repeat.step(',
           '        self.repeat.observe(s,a,geom,ctx.tree.calc_table());')
    insert('lanes/incremental.rs','        let mut done = false;\n        for _ in 0..8 {\n            if repeat.step(',
           '        repeat.observe(s,grid_axis,&geom,calc);')
    insert('repeat.rs','    while !plan.step(',
           '    plan.observe(style,axis,&geometry,calc);')
    log=work/'capture.txt'
    os.environ['GD_TRACE']=str(log)
    raw=run('cargo','test','--target-dir',work/'place-reference','--offline','--locked',
            '-p','exact-layout-grid','--','--test-threads=1','--include-ignored',cwd=dst)
    count=sum(map(int,re.findall(r'test result: ok. (\d+) passed',raw)))
    assert count > 0 and "repeated_names_follow_the_count_before_collapse ... ok" in raw
    rows=log.read_text().splitlines()
    unique=sorted(set(rows))
    return unique,dict(tests=count,requests=len(rows),unique=len(unique))
