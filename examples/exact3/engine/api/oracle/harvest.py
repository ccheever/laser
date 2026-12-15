"""Collect API arguments from unchanged integration tests in a scratch copy.
The separate oracle binary re-evaluates the vectors against the stock crate.
"""
import os
import shutil
import receivers
from pathlib import Path

reference = Path(os.environ['RUST_TREE'])
scratch = Path(os.environ['EA_BUILD'])
root = scratch / 'workspace'
api = root / 'engine/api/src'
stock = reference / 'engine/api/src'


fixture = Path('engine/api/tests/completions/image_scene.rs')

def prepare():
    for name in ('ea_runtime.rs','guard.stock','examples/ea_extra.rs'):
        (api.parent/name).unlink(missing_ok=True)
    (api.parent/'examples/ea_probe.rs').unlink(missing_ok=True)
    (api.parent/"examples/ea_wire.rs").unlink(missing_ok=True)
    (api.parent/"collections/examples/ea_calls.rs").unlink(missing_ok=True)
    if root.exists():
        shutil.copy2(reference/"Cargo.lock", root/"Cargo.lock")
        shutil.copy2(stock.parent/"Cargo.toml", api.parent/"Cargo.toml")
    if not root.exists():
        shutil.copytree(reference, root, symlinks=True,
                        ignore=shutil.ignore_patterns('target', '.git'))
    for path in receivers.sources: shutil.copy2(reference/path,root/path)
    shutil.copy2(reference/fixture,root/fixture)
    for path in stock.glob('*.rs'):
        shutil.copy2(path, api / path.name)


def splice(source, marker, replacement, start=0):
    """Replace only a method body, retaining all interface declarations."""
    left = source.index('{', source.index(marker, start)) + 1
    depth = 1
    right = left
    while depth:
        depth += (source[right] == '{') - (source[right] == '}')
        right += 1
    body = source[left:right - 1]
    # Receiver discovery reads module-level closing braces from the source.
    # Keep the original nesting of the method's closing brace.
    line = source[source.rfind('\n',0,right-1)+1:right-1]
    indent = line[:len(line)-len(line.lstrip())]
    return source[:left] + '\n' + replacement.replace('@body', body) + '\n' + indent + source[right - 1:]


