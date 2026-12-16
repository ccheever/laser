"""Exercise private continuation state, cancellation, release and stale identities."""


def lit(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join(f'\\x{x:02x}' for x in s)+'"'


def emit(name,lines):
    return f"pub fn test_ses_host_{name}() -> bool:\n"+"".join("\t"+s+"\n" for s in lines)+"\treturn true\n\n"


def flags(bits):
    return [str(bool(b)).lower() for b in bits]


def comparisons(name,cases):
    lines=[]
    for expr,want in cases:
        lines.append(f"if {expr}!={str(want).lower()}: return false")
    return emit(name,lines)


def undo():
    calls=[]
    for name,held,place,app,want in [
        ("",0,0,0,1),("we",1,1,1,1),("ios",1,0,1,1),("web",0,0,0,2),("web",1,0,1,1),
        ("web",1,1,0,3),("web",1,1,1,4),("web#",1,1,1,4),("web#2",1,1,1,4),
        ("webs",1,1,1,1),("xxx#",1,1,1,1),(b"web#\xff",1,1,1,0)]:
        h,p,a=flags([held,place,app])
        calls.append((f"ses_host_undo(name:{lit(name)},held:{h},in_place:{p},app:{a})",want))
    for has,expected,want in [(0,None,1),(0,"",1),(1,None,0),(1,"host-1",0),(1,"",2),(1,"host-2",2)]:
        s,p=flags([has,expected is not None])
        calls.append((f'ses_host_expect(splice:{s},present:{p},expected:{lit(expected or "")},actual:b"host-1")',want))
    for bits,want in [(7,1),(6,1),(5,2),(4,3),(3,0),(0,0)]:
        a,b,c=flags([bits&4,bits&2,bits&1])
        calls.append((f"ses_host_path(inside:{a},original:{b},rooted:{c})",want))
    return comparisons("undo_edges",calls)


def route():
    calls=[]
    for bits,want in [("0000",2),("0010",2),("0100",2),("0101",4),("0110",3),("0111",3),("1000",1),("1111",1)]:
        n,h,r,i=flags(map(int,bits))
        calls.append((f"ses_host_select(named:{n},held:{h},refuses:{r},identity:{i})",want))
    for bits,want in [("0010000",0),("1110000",0),("1000000",1),("1011111",2),("1011000",2),
                      ("1010111",3),("1010110",4),("1010100",4),("1010010",5),("1010000",6)]:
        args=",".join(k+":"+v for k,v in zip("style refused app in_place selected staged at_site".split(),flags(map(int,bits))))
        calls.append((f"ses_host_style({args})",want))
    for prior,now,i,c,want in [(1,1,1,1,0),(1,2,1,1,1),(1,2,0,1,0),(1,2,1,0,0)]:
        a,b=flags([i,c])
        calls.append((f"ses_host_shift(prior:{prior},now:{now},identity:{a},changed:{b})",bool(want)))
    for current,permit,want in [("a",0,0),("a",1,2),("a",2,0),("b",1,1),("aa",0,1),("",1,1)]:
        calls.append((f'ses_host_revision(current:{lit(current)},published:b"a",permit:{permit})',want))
    for token,answers in [(False,[0,2,1,1,1]),(True,[0,1,2,3,1])]:
        for tag,want in enumerate(answers):
            calls.append((f"ses_host_reply(token:{str(token).lower()},answer:{tag})",want))
    for inspect,answers in [(False,[0,1,2,4,4,4]),(True,[0,4,4,3,4,4])]:
        for answer,want in enumerate(answers):
            calls.append((f"ses_host_read(inspect:{str(inspect).lower()},answer:{answer})",want))
    return comparisons("routes",calls)


def trace(name,mode,initial,events):
    journal=[0,0,1,1,1,2,2,0,0][mode]
    lines=[f"var r=ses_host_offer(session:8,epoch:7,serial:3,resource:2,payload:1,mode:{mode})",
           f"if r.mode!={mode} or r.journal!={journal} or r.request.op!={initial}: return false",
           "if r.request.session!=8 or r.request.epoch!=7 or r.request.serial!=3 or r.request.resource!=2 or r.request.payload!=1: return false"]
    for j,(status,tag,want) in enumerate(events):
        lines.append(f"let d{j}=SesCompletion(session:8,epoch:7,serial:{j+3},status:{status},resource:2,payload:1,count:{tag})")
        lines.append(f"if ses_host_complete(edit offer:r,done:d{j})!={want}: return false")
        lines.append(f"if r.request.op!={want} or r.request.serial!={j+4}: return false")
        lines.append(f"if ses_host_complete(edit offer:r,done:d{j})!=0: return false")
    return emit(name,lines)


def flow():
    src=route()
    stale=["var r=ses_host_offer(session:8,epoch:7,serial:3,resource:2,payload:1,mode:2)"]
    for i in range(6):
        fields=["session:8","epoch:7","serial:3","status:0","resource:2","payload:1"]
        fields[i]=fields[i].split(":")[0]+":99"
        stale.append(f"let d{i}=SesCompletion({','.join(fields)},count:0)")
        stale.append(f"if ses_host_complete(edit offer:r,done:d{i})!=0: return false")
    stale.append("if r.request.serial!=3 or r.request.op!=1: return false")
    src+=emit("stale",stale)
    src+=emit("status_limit",[
        "var r=ses_host_offer(session:8,epoch:7,serial:3,resource:2,payload:1,mode:2)",
        "let bad=SesCompletion(session:8,epoch:7,serial:3,status:4,resource:2,payload:1,count:0)",
        "if ses_host_complete(edit offer:r,done:bad)!=0: return false",
        "if r.request.serial!=3 or r.request.op!=1: return false",
        "let last=SesCompletion(session:8,epoch:7,serial:3,status:3,resource:2,payload:1,count:0)",
        "if ses_host_complete(edit offer:r,done:last)!=28: return false",
        "if r.request.serial!=4 or r.request.op!=28: return false"])
    src+=emit("serial_end",[
        "var r=ses_host_offer(session:8,epoch:7,serial:18446744073709551615,resource:2,payload:1,mode:2)",
        "let d=SesCompletion(session:8,epoch:7,serial:18446744073709551615,status:0,resource:2,payload:1,count:0)",
        "if ses_host_complete(edit offer:r,done:d)!=0 or r.request.op!=1: return false"])

    for i,(mode,first,events) in enumerate([
        (0,0,[]),(1,0,[]),(4,0,[]),(2,1,[(1,0,23)]),(3,2,[(0,0,20)]),(5,2,[(1,0,21)]),(2,1,[(3,0,28)]),
        (6,3,[(1,0,24)]),(7,4,[(1,0,24)]),(8,4,[(0,0,1),(2,0,25)]),(7,4,[(0,0,1),(1,0,24)]),
        (6,3,[(0,0,1),(0,0,5),(0,1,8),(0,0,9),(0,0,20)]),
        (6,3,[(0,0,1),(0,0,5),(0,1,8),(1,0,10),(0,0,26)]),
        (6,3,[(0,0,1),(0,0,5),(0,1,8),(0,0,9),(1,0,10),(1,0,27)]),
    ]):
        src+=trace(f"trace_{i}",mode,first,events)
    for mode in [2,6,7,8]:
        start={2:1,6:3,7:4,8:4}[mode]
        first=[] if start==1 else [(0,0,1)]
        src+=trace(f"stage_moved_{mode}",mode,start,first+[(2,0,25 if mode>=7 else 23)])
    src+=emit("unknown_request",[
        "let q=SesRequest(session:8,epoch:7,serial:3,op:11,resource:2,payload:1,capacity:0)",
        "var r=SesHostEditOffer(request:q,mode:2,journal:1)",
        "let d=SesCompletion(session:8,epoch:7,serial:3,status:0,resource:2,payload:1,count:0)",
        "if ses_host_complete(edit offer:r,done:d)!=0 or r.request.op!=11: return false"])
    for mode in [2,7,8]:
        ready=[] if mode==2 else [(0,0,1)]
        for tag in range(6):
            want=([21,22,7,6,22,22] if mode==8 else [21,7,22,22,22,22])[tag]
            for status in (range(3) if want in (6,7) else [0]):
                tail=[]
                if want in (6,7):
                    tail=[(status,0,20 if status==0 else 25 if mode!=2 and status==2 else 24)]
                src+=trace(f"answer_{mode}_{tag}_{status}",mode,1 if mode==2 else 4,
                           ready+[(0,0,5),(0,tag,want)]+tail)
    return src
