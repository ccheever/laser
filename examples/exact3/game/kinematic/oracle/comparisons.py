"""Reuse the pinned Mover predicates without building a World per sample."""
import re

def extract(source):
    def function(name):
        start=source.index('fn '+name+'(')
        depth=0
        for end in range(source.index('{',start),len(source)):
            depth+=(source[end]=='{')-(source[end]=='}')
            if not depth:
                return source[start:end+1]
        raise ValueError(name)
    commit=function('commit')
    # Only the direct branch is under test. The remaining loop calls the world.
    rounding=commit[commit.index('let rounding'):commit.index('return to;')]
    assert rounding.rstrip().endswith('{')
    slope=re.search(r'^const SLOPE: f32 = .+;$',source,re.M)[0]
    return '\n'.join([slope,function('far'),function('toward'),'impl Probe {',
        'fn seeds(&self)->u32 {self.flags}',function('walkable'),function('makes'),
        'fn direct(&self,from:Vec3,to:Vec3,room:f32)->bool {',
        rounding,'true} else {false} } }'])

def timing(source):
    # Preserve the original sort, selected element, precision and padding.
    part=source[source.index('    samples.sort_by'):source.index('fn main()')].strip()
    assert part.endswith('}') and part.count('println!')==1
    return """
fn rust_timing(what:&str, mut samples:[f64;30])->(u64,String) {
    let rendered;
    macro_rules! println { ($($arg:tt)*) => {rendered=format!($($arg)*)} }
""" +part[:-1]+"""
    (samples[15].to_bits(),rendered+"\n")
}"""
