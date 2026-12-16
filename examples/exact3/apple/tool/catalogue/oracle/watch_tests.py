"""Compare OS request sequences, first changes and close order on three watch policies."""
from pathlib import Path
import json,os,shutil,subprocess
from recipe_tests import literal
from projections import selected

vectors=Path(__file__).resolve().parent/"watch_vectors.jsonl"


def providers():
    return "\n".join(selected(Path("../shared/"+file+".lsrk").read_text(),names) for file,names in [
        ("dir_watch","AtDirWatch at_dir_watch_new at_dir_watch_attach at_dir_watch_poll at_dir_watch_close"),
        ("watched_directory","AtWatchedDir at_watched_dir_new at_watched_dir_changed"),
        ("watched_symlink","AtWatchedSymlink at_watched_link_new at_watched_link_changed")])


def inputs(platform):
    for mode in ("ok","stat","gone-stat","dev","ino"):
        yield mode,"dir"
    for mode in ("ok","lstat","target","gone-lstat","gone-target","dev","ino","sec","ns","type","target-change","alias"):
        yield mode,"link"
    for mode in ("ok","dev","sec"):
        yield mode,"both"
    if platform:
        for mode in ("nul","poll","empty","retry","unknown","rename","delete","ignore","noise"):
            yield mode,"dir"
        for mode in (["kqueue","open","cloexec","register"] if platform==1 else ["inotify","add"]):
            yield mode,"dir"


def harvest(work):
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    s=src[src.index("struct DirWatch {"):src.index("/// The files a resident key reads")]
    s=s.replace('target_os = "macos"','darwin_watch').replace('target_os = "linux"','linux_watch')
    s=s.replace("std::io::Error::last_os_error()","last_error()")
    (work/"watch_original.rs").write_text(s)
    shutil.copyfile(Path(__file__).with_name("watch_reference.rs"),work/"watch_reference.rs")
    rows=[]
    for platform,cfg in enumerate(["fallback","darwin_watch","linux_watch"]):
        exe=work/("watch_"+cfg)
        subprocess.run(["rustc","--edition=2021","--cfg",cfg,"watch_reference.rs","-o",exe],cwd=work,check=True)
        for mode,role in inputs(platform):
            trace=subprocess.check_output([exe,mode,role],cwd=work,text=True).splitlines()
            rows.append(json.dumps([platform,mode,role,trace]))
    return "".join(s+"\n" for s in rows)


