"""Compile the stock arithmetic in isolation. Never construct a million workers."""
import json,os
from pathlib import Path

def edges(run,work,n):
    src=Path(os.environ['RUST_TREE'])/'android/session/src'
    def part(name,start,end):
        s=(src/(name+'.rs')).read_text()
        a=s.index(start)
        return s[a:s.index(end,a)]
    body=part('boot','        let unwrapped =','\n    }')
    vp=part('session','    let viewport = Viewport','    let app = app.clone();')
    slop=part('gestures','        if scaled_touch_slop.is_finite()', '        let mut runtime')
    assert 'let t = time_s.max(self.engine.now());' in (src/'gestures.rs').read_text()
    stock=work/'stock_edges.rs'
    stock.write_text('''struct Metrics { width:f32,height:f32,baseline:f32 }
struct Viewport {width:f32,height:f32,font:f32}
struct Feel {slop:f64}
fn measure(text:&str,size:f32,width:f32)->Metrics {
'''+body+'''
}
fn viewport(width:f32,height:f32,density:f32,font_scale:f32)->Result<[u32;3],String>{
'''+vp+'''
    Ok([viewport.width,viewport.height,viewport.font].map(f32::to_bits))
}
fn observe(time_s:f64,now:f64)->f64{time_s.max(now)}
fn slop(scaled_touch_slop:f64)->f64{
    let mut feel=Feel{slop:8.};
'''+slop+'''
    feel.slop
}
''')
    os.environ['ANDROID_STOCK_EDGES']=str(stock)
    os.environ['ANDROID_BINDINGS']=str(work/'abi/android_session.rs')
    def exercise(name,flags):
        run('rustc','--edition=2021',*flags,'oracle/edges.rs','-L',work,'-lstatic=android_session','-o',work/name)
        data=json.loads(run(work/name,str(n)))
        assert all(data[key]==n for key in ('measure','viewport','observe','slop'))
        return data
    optimized=exercise('edges',['-O'])
    optimized['debug']=exercise('edges-debug',[])
    return optimized

if __name__=='__main__':
    import subprocess
    print(edges(lambda *cmd:subprocess.check_output(cmd,text=True),Path(os.environ['TMPDIR']),20000))