def harvest():
    prepare()
    image=(reference/fixture).read_text()
    image=splice(image,'pub fn image_sizes(&mut self, engine:',"""
    let verdict=(|| {@body})();
    trace_batch(self,self.scope.0,sizes,verdict);
    verdict
""")
    image=image.replace('if *scope != self.scope {','if *scope != self.scope { trace_batch(self,scope.0,sizes,Verdict::StaleGeneration);')
    (root/fixture).write_text(image+Path('oracle/image_trace.rs').read_text())
    lib = (stock / 'lib.rs').read_text()
    lib += """
fn ea_log(value: String) {
    use std::io::Write;
    if let Ok(path) = std::env::var("EA_LOG") {
        let line = format!("{}|{}\\n", std::thread::current().name().unwrap_or("thread"), value);
        std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap()
            .write_all(line.as_bytes()).unwrap();
    }
}
"""
    for name, fmt in [
        ('fn try_from(ms: f64)', '"arrival {}",ms.to_bits()'),
        ('fn with_observation(', '"pair {} {}",self.ms().to_bits(),observed_ms.to_bits()'),
        ('fn observation_text(', '"text {} {} {}",record.value_offset,record.value_count,value.iter().map(|x|format!("{x:02x}")).collect::<String>()'),
        ('fn scroll_observation(', '"scroll {} {} {} {} {} {} {} {}",session,generation,target.revision,target.node,target.generation,offset.to_bits(),maximum.to_bits(),completed as u8'),
        ('fn into_parts(', '"shown {} {:?}", self.secure_at_capture as u8,self.event'),
    ]:
        lib = splice(lib, name, f'ea_log(format!({fmt}));\n@body')
    (api / 'lib.rs').write_text(lib+receivers.helper)
    for path in receivers.sources:
        (root/path).write_text(receivers.instrument((reference/path).read_text(),splice))
    (root/fixture).write_text(receivers.instrument((root/fixture).read_text(),splice))
    reply = (stock / 'reply_authority.rs').read_text()
    reply = splice(reply, 'fn check_construction(', """
    let seen=std::cell::Cell::new(0u32);
    let compare=compares;
    let compares=|c:Comparison| {
        let yes=compare(c);
        if yes { seen.set(seen.get() | (1 << c as u32)); }
        yes
    };
    let result: Result<(),Verdict>=(|| { @body })();
    crate::ea_log(format!("check {} {} {} {} {} {} {} {}", self.stamp.map_or(0,|s|s.0.get()),self.generation,session,
        construction.session,construction.generation,construction.stamp.0.get(),seen.get(),result.err().unwrap_or(Verdict::Accepted) as u32));
    result
""")
    reply = splice(reply, 'pub fn admit(', """
    let mut receipt=None;
    let call=issued;
    let issued=|ticket| {let value=call(ticket);receipt=Some(value);value};
    let result=(|| {@body})();
    crate::ea_log(format!("admit {} {} {} {} {} {} {} {} {} {} {} {}",
        self.stamp.map_or(0,|s|s.0.get()),self.generation,session,info.session,info.generation,stamp.0.get(),
        info.ticket,info.owner,receipt.is_some() as u8,receipt.flatten().map_or(0,|e|e.0),
        receipt.flatten().map_or(255,|e|e.1 as u32),result as u32));
    result
""")
    reply = splice(reply, 'fn issue_kind(', '''
    let result=(|| {@body})();
    let info=&result.0;
    let k=match kind {Kind::OneShot=>0,Kind::Subscription=>1,Kind::Durable(r)=>2+r as u32};
    crate::ea_log(format!("issue {} {} {} {} {} {} {} {} {}",session,ticket,owner,k,
        info.session,info.ticket,info.owner,info.generation,result.1.0.get()));
    result
''')
    reply = splice(reply, 'pub fn scene_generation(', 'crate::ea_log(format!("scene {}",self.0.get()));\n@body')
    reply = splice(reply, 'pub fn construction(', """
    let previous=self.stamp.map_or(0,|s|s.0.get());
    let answer=(|| {@body})();
    crate::ea_log(format!("mint {} {} {} {}",previous,session,answer.stamp.0.get(),answer.generation));
    answer
""")
    (api / 'reply_authority.rs').write_text(reply)
    draw = splice((stock / 'drawing.rs').read_text(), 'pub fn for_incarnation(', """
    crate::ea_log(format!("draw {} {} {} {} {}",self.shown.session,self.shown.revision,
        self.shown.generation,incarnation.session(),(self.incarnation==*incarnation.stamp()) as u8));
    @body
""")
    (api / 'drawing.rs').write_text(draw)
    view = splice((stock / 'viewport.rs').read_text(), 'pub fn validate(', """
    let f=self.fold;
    let mut v=vec![self.width,self.height,self.font,self.safe_area.top,self.safe_area.right,
        self.safe_area.bottom,self.safe_area.left,self.keyboard_height];
    v.extend(self.regions.edges.into_iter().flatten());
    v.extend([f.hinge_x,f.hinge_w,f.hinge_y,f.hinge_h]);
    for s in f.segments {v.extend([s.x,s.y,s.width,s.height]);}
    crate::ea_log(format!("view {} {} {} {} {} {} {} {}",f.posture,f.cols,f.rows,f.segment_count,
        self.regions.present as u8,f.separating as u8,self.preferences,
        v.iter().map(|n|n.to_bits().to_string()).collect::<Vec<_>>().join(" ")));
    @body
""", (stock / 'viewport.rs').read_text().index('impl ViewportSample {'))
    (api / 'viewport.rs').write_text(view)


if __name__ == '__main__':
    harvest()