def truth(flag):return str(bool(flag)).lower()


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        platform,mode,role,events=json.loads(line)
        last=events.pop()
        code=[f"pub fn test_at_watch_{i}() -> bool:","\tfacets fuel",
              f"\tvar owner=at_dir_watch_new(platform: {platform}, entries: 0, symlinks: 1)"]
        def check(expr):code.append("\tif "+expr+": return false")
        def take(key):
            event=events.pop(0)
            assert event==key,(key,event,mode,role,platform)
        attached=False
        registered=0
        stored=0
        error=last.startswith("error ")
        paths=["/a","//a/./","/b","/c"]
        for link in ([False,True] if role=="both" else [role=="link"]):
            for idx,p in enumerate(paths if mode!="nul" else ["/bad\0dir"]):
                seen=idx==1
                def step(phase,action,ok=True):
                    check(f"at_watch_install(phase: {phase}, platform: {platform}, link: {truth(link)}, seen: {truth(seen)}, attached: {truth(attached)}, ok: {truth(ok)})!={action}")
                if idx:
                    check(f'at_watch_equal(path: {literal(p.encode())}, saved: b"/a")!={truth(seen)}')
                step(0,1 if seen else 2 if link else 4)
                if seen:continue
                if link:
                    take("lstat "+p)
                    if mode=="lstat":
                        step(2,15,False)
                        break
                    step(2,3)
                    take("target "+p)
                    if mode=="target":
                        step(3,15,False)
                        break
                    step(3,13)
                    stored+=1
                    continue
                take("stat "+p)
                if mode=="stat":
                    step(4,15,False)
                    break
                step(4,14 if not platform else 8 if attached else 5 if platform==1 else 7)
                if platform:
                    if not attached:
                        label="kqueue" if platform==1 else "inotify"
                        take(label)
                        if mode==label:
                            step(5 if platform==1 else 7,15,False)
                            break
                        check("not at_dir_watch_attach(edit row: owner, queue: 5)")
                        attached=True
                        if platform==1:
                            step(5,6)
                            take("cloexec")
                            step(6,8,mode!="cloexec")
                        else: step(7,8)
                    if mode=="nul":
                        step(8,16,False)
                        code.append("\tvar msg: FixedArray[u8,32]=fixed_new()")
                        text=last[6:].encode()
                        check(f"at_watch_message(edit dst: msg.as_mut_slice())!={len(text)} or not msg.as_slice().eq_at(0,{literal(text)})")
                        break
                    if platform==1:
                        step(8,9)
                        take("open")
                        if mode=="open":
                            step(9,15,False)
                            break
                        step(9,10)
                        take("register")
                        if mode=="register":
                            step(10,12,False)
                            take("close 10")
                            step(12,15)
                            break
                        step(10,14)
                    else:
                        step(8,11)
                        take("add")
                        if mode=="add":
                            step(11,15,False)
                            break
                        step(11,14)
                registered+=1
        if events and events[0]=="check":
            take("check")
            for j in range(registered):
                code.append(f"\tvar d{j}=at_watched_dir_new(path: {j}, token: {10+j}, dev: 1, ino: 2)")
            polls=0
            while events and events[0]=="poll":
                take("poll")
                mask={"ignore":32768,"delete":1024,"noise":64,"rename":2048,"unknown":2048}.get(mode,0)
                count=1 if not polls and mask else 0
                errno={"poll":5,"retry":4,"empty":11}.get(mode,0) if not polls else 0
                want=2 if count else 1 if errno==4 else 3 if error else 0
                check(f"at_dir_watch_poll(row: owner, error: {errno}, count: {count})!={want}")
                if count:
                    token=99 if mode=="unknown" else 11
                    for j in range(registered):
                        matched=token==10+j and (platform==1 or mode!="noise")
                        check(f"at_watch_event(platform: {platform}, mask: {mask}, token: {token}, edit row: d{j})!={truth(matched)}")
                        if matched:break
                polls+=1
            if not error:
                code.extend(["\tvar pos: FixedArray[u32,1]=fixed_new()","\tpos[0]=42"])
                def advance(phase,change,next_,index=None):
                    check(f"at_watch_next(phase: {phase}, dirs: {registered}, links: {stored}, changed: {change}, edit cursor: pos.as_mut_slice())!={next_}"+(f" or pos[0]!={index}" if index is not None else ""))
                advance(0,"false",1 if registered else 2,0)
                for j in range(registered):
                    hit=last=="changed /b" and j==1 and mode!="sec"
                    stat=events and events[0]==f"stat /{chr(97+j)}"
                    check(f"at_watch_stat(row: d{j})!={truth(stat)}")
                    if stat:events.pop(0)
                    dev="18446744073709551615" if j==1 and mode=="dev" else "1"
                    ino=int(not(j==1 and mode=="ino"))*2
                    found=not (j==1 and mode=="gone-stat")
                    change=f"at_watched_dir_changed(row: d{j}, found: {truth(found)}, dev: {dev}, ino: {ino})"
                    advance(1,change,3 if hit else 1 if j+1<registered else 2 if stored else 5,
                            j if hit else j+1 if j+1<registered else 0 if stored else None)
                    if hit:break
                if last!="changed /b" or not registered or mode=="sec":
                    for j in range(stored):
                        take(f"lstat /{chr(97+j)}")
                        take(f"target /{chr(97+j)}")
                        bad=mode if j==1 else ""
                        dev="18446744073709551615" if bad=="dev" else "1"
                        ino=0 if bad=="ino" else 2
                        sec="-3" if bad=="sec" else "3"
                        ns=5 if bad=="ns" else 4
                        target=b"/to/other" if bad=="target-change" else b"/to//./dir" if bad=="alias" else b"/to/dir"
                        code.append(f"\tlet s{j}=at_watched_link_new(path: {j}, dev: 1, ino: 2, ctime: 3, ctime_nsec: 4, target: 0)")
                        code.append(f"\tlet t{j}=at_watched_link_new(path: {j}, dev: {dev}, ino: {ino}, ctime: {sec}, ctime_nsec: {ns}, target: 0)")
                        change=f'at_watch_target(row: s{j}, after: t{j}, meta: {truth(bad!="gone-lstat")}, symlink: {truth(bad!="type")}, read: {truth(bad!="gone-target")}, saved: b"/to/dir", observed: {literal(target)})'
                        hit=last=="changed /b" and j==1
                        advance(2,change,4 if hit else 2 if j+1<stored else 5,j if hit else j+1 if j+1<stored else None)
                        if hit:break
                assert last in ["changed /b","clean"]
        else:assert error
        code.append("\tvar tokens: FixedArray[u32,3]=fixed_new()")
        for j in range(registered):code.append(f"\ttokens[{j}]={10+j}")
        for close in events+["close 4294967295"]:
            assert close.startswith("close ")
            check(f"at_dir_watch_close(edit row: owner, handles: tokens.as_mut_slice().take_mut({registered}))!={close.split()[1]}")
        yield "\n".join(code)+"\n\treturn true\n"
    yield '''pub fn test_at_watch_protocol() -> bool:
	facets fuel
	var cursor: FixedArray[u32,1]=fixed_new()
	if at_watch_next(phase: 0, dirs: 0, links: 0, changed: false, edit cursor: cursor.as_mut_slice())!=5: return false
	if at_watch_next(phase: 0, dirs: 0, links: 0, changed: false, edit cursor: cursor.as_mut_slice().take_mut(0))!=0: return false
	cursor[0]=4294967295
	if at_watch_next(phase: 1, dirs: 0, links: 0, changed: false, edit cursor: cursor.as_mut_slice())!=0: return false
	if at_watch_next(phase: 3, dirs: 0, links: 0, changed: false, edit cursor: cursor.as_mut_slice())!=0: return false
	var row=at_watched_dir_new(path: 0, token: 8, dev: 0, ino: 0)
	if at_watch_event(platform: 0, mask: 2048, token: 8, edit row:) or row.changed!=0: return false
	for i in 0..<32:
		let bit: u32=1<<i
		if at_watch_event(platform: 2, mask: bit, token: 8, edit row:)!=(i==10 or i==11 or i==15): return false
	if at_watch_equal(path: b"/a/b", saved: b"/a"): return false
	return at_watch_install(phase: 13, platform: 1, link: false, seen: false, attached: true, ok: true)==0
'''
    yield '''pub fn test_at_watch_exact_target() -> bool:
	facets fuel
	var row=at_watched_dir_new(path: 0, token: 5, dev: 1, ino: 2)
	if not at_watch_event(platform: 1, mask: 0, token: 5, edit row:) or row.changed!=1: return false
	var pos: FixedArray[u32,1]=fixed_new()
	if at_watch_next(phase: 3, dirs: 2, links: 2, changed: false, edit cursor: pos.as_mut_slice())!=0: return false
	let link=at_watched_link_new(path: 0, dev: 1, ino: 2, ctime: 3, ctime_nsec: 4, target: 0)
	return at_watch_target(row: link, after: link, meta: true, symlink: true, read: true, saved: b"/p", observed: b"/p/q")
'''


