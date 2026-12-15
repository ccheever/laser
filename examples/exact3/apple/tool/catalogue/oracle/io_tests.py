"""Replay every operation, handle, mode and completion from the original helper."""
def case(i,r):
    kind=r["kind"]
    mac=str(r["mac"]).lower()
    code=(r["ops"][-1][4] if r["error"]==-1 else r["error"] or 0)
    lines=[f"pub fn test_at_store_io_{i}() -> bool:", "\tfacets fuel",
           "\tvar job: FixedArray[u64, 17]=fixed_new()",
           "\tvar done: FixedArray[u64, 8]=fixed_new()", "\tjob[0]=99"]
    call=f"at_store_io(kind: {kind}, mac: {mac}, done: done.as_slice().take("
    def submit(size,expect=0):
        lines.append(f"\tif {call}{size}), edit job: job.as_mut_slice())!={expect}: return false")
    submit(0)
    retained=0
    for seq,(op,handle,arg,flags,errno,*meta) in enumerate(r["ops"],1):
        header=[99,seq,kind,op,retained,0,seq-1,0,0,99,seq,op,handle,arg,0,0,flags]
        lines.extend(f"\tif job[{j}]!={v}: return false" for j,v in enumerate(header))
        payload=meta[0] if meta else int(op==2 and not errno)*7
        lines += ["\tfor j in 0..<4: done[j]=job[9+j]",
                  f"\tdone[4]={0xffffffffffffffff if errno else 0}",
                  f"\tdone[5]={errno}", f"\tdone[6]={payload}"]
        if op==14:
            retained=errno
        submit(8)
    n=len(r["ops"])
    lines.append(f"\tif job[7]!={int(kind==0 and code==0)}: return false")
    lines += [f"\tif job[1]!={n} or job[3]!=0 or job[4]!={code} or job[6]!={n}: return false",
              "\tif job[8]!=1 or job[11]!=0: return false"]
    submit(8,2)
    lines.append("\treturn true\n")
    return "\n".join(lines)


def boundaries():
    for i,(kind,mac,ops,error) in enumerate([
            (0,True,[(2,1,0,3,0),(14,7,0,2,13),(3,7,0,0,0)],13),
            (2,False,[(29,1,2,0,0)],None),
            (2,False,[(29,1,2,0,5)],5),
            (2,True,[(28,1,2,0,18446744073709551615,1)],-1),
            (1,True,[(30,1,0,0,1)],1),
            (0,True,[(2,1,0,3,0,8),(14,8,0,2,1),(3,8,0,0,0)],1)]):
        yield case(f"extra_{i}",dict(kind=kind,mac=mac,ops=ops,error=error))
    lines=["pub fn test_at_store_io_protocol() -> bool:", "\tfacets fuel",
           "\tvar job: FixedArray[u64, 17]=fixed_new()", "\tvar done: FixedArray[u64, 9]=fixed_new()", "\tjob[0]=41"]
    def submit(size,expect=3,kind=0,width=17,indent="\t"):
        lines.append(f"{indent}if at_store_io(kind: {kind}, mac: true, done: done.as_slice().take({size}), edit job: job.as_mut_slice().take_mut({width}))!={expect}: return false")
    submit(0,1,4)
    submit(0,1,0,16)
    submit(1)
    lines.extend(["\tjob[14]=94", "\tjob[15]=95"])
    submit(0,0)
    lines.append("\tif job[14]!=0 or job[15]!=0: return false")
    lines.append("\tfor i in 0..<4: done[i]=job[9+i]")
    for size in [0,7,9]:
        submit(size)
    lines.extend(["\tfor i in 0..<4:", "\t\tdone[i]+=1"])
    submit(8,indent="\t\t")
    lines.extend(["\t\tdone[i]-=1", "\t\tif job[1]!=1 or job[3]!=2 or job[6]!=0 or job[8]!=0: return false",
                  "\tdone[6]=43"])
    lines.append("\tdone[6]=4294967295")
    submit(8)
    lines.append("\tdone[6]=4294967294")
    submit(8,0)
    lines.append("\treturn job[11]==14 and job[12]==4294967294 and job[1]==2 and job[6]==1\n")
    yield "\n".join(lines)
