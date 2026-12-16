"""Build real stock substitutions in each of the legacy adapter methods."""
import os, re, sys, json, subprocess, hashlib
from pathlib import Path
from contracts import probe

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/'oracle'))
import check as c, toolchain

def run():
    probe(c.abi,c.work)
    stock=c.work/'stock/kernel/style/examples'
    body=(here/'color_parse.rs').read_text()
    bindings=set(re.findall(r'k::(ks_\w+)\(',body))
    cases={
        'ks_color_window': ('parse','&("\\u{2003}".repeat(349_526) + "red")','exact_kernel_style::Color::parse(text).map(|v| Color(v.0))'),
        'ks_color_parse': ('parse','"red"','exact_kernel_style::Color::parse(text).map(|v| Color(v.0))'),
        'ks_color_parse_hex': ('parse_hex','"#0123"','exact_kernel_style::Color::parse_hex(text).map(|v| Color(v.0))'),
        'ks_color_from_linear_srgb': ('from_linear_srgb','[0.125, 0.4, 0.25], 0.5',
                                    'Color(exact_kernel_style::style::probe_linear(c,a).0)'),
    }
    assert set(cases)==bindings
    flags=f"-Ldependency={c.abi} --extern=laser_style={c.abi}/liblaser_style.rlib"
    verified={}
    for key,(method,args,replacement) in cases.items():
        first=body.index('    ',body.index(' {\n',body.index('fn '+method+'('))+3)
        last=body.index('\n    }',first)
        # Preserve every expression through the real K return. Change
        # only the final value of this one adapter method.
        mutant=body[:first]+'        std::hint::black_box((|| {\n'+body[first:last]+'\n        })());\n        '+replacement+body[last:]
        name='substitute_'+key
        path=stock/(name+'.rs')
        def module(tag,source):
            return ('mod '+tag+' { #[derive(Debug)] pub struct Color(pub u32); mod methods {\n'
                    +source+'\n} }\n')
        path.write_text(module('clean',body)+module('replaced',mutant)+'''
fn main() {
    if std::env::args().nth(1).unwrap()=="clean" {
        println!("{:?}", clean::Color::METHOD(ARGS));
    } else {
        println!("{:?}", replaced::Color::METHOD(ARGS));
    }
}
'''.replace('METHOD',method).replace('ARGS',args))
        try:
            c.cargo("stock","build","-p","exact-kernel-style","--example",name,
                    env=dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags))
        finally:
            path.unlink(missing_ok=True)
        directory=c.target/'stock/release/examples'
        answer=subprocess.check_output([directory/'colors_entry',key])
        for variant in ('clean','replaced'):
            for erase in (False,True):
                trace=c.work/'direct.trace'
                trace.unlink(missing_ok=True)
                env=dict(os.environ,KS_TRACE_PATH=str(trace))
                if erase:env['KS_ERASE_K']=key
                value=subprocess.check_output([directory/name,variant],env=env)
                calls=trace.read_text().splitlines()
                assert calls[0]==key and (key=="ks_color_window" or calls==[key]),calls
                assert (value!=answer)==(erase and variant=='clean'),(key,variant,value,answer)
        verified[key]=hashlib.sha256(mutant.encode()).hexdigest()
        print(key,'direct Rust substitution refused',flush=True)
    record=dict(compiler=toolchain.compiler(c.run,c.laser)["pin"],source=hashlib.sha256((c.work/'style.lsrk').read_bytes()).hexdigest(),
                direct_replacements=verified,commands=c.stage["commands"])
    (c.target/'direct.json').write_text(json.dumps(record,indent=2)+'\n')
if __name__=='__main__':run()
