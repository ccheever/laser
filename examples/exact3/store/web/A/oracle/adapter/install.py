"""Install only the A forwarding bodies in a disposable Rust workspace."""
from pathlib import Path
import shutil
import re
import sys

here = Path(__file__).resolve().parent
shared = here.parents[2]/"oracle"
sys.path.insert(0,str(shared))
from adapter.overlay import change_format, change_native, replace, forward
from bypass import instrument
from adapter.format import adapt


def workspace(rust, d, env):
    tree = d/"overlay"
    tree.mkdir(exist_ok=True)
    (tree/"store").mkdir(exist_ok=True)
    for base, skip in [(rust,"store"),(rust/"store","web")]:
        for child in base.iterdir():
            dst = tree/child.relative_to(rust)
            if child.name == skip or child.name in (".git","target"):
                continue
            if child.is_dir():
                if not dst.is_symlink():
                    dst.symlink_to(child, target_is_directory=True)
            else:
                shutil.copyfile(child,dst)
    crate = tree/"store/web"
    shutil.copytree(rust/"store/web",crate,dirs_exist_ok=True)
    src = crate/"src"
    env["SW_LIB"] = str(d)
    n = instrument(d,env)
    with (src/"lib.rs").open("a") as out:
        out.write("\n"+(shared/"adapter/codec.rs").read_text())
    (crate/"build.rs").write_text('''fn main() {
        let dir = std::env::var("SW_LIB").unwrap();
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=web");
        println!("cargo:rerun-if-changed={dir}/libweb.a");
        println!("cargo:rerun-if-changed=src");
    }\n''')
    change_format(src)
    change_native(src)
    adapt_format(src)
    adapt_native(src)
    for path in (rust/"store/web").rglob("*.rs"):
        rel = path.relative_to(rust/"store/web")
        if str(rel) not in ("src/lib.rs","src/format.rs","src/format/native.rs","src/native/mod.rs"):
            assert path.read_bytes() == (crate/rel).read_bytes()
    return tree,n


def adapt_format(src):
    shutil.copy(here/"native.rs",src/"format/native.rs")
    path = src/"format.rs"
    s = path.read_text()
    s = s[:s.index("const fn crc_table")] + s[s.index("/// Sixteen tables"):]
    s = forward(s, {
        "new": """let form=k::sw_a_form(0,false,cfg!(test),0).unwrap();
            let bytes=k::sw_a_table_bytes(form).unwrap() as usize;
            let mut t=vec![0u32; bytes/4].into_boxed_slice();
            assert!(k::sw_wide_new(&mut t).unwrap());
            Self::Tables(t)""",
    })
    s = s.replace("Tables(Box<[[u32; 256]; 16]>)","Tables(Box<[u32]>)")
    s = s.replace("t.as_flattened_mut()", "t")
    s = s.replace('''#[cfg(feature="observe")]
            let _span=scalar_span(bytes.len());
            let start''','''if native::extend(self,out,bytes) {return}
            #[cfg(feature="observe")]
            let _span=scalar_span(bytes.len());
            let start''')
    start = s.index('        #[cfg(feature = "observe")]\n        let span')
    end = s.index("drop(span);", start)+len("drop(span);")
    s = s[:start]+'''let split=k::sw_crc_prefix(bytes.len() as u64).unwrap() as usize;
        #[cfg(feature="observe")]
        let span=crate::observe::write::span(crate::observe::write::Cause::Checksum,work(1,split));
        sum.0=!k::sw_wide_update(tables,!sum.0,&bytes[..split]).unwrap();
        #[cfg(feature="observe")]
        drop(span);
        sum.update(&bytes[split..]);'''+s[end:]
    assert "if native::extend" in s
    path.write_text(adapt(s, forward))


