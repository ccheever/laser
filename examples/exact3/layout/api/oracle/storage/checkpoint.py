"""Supply exact continuations for long page histories in three-arm tests."""
from hashlib import sha256
import json
from pathlib import Path
import struct
import resource
from run import LASER, OUT, build, join, run
from storage.pages import tables, loans


def snapshot(wasm, commands, width, index, slots):
    path=OUT/"checkpoints.bin"
    run("node","oracle/storage/checkpoint.mjs",wasm,commands,path,str(width),str(index),str(slots))
    data=path.read_bytes()
    stride=(index+slots)*8
    assert len(data)%stride==0
    assert data[:stride]==bytes(stride)
    return [data[i:i+stride] for i in range(0,len(data),stride)]


def literal(data):
    return 'b"'+''.join(f'\\x{b:02x}' for b in data)+'"'


def cases(wasm, table, owner, width):
    assert len(table)%40==0 and set(table[::40])<={20,22,23,24,25,27,28,30}
    retiring=30 in table[::40]
    if retiring:
        assert table[::40].count(30)==1 and table[-40]==30
    commands=OUT/"checkpoint-commands.bin"
    commands.write_bytes(table)
    index,slots=loans(table)
    live=max(row[-1] for row in struct.iter_unpack("<IQQ5I",table))
    index=min(index,81+live*8)
    probe=snapshot(wasm,commands,len(table)//40,index,slots)
    # A final retirement resets the high water mark. Keep the whole
    # pool, including returned pages, through the last comparison.
    if not retiring:
        top=struct.unpack_from("<Q",probe[-1],6*8)[0]
        slots=min(slots,top+512)
    images=snapshot(wasm,commands,width,index,slots)
    assert images[-1]==probe[-1][:len(images[-1])]
    parts=[table[i:i+40*width] for i in range(0,len(table),40*width)]
    assert b"".join(parts)==table and len(images)==len(parts)+1
    print("owner",owner,"operations",len(table)//40,"parts",len(parts),"loans",index,slots,flush=True)
    for i,chunk in enumerate(parts):
        yield (f"fn test_la_page_owner_{owner}_{i}() -> u32:\n\tfacets no_gc, fuel\n"
               f"\tvar m: FixedArray[u64, {index}]=fixed_new()\n"
               f"\tvar slots: FixedArray[u64, {slots}]=fixed_new()\n"
               "\treturn la_pg_part(edit meta: m.as_mut_slice(), edit pool: slots.as_mut_slice(), "
               f"before: {literal(images[i])}, data: {literal(chunk)}, after: {literal(images[i+1])})\n")


def check(data, owners):
    assert sha256(data).hexdigest()==Path("oracle/storage/pages.sha256").read_text().strip()
    src=OUT/"checkpoint.lsrk"
    src.write_text(join(["oracle/storage/pages.lsrk","oracle/storage/checkpoint.lsrk"]))
    wasm=src.with_suffix(".wasm")
    build(src,"wasm32",["--force-all-checks","-o",wasm])
    result={}
    for owner,table in enumerate(tables(data)):
        if owner not in owners:
            continue
        path=OUT/f"owner_{owner}.lsrk"
        pending=cases(wasm,table,owner,owners[owner])
        count=0
        while True:
            tests=[]
            size=0
            for case in pending:
                tests.append(case)
                size+=len(case)
                if size>=16*1024*1024:
                    break
            if not tests:
                break
            path.write_text(src.read_text()+"\n"+"\n".join(tests))
            report=json.loads(run(LASER,"test",path,"--target=native64","--json",capture=True))
            assert report["ok"] and not report["failed"] and report["passed"]==len(tests)
            assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
            count+=report["passed"]
            print(owner,count,report,flush=True)
        assert count and count==(len(table)//40+owners[owner]-1)//owners[owner]
        result[owner]={"operations":len(table)//40,"batches":count}
    assert result.keys()==owners.keys()
    return result

def extend(data, directory):
    # The unmodified prefix still runs in the main replay. Count its
    # operations only once in the union of both passing tests.
    owners={12:4096,14:4096,17:4096,95:12000}
    prefixes=directory["prefix_operations"]
    assert owners.keys()<=prefixes.keys()
    completed=check(data,owners)
    extra=sum(row["operations"]-prefixes[key] for key,row in completed.items())
    operations=directory["three_arm_operations"]+extra
    assert operations<=directory["operations"]
    return {"checkpoints":completed,"unique_operations":operations,
            "complete_tables":directory["three_arm_complete_tables"]+len(completed),
            "prefix_only":sorted(prefixes.keys()-completed.keys())}


def long_test(path, fuel):
    # The largest input uses over 5 MiB of fixed arrays before
    # sanitizer red zones and call frames. Restore the caller's limit.
    soft, hard = resource.getrlimit(resource.RLIMIT_STACK)
    wanted = 64 * 1024 * 1024
    if hard != resource.RLIM_INFINITY:
        wanted = min(wanted, hard)
    grow = soft != resource.RLIM_INFINITY and soft < wanted
    if grow:
        resource.setrlimit(resource.RLIMIT_STACK, (wanted, hard))
    try:
        return json.loads(run(LASER, "test", path, "--target=native64",
                              "--pilot-fuel", str(fuel), "--json", capture=True))
    finally:
        if grow:
            resource.setrlimit(resource.RLIMIT_STACK, (soft, hard))


def whole_owners(data, directory):
    """Run each long history from the empty state, without a continuation."""
    assert sha256(data).hexdigest()==Path("oracle/storage/pages.sha256").read_text().strip()
    prefixes=directory["prefix_operations"]
    result={}
    source=join(["oracle/storage/pages.lsrk"])
    fuel=200_000_000
    for owner,table in enumerate(tables(data)):
        if owner not in prefixes:
            continue
        index,pool=loans(table)
        # One descriptor per simultaneously live page. A sliding window
        # can visit many more distinct pages than it holds at once.
        live=max(row[-1] for row in struct.iter_unpack("<IQQ5I",table))
        index=min(index,81+live*8)
        path=OUT/f"whole_owner_{owner}.lsrk"
        path.write_text(source+f"\nfn test_la_owner_{owner}() -> u32:\n"
                        "\tfacets no_gc, fuel\n"
                        f"\tvar m: FixedArray[u64, {index}]=fixed_new()\n"
                        f"\tvar slots: FixedArray[u64, {pool}]=fixed_new()\n"
                        "\treturn la_pages_replay(edit meta: m.as_mut_slice(), "
                        f"edit pool: slots.as_mut_slice(), data: {literal(table)})\n")
        report=long_test(path, fuel)
        assert report["ok"] and not report["failed"] and report["passed"]==1
        assert report["pilot_fuel"]==fuel and report["fuel_exhausted"]==0
        assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        result[owner]={"operations":len(table)//40,"report":report}
        print("whole owner",owner,len(table)//40,report,flush=True)
    assert result.keys()==prefixes.keys()
    total=directory["three_arm_operations"]-sum(prefixes.values())+sum(row["operations"] for row in result.values())
    complete=directory["three_arm_complete_tables"]+len(result)
    assert total==directory["operations"] and complete==directory["tables"]
    return {"owners":result,"unique_operations":total,"complete_tables":complete}
