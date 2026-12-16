from pathlib import Path
import re
import json

WRITERS = {
    "computed":"layout_computed",
    "catalog":"bake_catalog_entry",
    "fragments":"layout_fragments",
    "members":"tree_members_entry",
    "memo":"bake_memo_entry",
    "text_leaf":"layout_text",
    "turn":"bake_turn",
    "live":"bake_live",
    "projection":"bake_projection",
    "batch":"bake_batch",
    "flags":"bake_flags",
    "leases":"bake_leases",
    "leaf":"layout_leaf",
    "slot":"tree_slot",
    'resource':'bake_read',
    'frames': 'tree_frames', 'scope':'bake_scope', 'dimension':'layout_dimension',
    'preorder':'bake_preorder_ids','request':'lint_request','finite':'bake_check_finite_args',
    'schedule':'bake_schedule','closure':'bake_store_closure','measure':'layout_measure',
    'tree':'tree_builder_new','lint':'lint_at','facts':'host_fact_answer','page':'page_answer',
    'clock':'resources_reading_clock','ready':'bake_deps_ready','store':'bake_reads_store',
    'midi':'midi_shape','activities':'activities_shape',
}

def bind(work,oracle,run):
    exports=run(2,'bridge',['python3',oracle/'adapter/bind.py']).split()
    assert set(exports)=={'cli_'+v for v in WRITERS.values()}
    names=['']*len(exports)
    code='fn writer(name:&str)->(usize,Writer){match name{\n'
    for k,v in WRITERS.items():
        i=exports.index('cli_'+v)
        names[i]=k
        code+=f'"{k}"=>({i},cli_k::cli_{v}),\n'
    code+='_=>panic!("unknown operation")}}\n'
    code+=f'static COUNTS:[AtomicUsize;{len(names)}]=[const {{AtomicUsize::new(0)}};{len(names)}];\n'
    code+='fn print_counts(min:usize){for (i,name) in '+json.dumps(names)+'''.iter().enumerate(){
        let n=COUNTS[i].load(Ordering::Relaxed);
        assert!(n>=min,"missing {name}");println!("checked {name} {n}");
    }}
'''
    (work/'writers.rs').write_text(code)
    run(2,'probe_bindings',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib',
                           '-O','--cfg','seed_missing_k','bridge.rs','-L','native=.','-l','static=bake','-o','libprobe.rlib'])
    return names

def guard_tests(run):
    ws=list(map(int,run(2,'unicode',['./harvest','space']).splitlines()))
    tests=[]
    for base in range(0,0x110000,16384):
        tests.append(f'''pub fn test_cli_white_{base}() -> bool:
	facets fuel
	for cp in {base}..<{base+16384}:
		let wanted={ ' or '.join(f'cp=={cp}' for cp in ws if base<=cp<base+16384) or 'false' }
		if cli_fact_space(cp)!=wanted: return false
	return true

''')
    return ''.join(tests)