def adapt_native(src):
    path = src/"native/mod.rs"
    s = path.read_text()
    s = forward(s, {
        "crc32": (here/"ieee.rs").read_text(),
        "validate_options": '''match k::sw_validate_options(options.slice_bytes as u64,
                options.list_runs as u64, options.backpressure_bytes).unwrap(){
            0=>Ok(()),
            1=>Err(Refusal::HostFailure("maintenance slice must be at least 184 bytes".into())),
            2=>Err(Refusal::HostFailure("the list must be four to six runs: format 1 reserves a count of seven".into())),
            3=>Err(Refusal::HostFailure("backpressure must exceed the 4 MiB batch limit".into())),
            _=>unreachable!()
        }''',
    })
    # Retain the single-byte reference table exclusively for crc_tests.rs.
    s = s.replace("const CRC32:","#[cfg(test)]\nconst CRC32:")
    for begin,end in [
        ("fn version_kind(", "/// A header's version"),
        ("/// The version a file", "fn header("),
        ("/// The table and seven", '#[cfg(any(test, feature = "observe"))]'),
        ("fn finish(", "/// The partition selector"),
        ("/// Where a slot's layout ends", "/// The layout a root names"),
        ("fn head_view(", "/// The old three-head"),
        ("fn counter_advances(", "/// An epoch recorded"),
    ]:
        i = s.index(begin)
        s = s[:i]+s[s.index(end,i):]
    assert s.count("&layout_loan(layout)")==1
    s=s.replace("&layout_loan(layout)", "&write_layout_loan(layout)")
    s+="\n"+(here/"write_layout.rs").read_text()
    path.write_text(fixed_loans(selected_layout(s)))


def selected_layout(text):
    # The published ABI ends with the selected slot. No index from
    # the K result is used to slice the input image on the Rust side.
    text = text.replace("    meter(7,b);","")
    text = text.replace("    let reference = |n: usize|", """    project_layout(&f)
}

fn project_layout(f: &[u64]) -> Option<runs::Layout> {
    let reference = |n: usize|""")
    start = text.index("    let mut f = [0; 182];")
    end = text.index("    let slot = |",start)
    text = text[:start]+"""    let mut f = [0; 207];
    let mut layout = [0; 707];
    #[cfg(any(test,feature="observe"))]
    let mut meter = [CRC32_BYTES.get()];
    #[cfg(not(any(test,feature="observe")))]
    let mut meter = [];
    let status = k::sw_a_open_slots(b,store as u64,(store >> 64) as u64,
        rule as u32,&mut f,&mut layout,&mut meter).unwrap();
    #[cfg(any(test,feature="observe"))]
    CRC32_BYTES.set(super::format::publish_meter(CRC32_BYTES.get(),meter[0]));
    k::outcome(status)?;
"""+text[end:]
    text = text.replace("    let at = f[0] as usize;\n","")
    text = text.replace("root: slot(at).unwrap()", "root: as_slot(&f[182..])")
    body,marker,meter=text.partition("fn meter(event:")
    assert marker and meter.count("c.set(m[0]);")==1
    text=body+marker+meter.replace("c.set(m[0]);","c.set(super::format::publish_meter(c.get(),m[0]));")
    return text.replace("decode_layout(&b[at * UNIT..(at + 1) * UNIT], false)", "project_layout(&layout)")


def fixed_loans(text):
    # Fixed images can distinguish an extra byte, never its successors.
    # This leaves exact-length checks and the status decision inside K.
    for name in ("header_version","read_selector","read_layout","read_slot","read_head",
                 "head_layout","read_slots_by","run_file","manifest_logs","manifest_with","manifest_files"):
        pattern = r"(?m)^(pub fn "+name+r"\([^{}]+\{)"
        text,n = re.subn(pattern,lambda m:m[1]+"\n    let b=&b[..b.len().min(UNIT*SLOTS+1)];",text)
        assert n==1,name
    return forward(text, {
        "slots_version": """for window in super::format::windows(b) {
                k::outcome(k::sw_slots_version(window).unwrap())?;
            }
            Ok(())""",
        "change_header": """let n=bytes.len().min(16);
            k::outcome(k::sw_change_header(&mut bytes[..n],from,to).unwrap())""",
        "crc32_eight": """for part in super::format::windows(bytes) {
                c=!k::sw_crc_eight(!c,part).unwrap();
            }
            c""",
    })
