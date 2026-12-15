"""Log exits in a disposable copy. Require identical public output to stock."""
import os,re,shutil
from pathlib import Path
src=Path(os.environ['RUST_TREE'])/'contract/syntax/src'
dest=Path('observed')
shutil.copytree(src,dest,dirs_exist_ok=True)
entry=(Path(__file__).parents[1]/'entry.lsrk').read_text()
methods={name:int(op) for op,name in re.findall(r'if op==(\d+): return cs_p_(\w+)\(',entry.split('@export_abi')[0])}
methods['parse_indented_style_rows']=methods.pop('parse_indented_style_rows_pub')
for path in (dest/'parser').glob('*.rs'):
    code=path.read_text()
    for name in list(methods):
        m=re.search(r'\bfn '+name+r'\([^{}]*?\) -> (R<[^{}]*?>) \{',code)
        if not m:continue
        op=methods.pop(name)
        end=code.index('\n}' if op==20 else '\n    }',m.end())
        pos='0' if op==20 else 'self.pos'
        # Source bodies and returns are unchanged. Children still dispatch
        # through Rust. The extra observations never form the public oracle.
        code=code[:m.end()]+f'''
        let initial={pos};
        let answer:{m[1]}=(||{{'''+code[m.end():end]+f'''
        }})();
        match &answer {{
            Ok(_)=>eprintln!("{op} {{initial}} {{}} ok",{pos}),
            Err(err)=>eprintln!("{op} {{initial}} {{}} {{}} {{}}",{pos},err.id,err.message),
        }}
        answer'''+code[end:]
    path.write_text(code)
assert not methods,methods
with (dest/'parser.rs').open('a') as f:
    f.write('\n'+Path(__file__).with_name('probes.rs').read_text())
with (dest/'lib.rs').open('a') as f:
    f.write('\npub use parser::view_probes;\n')
