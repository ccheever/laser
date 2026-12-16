from pathlib import Path
import json


def shims(rust,root,work,run):
    source=(rust/'apple/tool/src/build/canvas.rs').read_text()
    a=source.index('    let manifest = format!(',source.index('fn write_shim('))
    b=source.index('    fs::write(shim.join("Cargo.toml")',a)
    c=source.index('format!(',source.index('shim.join("link.rs")',b))
    d=source.index('\n    )\n    .map_err',c)
    code = r'''
use std::path::Path;
fn main() {
    for calls in [false,true] {
        for has_undrawn in [false,true] {
            for name in ["data","é\\a\t\n\"\r\0\u{1}","a\u{301}\u{2028}"] {
                let data = Path::new(name);
                let workspace = Path::new("project root");
                let package = "data-unit";
                let source = "App::new()";
                let patches = "[patch.crates-io]\n";
                let features: &[_] = if calls { &["canvas-draw","app-calls"] } else { &["canvas-draw"] };
''' + source[a:b] + 'let link = '+source[c:d].rstrip(',')+''';
                println!("{calls} {has_undrawn}");
                for value in [name,&manifest,&link] {
                    for byte in value.bytes() { print!("{byte:02x}"); }
                    println!();
                }
            }
        }
    }
}
'''
    (work/'shims.rs').write_text(code)
    run(['rustc','--edition=2021','shims.rs','-o','shims'])
    lines=run(['./shims']).splitlines()
    return [[*lines[i].split(),*lines[i+1:i+4]] for i in range(0,len(lines),4)]


if __name__=='__main__':
    from check import root,work,rust,run
    Path('oracle/shims.json').write_text(json.dumps(shims(rust,root,work,run),indent=1)+'\n')
