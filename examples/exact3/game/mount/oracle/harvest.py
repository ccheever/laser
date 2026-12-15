from pathlib import Path
def ledger(root,tmp,tree,run,flags):
    # Compile the original private Ledger in a module. Only instrument its caller.
    m=tree/"game/mount"
    laws=(m/"tests/ledger/mod.rs").read_text()
    laws=laws[laws.index("// Resolve"):].replace("#[test]","")
    laws=laws.replace("let mut rng", "let mut ops=Vec::new(); let mut rng").replace(
        "continue;", "ops.push(0); continue;").replace(
        "history.push", "ops.push(1); history.push").replace(
        "let (id, outcome) = due.swap_remove(i);", """let last=id;
        let (id, outcome) = due.swap_remove(i);
        ops.push(((last-id.0+1)*4) as u8+match outcome {Presented{..}=>3,NotReported=>1,PresentSkipped=>2});""")
    # The law inspects private fields, so compile it as a child of stock.
    laws=laws.replace("let mut actual:", "observe(seed,&ops,&ledger,&readings); let mut actual:")
    laws=laws.replace("assert_eq!(seen,", 'println!("partial {} {} {} {}",seen[0].0.0,seen[0].1.0,ledger.accepted[0].0,ledger.accepted[1].0); assert_eq!(seen,')
    (tmp/"stock.rs").write_text((m/"src/ledger.rs").read_text()+'\nmod capture { use super::*; use crate::{observe,FrameClock,TargetKind};\n'+laws.replace("fn generated_","pub(crate) fn generated_").replace("fn partial_","pub(crate) fn partial_")+"}\npub(crate) use capture::*;")
    (tmp/"ledger.rs").write_text((root/"oracle/ledger.rs").read_text())
    run("rustc","--edition=2021","-Awarnings","-O","ledger.rs",*flags)
    return run("./ledger")

def ledger_cases(path):
    yield (path/"ledger.lsrk").read_text()
    for line in (path/"ledger.txt").read_text().splitlines():
        if line.startswith("partial"):
            _,stamp,shown,x,y=line.split()
            yield f"""pub fn test_gm_partial() -> bool:
	facets fuel
	var s: FixedArray[u64, 1728]=fixed_new()
	let a=gm_accept(edit s: s.as_mut_slice(), stamp: 300)
	let b=gm_accept(edit s: s.as_mut_slice(), stamp: 100)
	let c=gm_accept(edit s: s.as_mut_slice(), stamp: 200)
	let d=gm_admit(edit s: s.as_mut_slice(), n: 1)
	let e=gm_picture(edit s: s.as_mut_slice(), id: 1, began: 300, target: 316, period: 16, kind: 0, command: 1, surface: 1)
	let f=gm_commit(edit s: s.as_mut_slice(), id: 1, expiry: 18446744073709551615)
	if not gm_answer(edit s: s.as_mut_slice(), id: 1, grade: 3, at: 400): return false
	return s[GM_PAIRS]=={stamp} and s[GM_MEASURED]=={shown} and s[320]=={x} and s[321]=={y}
"""
        else:
            seed,h,data=line.split()
            literal=''.join('\\x%02x'%x for x in bytes.fromhex(data))
            yield f'pub fn test_gm_seed{seed}() -> bool:\n\tfacets fuel\n\treturn gm_replay(b"{literal}")=={h}\n'
