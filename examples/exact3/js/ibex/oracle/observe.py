"""Record a call only after the native symbol returns a successful status."""
import os, re, shutil
from pathlib import Path
from prepare import work,src

def start(abi):
    trace=work/"called"
    if trace.exists():
        shutil.rmtree(trace)
    trace.mkdir()
    os.environ["IBX_CALL_LOG"]=str(trace)
    code=(abi/"ibx.rs").read_text()
    def wrapper(m):
        return m[0]+'''
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let root=std::path::PathBuf::from(std::env::var_os("IBX_CALL_LOG").unwrap());
        std::fs::write(root.join("'''+m[1]+'''"), b"").unwrap();
    });'''
    logged,count=re.subn(r'let st = unsafe \{ laser_(ibx_\w+|crypto_format_uuid)\([^\n]+\n    LaserError::from_status\(st\)\?;',wrapper,code)
    assert count and count==len(re.findall(r"^pub fn (?:ibx_|crypto_format_uuid)",code,re.M))
    exported = set(re.findall(r"^pub fn (ibx_\w+|crypto_format_uuid)\(",code,re.M))
    # The integrated writer and token reader call their predicates internally.
    assert exported == set().union(*required_calls().values()) | {"ibx_measure","ibx_count_ok","ibx_number_ok"}
    (abi/"observed.rs").write_text(logged)
    lib=src/"lib.rs"
    lib.write_text(lib.read_text().replace(str(abi/"ibx.rs"),str(abi/"observed.rs")))
    return trace

def required_calls():
    required={}
    for row in Path("oracle/calls.tsv").read_text().splitlines():
        f,keys=row.split("\t")
        required[f]=set(keys.split())
    return required


def validate(observed):
    required=required_calls()
    missing={name:sorted(keys-observed) for name,keys in required.items() if keys-observed}
    if missing:
        raise RuntimeError(f"missing runtime K calls {missing}")
    return sorted(observed)


def check(trace):
    return validate({f.name for f in trace.iterdir()})


def reject_missing(symbols):
    # Test the omission of each individual call, including the vendor call.
    observed = set(symbols)
    required = set().union(*required_calls().values())
    for symbol in required:
        try:
            validate(observed - {symbol})
        except RuntimeError as error:
            assert symbol in str(error)
        else:
            raise AssertionError(f"accepted missing call to {symbol}")
    return len(required)


def challenge(abi):
    """Probe the complete source row separately from the ordinary suites."""
    binding = abi/"observed.rs"
    code = binding.read_text()
    for name,hook in [("ibx_reservation","reserve(&mut out_ret)"),
                      ("ibx_string","write(&mut out_ret, dst)"),
                      ("ibx_read","read(&mut out_ret)"),
                      ("ibx_read_error","detail(dst)"),
                      ("ibx_meter","meter(event,&mut out_ret)"),
                      ("ibx_set_label","bytes(pool)"),
                      ("ibx_local_key","bytes(dst)"),
                      ("ibx_shared_dispatch","dispatch(out_ret,send)"),
                      ("ibx_shared_resume","resume(out_ret,run)"),
                      ("ibx_diagnostic","bytes(dst)"),
                      ("ibx_host_binding","bytes(dst)"),
                      ("ibx_intl_binding","bytes(dst)"),
                      ("ibx_name_find","lookup(&mut out_ret)")]:
        start = code.index("pub fn "+name+"(")
        end = code.index("\n}", start)
        at = code.index("    Ok(out_ret)",start,end)
        code = code[:at]+f"    #[cfg(test)] super::challenge::{hook}?;\n"+code[at:]
    binding.write_text(code+'\n#[cfg(test)] pub(crate) mod challenge {\n'+
                       Path("oracle/challenge.rs").read_text()+'\n}\n')
    from prepare import rust_tree
    stock=(rust_tree()/"js/ibex/src/wire/strings.rs").read_text()
    stock=stock.replace("fn write_latin1(", "fn stock_latin1(").replace("fn write_utf16(", "fn stock_utf16(")
    with (src/"wire.rs").open("a") as f:
        print("#[cfg(test)] mod stock_seed {",stock,"}",file=f)
        print("#[cfg(test)] mod publication {",Path("oracle/publication.rs").read_text(),Path("oracle/read_publication.rs").read_text(),"}",file=f)
    with (src/"turn_host.rs").open("a") as f:
        print(Path("oracle/diagnostics.rs").read_text(),file=f)
    # Each fragment runs inside the original private consumer module.
    import json
    probes=json.loads(Path("oracle/storage.json").read_text())
    for label,(module,setup,action,expected,altered) in probes.items():
        with (src/(module+".rs")).open("a") as f:
            print(f"""
#[test]
fn harvest_storage_{label}() {{
    use crate::k::challenge::{{self,Fault}};
    {setup}
    for (fault,expected) in [(Fault::Normal,{expected}),(Fault::Storage,{altered})] {{
        challenge::begin(fault);
        let value={{ {action} }};
        let calls=challenge::end();
        assert_eq!(calls,if fault==Fault::Normal {{0}} else {{16}});
        assert_eq!(value,expected);
    }}
    println!("IBX_STORAGE {label}");
}}""",file=f)