def linked_traces(work, abi, library):
    """Compare the uninstrumented K cursor against each original request trace."""
    work.mkdir(exist_ok=True,parents=True)
    here=Path(__file__).resolve().parent
    harness=(here/"watch_reference.rs").read_text()
    bridge='#[path='+json.dumps(str(abi.resolve()))+'] mod at_bridge;\n'
    # The scripted OS supplies ErrorKind without an errno. Give the shim
    # the matching platform error numbers for the same scripted responses.
    harness+="""
fn mock_errno(e:&std::io::Error) -> Option<i32> {
    Some(match e.kind() {
        io::ErrorKind::Interrupted=>4,
        io::ErrorKind::WouldBlock=>11,
        _=>5,
    })
}
"""+bridge
    adapter=(here/"adapter/watch.rs").read_text()
    adapter=adapter.replace('target_os = "macos"','darwin_watch').replace('target_os = "linux"','linux_watch')
    adapter=adapter.replace('std::io::Error::last_os_error','last_error')
    assert adapter.count('e.raw_os_error()')==1
    (work/"watch_original.rs").write_text(adapter.replace('e.raw_os_error()','mock_errno(e)'))
    (work/"linked_watch.rs").write_text(harness)
    rows=[json.loads(line) for line in vectors.read_text().splitlines()]
    counts={}
    for platform,cfg in enumerate(["fallback","darwin_watch","linux_watch"]):
        exe=work/("linked_"+cfg)
        subprocess.run(["rustc","--edition=2021","--cfg",cfg,"linked_watch.rs","-C","link-arg="+str(library.resolve()),
                        "-o",exe],cwd=work,check=True)
        cases=[(mode,role,trace) for tag,mode,role,trace in rows if tag==platform]
        assert [(mode,role) for mode,role,_ in cases]==list(inputs(platform))
        for mode,role,trace in cases:
            actual=subprocess.check_output([exe,mode,role],cwd=work,text=True,timeout=30).splitlines()
            assert actual==trace,(cfg,mode,role,actual,trace)
        counts[cfg]=len(cases)
    assert sum(counts.values())==len(rows)
    return counts
