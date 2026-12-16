"""Add trace taps in a disposable copy. Restore byte-identical tests before integration."""
import re, shutil
import page_trace, modules
from pathlib import Path

def harvest(run,work,crate,reference,record):
    src=crate/"src"
    def tap(file,needle,trace):
        p=src/file
        s=p.read_text()
        assert s.count(needle)==1,needle
        p.write_text(s.replace(needle,needle+'\n'+trace))
    try:
        page_trace.taps(tap)
        for source,extra in [("members/sweeps.rs","order"),("lib.rs","terminal_fixture"),("lib.rs","reload"),("lib.rs","reference_tables"),("polls.rs","modules"),("kept.rs","kept_probe"),("lib.rs","adapter/project"),("mutations.rs","queue"),("members.rs","family")]:
            with (src/source).open("a") as f:
                f.write(Path("oracle/"+extra+".rs").read_text())
        tap("members.rs","let touched = live.visited.borrow().len();",
            'println!("CDV member {size} {fail} {eager} {touched} {}",live.writes.get());')
        tap("mutations/tests.rs","let reads = data.refresh_reads.get();",
            'println!("CDV refresh {n} {seed} {reads} {}",changes.refresh[0]);')
        tap("mutations/tests.rs","assert_eq!(data.issued.len(), 10);",
            'println!("CDV batch 5 5 {} {} {:?}",data.issued.len(),data.cancelled.len(),data.cancelled);'+Path('oracle/tickets.rs').read_text())
        with (src/"mutations/due.rs").open("a") as f:
            f.write(Path("oracle/due.rs").read_text())
        log=run("cargo","test","--offline","--locked","--quiet","-p","exact-core-data","--lib","--","--nocapture","--test-threads=1",cwd=work)
    finally:
        shutil.copytree(reference/"src",src,dirs_exist_ok=True)
    traces=re.findall(r'CDV ([^\n]+)',log)
    record("oracle/state.txt","\n".join(traces)+"\n")
    from join import join
    return limited(join(["plan.lsrk","image.lsrk","views.lsrk","kept.lsrk"]))+replay(traces)

def replay(traces):
    out=[]
    def case(name,body):
        out.append(f"pub fn test_cd_{name}() -> bool:\n\t"+body+"\n")
    due=['var tree: Arena[CdDue]=arena_new(0)','if not cd_deadlines(edit tree:, rows: 3): return false']
    for i,row in enumerate(traces):
        op,*x=row.split()
        if op=='sends':
            case(f'sends_{i}', 'return cd_queue_case(mode: {}, n: {}, accepted: {}, active: {}, waiting: {}, released: {}, cancelled: {}, writers: {}, after: {})'.format(*x))
        if op=='member':
            case(f"member_{i}",'return cd_member_case(size: {}, fail_it: {}, eager: {}, expected: {}, writes: {})'.format(*x))
        if op=='refresh':
            case(f"refresh_{i}",'return cd_refresh_case(size: {}, seed: {}, expected: {}, target: {})'.format(*x))
        if op=='batch':
            tickets="".join("\\x%02x"%int(n) for n in re.findall(r'\d+',row.split("[")[1]))
            case("batch",'return cd_batch_case(repeats: {}, sends: {}, count: {}, cancels: {}, limit: 0, tickets: b"{}")'.format(*x[:4],tickets))
        if op=='due':
            j,at,k,index,a,t,d=re.findall(r'\d+',row)
            due.extend([f'if not cd_set_due(edit tree:, index: {j}, key: CdDue(at: {at}, tag: {k}, id: {index})): return false',
                        f'let b{i}=cd_first(tree)',f'if b{i}.at!={a} or b{i}.tag!={t} or b{i}.id!={d}: return false'])
    assert len(out)==28 and len(due)==29
    case("deadlines","\n\t".join(due+["return true"]))
    for op,names in [("order",["a","b","c"]),("reload",["count","first","second","queued"])]:
        row,=[r for r in traces if r.startswith(op+" ")]
        args=", ".join(f"{k}: {v}" for k,v in zip(names,row.split()[1:]))
        case(op,f"return cd_{op}_case({args})")
    ledger,=[r for r in traces if r.startswith("ledger ")]
    from json import loads
    states,releases,cancels=map(loads,re.findall(r'\[.*?\]',ledger))
    case('tickets','return cd_ledger_case(forged: {}, target: {}, spent: {}, count: {}, sequence: {}, states: {}, releases: {}, cancels: {})'.format(*ledger.split()[1:6],*map(modules.literal,[states,releases,cancels])))
    steps=["var rows: Arena[CdIdentity]=arena_new(0)","var order: Arena[CdPosition]=arena_new(0)"]
    for row in traces:
        if not row.startswith("family "): continue
        keys,ids=map(loads,re.findall(r'\[.*?\]',row))
        steps.append('if not cd_family_case(edit rows:, edit order:, keys: {}, ids: {}, size: {}, calls: {}, pending: {}, stale: {}): return false'.format(modules.literal(keys),modules.literal(ids),*row.split()[1:5]))
    assert len(steps)==7
    case('family',"\n\t".join(steps+["return true"]))
    page_trace.generate(traces,case)
    modules.generate(traces,case)
    modules.printed(traces,case)
    helpers=["swaps","cancellations","transitions","names","choice","third","regression","audit_limits","view_limits","plan_limits","storage_limits","guards","limits","evaluation","host","polls","reload","viewport","sweeps","boundaries","family",
             "queue","tickets","pages","state"]
    return "".join(Path(f"oracle/{name}.lsrk").read_text()+"\n" for name in helpers)+"".join(out)

def limited(program):
    # Compile test-only copies with one arena budgeted so allocation
    # failure can be forced deterministically, including during mutation.
    copies=[]
    for name,arena in [('cd_stand_in_fits','stack'),('cd_same_type','pairs'),('cd_conforms','maxima')]:
        body=re.search(r'(?m)^pub fn '+name+r'\(.*\n(?:\t.*\n)+',program)[0]
        old=re.search(r'var '+arena+r': Arena\[\w+\]=arena_new\(0\)',body)[0]
        body=body.replace(old,old.replace('(0)','(budget)'))
        copies.append(body.replace('pub fn '+name+'(', 'fn '+name+'_limited(').replace(') -> bool:',', budget: u32) -> bool:',1))
    # Instrument the real scanner at its last addition. Advancing past
    # the final byte would overflow at a u32::MAX input length.
    if 'pub fn cd_forbids_keep(' in program:
        body=re.search(r'(?m)^pub fn cd_forbids_keep\(.*\n(?:\t.*\n)+',program)[0]
        assert body.count('start=end+1')==1
        copies.append(body.replace('pub fn cd_forbids_keep(', 'fn cd_forbids_keep_limited(')
                      .replace('start=end+1','if end>=value.len: return CD_NONE\n\t\tstart=end+1'))
    # Observe references just before the private arenas go out of scope.
    body=re.search(r'(?m)^pub fn cd_collect_projection\(.*\n(?:\t.*\n)+',program)[0]
    body=body.replace('pub fn cd_collect_projection(', 'fn cd_collect_projection_limited(')
    copies.append(body.replace('return bytes.len','if plan_values_live(slots:, v: flat): return 0\n\treturn bytes.len'))
    return '\n'.join(copies)
