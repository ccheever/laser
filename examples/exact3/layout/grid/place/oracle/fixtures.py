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

    places=Path('oracle/places.rs').read_text()
    with (src/'placement.rs').open('a') as f:
        f.write('''
pub(crate) fn print_case(kind:&str, v:Vec<i64>) {
    use std::io::Write;
    let mut file=std::fs::OpenOptions::new().append(true).create(true)
        .open(std::env::var("GD_TRACE").unwrap()).unwrap();
    let line=format!("{} {}\\n",kind,v.iter().map(ToString::to_string).collect::<Vec<_>>().join(" "));
    file.write_all(line.as_bytes()).unwrap();
}
''')
        f.write(places[places.index('fn pair('):places.index('fn scenario(')])
        f.write(places[places.index('pub(crate) fn trace('):places.index('pub fn cases()')])
        f.write("""
impl Placement {
    pub(crate) fn observe_edges(&self,axis:usize,lines:[GridLine;2]) {
        let [l,r]=self.positioned_lines(axis,lines);
        let explicit=self.explicit[axis];
        let (start,span)=placement(lines,explicit);
        let mut v=vec![explicit,self.first[axis],self.end[axis]];
        pair(&mut v,lines);
        v.extend([l.is_some() as i64+2*r.is_some() as i64,l.unwrap_or_default(),r.unwrap_or_default(),
                  start.is_some() as i64,start.unwrap_or_default(),span]);
        print_case("line",v);
    }
}
""")
    insert('oof.rs','                let lines = placement.positioned_lines(',
           '                placement.observe_edges(axis,style.grid_item.placement[axis]);')
    repeats=Path('oracle/repeats.rs').read_text()
    with (src/'repeat.rs').open('a') as f:
        f.write('\n'+repeats[repeats.index('    fn code<'):repeats.index('    fn sample(')])
        f.write(repeats[repeats.index('    pub(crate) fn trace('):repeats.index('    pub fn cases()')])
        f.write('''
impl RepeatPlan {
    pub(crate) fn observe(&self,style:&BoxStyle,axis:usize,geo:&BoxGeometry,calc:&CalcTable) {
        if self.index==0 {trace(style,axis,geo,calc,None);}
    }
}
''')
    insert('lib.rs','        let mut placement = Placement::new(','''
        let mask=style.grid_container.auto_repeat.iter().enumerate().fold(0u8, |b,(i,r)|
            b | ((r.as_ref().is_some_and(|r|r.fit) as u8)<<i));
        placement::trace(ctx,core::array::from_fn(|a| self.repeats[a].count(explicit[a])),
            style.grid_container.auto_flow,style.grid_container.track_limit,
            mask,(self.children_of)(ctx.node),usize::MAX);''')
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
    raw=run('cargo','test','--target-dir',work.parent/'place-reference','--offline','--locked',
            '-p','exact-layout-grid','--','--test-threads=1','--include-ignored',cwd=dst)
    count=sum(map(int,re.findall(r'test result: ok. (\d+) passed',raw)))
    assert count==65
    rows=log.read_text().splitlines()
    unique=sorted(set(rows))
    return unique,dict(tests=count,requests=len(rows),unique=len(unique))
