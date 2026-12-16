TARGETS=["--lib","--test","native_views","--test","defect_control_writer_parity"]
WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=524288"]
NAMES={"split_payload":"split","decode_native_views_tail":"decode","live_native_view_payload":"payload",
       "rev_touches_native_view_paths":"touches","collect_native_view_flag_updates":"collect",
       "record_native_view_path_flags":"record","encode_native_views_tail":"encode"}

def module(pkg,name,file):
    (pkg/f"src/ah_nv_{name}.rs").write_text(file.read_text())
    with (pkg/"src/lib.rs").open("a") as out:
        out.write(f"\nmod ah_nv_{name};\n")

def extra(pkg,oracle):
    with (pkg/"src/native_views_tests.rs").open("a") as out:
        out.write("\n"+(oracle/"paths.rs").read_text())
    with (pkg/"src/native_views.rs").open("a") as out:
        out.write("\n"+(oracle/"boundaries.rs").read_text())

def prepare(pkg,oracle):
    module(pkg,"index",oracle/"original_index.rs")
    module(pkg,"loan",oracle/"adapter/loan.rs")
    module(pkg,"answers",oracle/"answers.rs")
    p=pkg/"src/native_views.rs"
    s=p.read_text()
    # Keep a private, uninstrumented copy of the exact writer and walk.
    # This avoids tracing millions of inner calls while collecting new
    # state sequences. The public capture wrappers remain unchanged.
    stock=s[:s.index("#[cfg(test)]")].replace("#[no_mangle]","")
    tests=(pkg/"src/native_views_tests.rs").read_text()
    for function in ["compile_map_plan","make_incremental_rev"]:
        i=tests.index("fn "+function+"(")
        stock+="\npub(crate) "+tests[i:tests.index("\n}",i)+2]+"\n"
    stock+="use exact_scene::Header;\n"
    (pkg/"src/ah_nv_stock.rs").write_text(stock)
    with (pkg/"src/lib.rs").open("a") as out:
        out.write("\n#[cfg(test)] mod ah_nv_stock;\n")
    for name,alias in NAMES.items():
        assert s.count("fn "+name)==1
        s=s.replace("fn "+name,"fn original_"+alias)
    p.write_text(s+"\n"+(oracle/"trace.rs").read_text())
    extra(pkg,oracle)
    return TARGETS

def trace_counts(work):
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    unique=sorted(set(rows))
    p.write_text("\n".join(unique)+"\n")
    return dict(observed=len(rows),unique=len(unique))

def install(pkg,oracle):
    module(pkg,"index",oracle.parents[1]/"shared/oracle/live.rs")
    with (pkg/"src/ah_nv_index.rs").open("a") as out:
        out.write("\n"+(oracle/"adapter/index.rs").read_text())
    path=pkg/"src/lib.rs"
    s=path.read_text()
    for name,old,new in [("live_native_views","BTreeSet<u32>","Live"),("live_native_view_flags","BTreeMap<u32, (bool, bool)>","Flags")]:
        s=s.replace(name+": "+old+",",name+": ah_nv_index::"+new+",")
        s=s.replace(name+": "+old.split("<")[0]+"::new(),",name+": ah_nv_index::"+new+("::new()," if new=="Live" else "::default(),"))
        assert s.count(name+": ah_nv_index::"+new)==2
    path.write_text(s)
    module(pkg,"loan",oracle/"adapter/loan.rs")
    p=pkg/"src/native_views.rs"
    s=p.read_text()
    p.write_text(s[:s.index("/// Split a")]+(oracle/"adapter/views.rs").read_text()+"\n"+s[s.index("#[cfg(test)]"):])
    controls = {
        "ah_index_count":("u32::MAX","exact_android","ah_view_paths_remember_cover"),
        "ah_index_key":("u64::MAX","exact_android","ah_view_paths_remember_cover"),
        "ah_live_has":("false","exact_android","ah_view_paths_remember_cover"),
        "ah_live_reset":("false","exact_android","ah_view_paths_remember_cover"),
        "ah_path_mark":("0","exact_android","ah_view_paths_remember_cover"),
        "ah_path_publish":("0","exact_android","ah_view_paths_remember_cover"),
        "ah_path_reset":("false","exact_android","ah_view_paths_remember_cover"),
        "ah_path_live":("0","exact_android","ah_view_paths_remember_cover"),
        "ah_live_publish":("true","exact_android","ah_view_paths_remember_cover"),
        "ah_live_index":("0","native_views","native_view_mounts_updates"),
        "ah_jni_ExactNativeViewHost_nativeCapability":("0","exact_android","ah_view_boundary"),
        "ah_nv_split":("0","exact_android","ah_view_boundary"),
        "ah_native_views_decode_native_views_tail":("0","native_views","native_view_mounts_updates"),
        "ah_nv_payload":("false","exact_android","payload_only_retirement"),
        "ah_nv_touches":("false","exact_android","rev_touches_native"),
        "ah_nv_paths":("0","exact_android","ah_view_paths_remember_cover"),
        "ah_nv_encode":("0","native_views","native_view_mounts_updates"),
    }

    import re
    calls=set()
    for unit in ("native_views","ah_nv_index","ah_nv_loan"):
        body=(pkg/f"src/{unit}.rs").read_text()
        calls.update(re.findall(r"\b(?:ah_k|k)::(ah_\w+)\(",body))
    assert calls==set(controls),(calls-set(controls),set(controls)-calls)
    return controls

CHANGES=[
    ("0x45584e56","0x45584e57"),
    ("if i+1==s.len: return as_u64(i)","if i+1==s.len: return 0"),
    ("s[4]>1","s[4]>=1"),
    ("if keys[order[i]]==keys[order[i-1]]","if keys[order[i]]!=keys[order[i-1]]"),
    ("if p!=s.len: return 0","if p>s.len: return 0"),
    ("if x[p+6]!=0: return 5","if x[p+6]!=0: return 7"),
    ("if j==n or (work[j]&8)!=0","if j==n or (work[j]&8)==0"),
    ("if x[7]!=0 or x[8]!=0","if x[7]==0 or x[8]!=0"),
    ("if force:","if not force:"),
    ("dst[at]=123","dst[at]=125"),
    ("if work[i]==4: remove+=1","if work[i]==4: remove+=2"),
    ("if whole: dst[4]=1","if whole: dst[4]=0"),
]
