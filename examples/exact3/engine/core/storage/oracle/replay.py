"""Replay fresh answers in K, then run long cases through emitted bindings."""
from pathlib import Path
from paged import check_paged
import os, json, subprocess, hashlib, platform, sys

src = Path(os.environ["CORE"])
group = src/"storage"
sys.path.insert(0, str(src/"oracle"))
from join import k_source  # noqa: E402
laser = os.environ["LASER"]
pin_file=Path(os.environ.get("KPORT","."))/"compiler-pin"
def pin():
    if pin_file.is_file(): return pin_file.read_text().strip()
    return os.environ.get("LASER_PIN") or "sha256:"+hashlib.sha256(Path(laser).read_bytes()).hexdigest()

cases = [
    ("word_pool", "pool", "full_pool"),
    ("shared", "pool", "full_pool"),
    ("retention", "retention", "retention"),
    ("directory", "short_directory", "directory"),
    ("ordered", "short_ordered", "ordered"),
    ("cost", "cost", "full_cost"),
    ("wire", "wire", "wire"),
    ("index", "index", "index"),
    ("table", "table", "full_table"),
]
seeds = [
    ("word_pool", "if pool.id!=0 or id==0:", "if pool.id!=0:"),
    ("word_pool", "if h.slot==CORE_NO_SLOT: return 0", "if false: return 0"),
    ("word_pool", "pool:, edit cells:, h: core_pool_token_handle(token), value:)", "pool:, edit cells:, h: core_pool_token_handle(token), value: 0)", "word_pool_misuse"),
    ("shared", "slot>=CORE_SLOT_LIMIT", "slot>=128"),
    ("shared", "pool.free=h.slot", "pool.free=CORE_NO_SLOT"),
    ("shared", "pool.reclaims+=1", "pool.reclaims+=2"),
    ("retention", "pool.live==0 and", "pool.live!=0 and"),
    ("retention", "*24>65536", "*24>65544"),
    ("directory", "node.refs+=1", "node.refs+=2"),
    ("directory", "nodes[owned-1]=leaf", "nodes[owned-1]=node"),
    ("directory", "16+(15-i)", "16+i"),
    ("directory", "walk.released%16==0", "walk.released%15==0"),
    ("ordered", "node.key>=start", "node.key>start"),
    ("ordered", "l>r+1", "l>r+2"),
    ("ordered", "tree.len-=1", "tree.len-=0"),
    ("cost", "node.key)!=id: count+=1", "node.key)!=id: count+=2"),
    ("wire", "f.id<=last", "f.id<last"),
    ("wire", "size>f.max_len", "size>=f.max_len"),
    ("wire", "f.offset%4==0", "f.offset%1==0"),
    ("wire", "bytes[at]>1", "bytes[at]>2"),
    ("wire", "if tag==5 and base_validate(bytes.", "if tag==0 and base_validate(bytes."),
    ("wire", "bytes[start+end]!=0", "bytes[start+end]>255"),
    ("wire", "dst[p+2]=as_u8(tag)", "dst[p+2]=0"),
    ("wire", "codec.fields_decoded+=as_u64(n)", "codec.fields_decoded+=0"),
    ("index", "index.work+=1+as_u64", "index.work+=2+as_u64"),
    ("index", "key:)!=0: return CORE_MALFORMED_RECORD", "key:)!=0: return CORE_ALLOCATION_REFUSED"),
    ("index", "keys.at(entry.offset+i)!=key[i]", "false", "index_collision"),
    ("index", "result.entry=id", "result.entry=0", "index_collision"),
    ("index", "entry.refs+=1", "entry.refs+=2"),
    ("table", "rows[offset+i]=bytes[i]\n\treturn 0\n\nfn core_byte_table_erase", "rows[offset+i]=0\n\treturn 0\n\nfn core_byte_table_erase"),
    ("table", "dst[mark+2]=1", "dst[mark+2]=0"),
    ("table", "dst[i]=rows.at(offset+i)", "dst[i]=0"),
    ("table", "(align&(align-1))!=0", "align==0"),
    ("shared", "h.pool!=pool.id or h.slot>=pool.issued", "h.slot>=pool.issued", "pool_invalid_handle"),
    ("table", "desc.row_size>65535", "desc.row_size>=65535", "table_desc_limits"),
    ("table", "if not core_storage_fits(mark:, size: stride):", "if false:", "table_invalid_ops"),
    ("table", "if removed.status!=0: return removed.status", "if true: return removed.status", "table_invalid_ops"),
    ("wire", "size>4294967295-f.offset", "false", "wire_descriptor_limits"),
    ("wire", "desc.version>65535 or n>65535", "desc.version>65535 or n>=65535", "wire_count_limit"),
    ("shared", "cells.len>slot:", "cells.len>slot+1:", "shared_budget"),
    ("directory", "if node.refs>1:", "if node.refs>2:", "dir_shared_release"),
    ("directory", "if node.key==key: return CoreColumnRead", "if true: return CoreColumnRead", "dir_remove_budget"),
    ("directory", "links.len>mark:", "links.len>mark+1:", "dir_budget"),
    ("ordered", "CoreOrderedChange(ok: false", "CoreOrderedChange(ok: true", "ordered_budget"),
    ("wire", "result.pop()\n\t\t\treturn CORE_ALLOCATION_REFUSED", "result.pop()\n\t\t\treturn CORE_MALFORMED_RECORD", "wire_budget"),
    ("wire", "result.len>mark:", "result.len>mark+1:", "wire_rollback"),
    ("wire", "result.len>mark:", "result.len>0:", "wire_rollback"),
    ("index", "if tail.next==0: break", "if true: break", "index_prefixes"),
    ("index", "status: CORE_ALLOCATION_REFUSED, present: false", "status: CORE_ALLOCATION_REFUSED, present: true", "index_erase_refused"),
    ("index", "keys.len>mark:", "keys.len>mark+1:", "index_budget"),
    ("table", "dst.len>mark:", "dst.len>mark+1:", "table_budget"),
]
source = "\n".join([k_source("types"), *(p.read_text() for p in [
    src/"vendor/base/text.lsrk",
    *(group/p for p in (group/"join.txt").read_text().splitlines()),
])])
info = {
    "compiler_pin": pin(),
    "exact3_pin": os.environ.get("EXACT3_PIN","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
    "host": {"rust": subprocess.check_output([os.environ["RUSTC"],"--version"],text=True).strip(),
             "system": platform.platform()},
    "inputs": {}, "mutations": [],
    "production_sha256": hashlib.sha256(source.encode()).hexdigest(),
    "command": "bash storage/check.sh",
    "verify": "$LASER verify store.lsrk --target=native64 --lean --json",
    "replay": "$LASER test store.lsrk --target=native64 --json",
    "full_inputs": "native emitted bindings",
    "three_arm_inputs": [],
}

def replay_case(stem, key, suffix=""):
    blob = Path(key+".bin").read_bytes()
    literal = "".join(map(r"\x{:02x}".format, blob))
    name = (stem+suffix).upper()
    if key not in info["three_arm_inputs"]:
        info["three_arm_inputs"].append(key)
    return (f'const STORE_{name}: Slice[u8]=b"{literal}"\n'
            f'pub fn test_core_storage_{stem}{suffix}() -> bool:\n\tfacets no_gc, fuel\n'
            f'\treturn core_replay_{stem}(STORE_{name})\n')


bindings = ['mod k { include!("native/store.rs"); }', "fn main() {"]
tests = ""
fragments = {}
for stem, small, full in cases:
    start = len(tests)
    if stem != "cost":
        tests += (group/"oracle"/(stem+"_tests.lsrk")).read_text()+"\n"
    tests += replay_case(stem, small)
    fragments[stem] = tests[start:]
    # Each mutation keeps its focused 96-key control. The normal replay
    # also exercises the full Rust input and release trace on all arms.
    if stem == "directory":
        tests += replay_case(stem, full, "_full")
    for key in dict.fromkeys((small, full)):
        buf = Path(key+".bin").read_bytes()
        info["inputs"][key] = dict(bytes=len(buf), sha256=hashlib.sha256(buf).hexdigest())
        bindings.append(f'assert_eq!(k::core_replay_{stem}(&std::fs::read("{key}.bin").unwrap()), Ok(true), "{key}");')
        bindings.append(f'println!("{key} {len(buf)} bytes matched");')
Path("driver.rs").write_text("\n".join(bindings+["}"]))
Path("store.lsrk").write_text(source+tests)
report = json.loads(subprocess.check_output([laser, "verify", "store.lsrk", "--target=native64", "--lean", "--json"]))
assert report["ok"] and report["lean_certify_ok"]
info["lean"] = {k:report[k] for k in ("lean_total_sites","lean_approved_sites")}
print(info["lean"])
subprocess.run([laser,"build","store.lsrk","--release","--lean","--target=native64","--emit-abi","native"],check=True)
subprocess.run(["clang","-std=c11","-O3","-ffp-contract=off","-c","native/store.c","-o","store.o"],check=True)
subprocess.run([os.environ["RUSTC"],"--edition=2021","-C","opt-level=3","-C","panic=abort","-C","link-arg=store.o","driver.rs"],check=True)
subprocess.run(["./driver"],check=True)
cmd = [laser,"test","store.lsrk","--target=native64"]
result = json.loads(subprocess.check_output([*cmd,"--json"]))
assert result["ok"] and result["arms"] == ["native-o3","native-asan-ubsan","pilot"]
info["tests"] = {k:result[k] for k in ["passed","failed","arms"]}
print(info["tests"])
controls = set()
for stem, before, after, *test in seeds:
    module = "ordered" if stem == "cost" else stem
    implementation = "shared" if module == "retention" else module
    source = k_source("types") + (group/(implementation+".lsrk")).read_text()
    if module == "word_pool": source = (group/"shared.lsrk").read_text()+source
    if module == "wire": source = (src/"vendor/base/text.lsrk").read_text()+source
    if module in {"index","table"}:
        deps = ["directory"] + (["index"] if module == "table" else [])
        source = "".join((group/(name+".lsrk")).read_text() for name in deps)+source
    tests = fragments[module]
    if module == "ordered": tests += fragments["cost"]
    if module not in controls:
        Path("store.lsrk").write_text(source+tests)
        control = json.loads(subprocess.check_output([*cmd,"--json"]))
        assert control["ok"] and control["arms"] == result["arms"]
        controls.add(module)
    assert source.count(before)==1, before
    Path("store.lsrk").write_text(source.replace(before,after)+tests)
    r = subprocess.run(cmd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    expected = "test_core_"+(test[0] if test else "storage_"+stem)
    assert r.returncode and f"FAIL {expected}:" in r.stdout and "3-arm parity" in r.stdout, r.stdout[:1200]
    assert "FuelExhausted" not in r.stdout
    print(expected, repr(before), "rejected")
    info["mutations"].append(dict(test=expected,before=before,after=after))
info["paged"]=check_paged(src, group)
assert info["compiler_pin"]==pin(), "compiler changed during this run"
(group/"evidence.json").write_text(json.dumps(info,indent=2)+"\n")
