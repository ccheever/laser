from pathlib import Path

def render(oracle):
    all_cases=[(oracle/"warm_tests.lsrk").read_text()]
    opened=[]
    series=0
    rows=(oracle/"launch-vectors").read_text().splitlines()
    def new_test(name):
        all_cases.append(f"\npub fn test_gv_workers_{name}() -> bool:")
    def check(expr):
        all_cases.append(f"\tif {expr}: return false")
    def step(op,flags,value,answer):
        check(f"gv_launch_step(edit q: q.as_mut_slice(), op: {op}, flags: {flags}, value: {value})!={answer}")
    for row in rows:
        op,*v=row.removesuffix(" -").split()
        if op=="job":
            legacy,items=v
            new_test("job_"+legacy)
            all_cases.append("\tvar d: FixedArray[u64, 28]=fixed_new()")
            all_cases.append("\tvar h: FixedArray[u64, 4]=fixed_new()")
            for i,val in enumerate([2,3,4,legacy]):
                all_cases.append(f"\th[{i}]={val}")
            all_cases.append("\tfor i in 0..<28:\n\t\td[i]=18446744073709551615")
            check("gv_warming_job(handles: h.as_slice(), edit dst: d.as_mut_slice())!=28")
            for i,n in enumerate(items.split(",")):
                check(f"d[{i}]!={n}")
            all_cases.append("\treturn true")
        elif op=="words":
            fragment,words=v
            words=words.split(",")
            new_test("shader_"+fragment)
            all_cases.append(f"\tvar d: FixedArray[u32, {len(words)}]=fixed_new()")
            check(f"gv_warming_words(fragment: {fragment}, edit dst: d.as_mut_slice())!={len(words)}")
            for i,n in enumerate(words):
                check(f"d[{i}]!={n}")
            all_cases.append("\treturn true")
        elif op=="open":
            flags,at,code,answer,*log=v
            effects=[] if not log else list(map(int,log[0].split(",")))
            data="".join("\\x%02x"%(m if m>0 else 16+(1<<(-m-1))) for m in effects)
            opened.append(f'gv_workers_open(flags: {flags}, at: {at}, code: {code}, expected: {answer}, effects: b"{data}")')
        elif op=="retry":
            at,first,retry=v
            new_test("retry_"+at)
            all_cases.append("\tvar q: FixedArray[u32, 9]=fixed_new()")
            step(0,1,0,0)
            step(1,0,0,2)
            if at=="2":
                step(2,2,-4,-4)
            else:
                assert at=="5"
                for i in range(2,6):
                    step(2,i,0,i+1 if i<5 else 0)
            step(10,int(at=="5"),0,first)
            step(1,0,0,2)
            for i in range(2,6):
                step(2,i,0,i+1 if i<5 else (6 if at=="5" else 0))
            if at=="5":
                for next_op in (6,6,0):
                    step(2,6,0,next_op)
            step(10,int(at=="5"),0,retry)
            all_cases.append("\treturn true")
        elif op=="register":
            flags,at,loaded,entries,*log=v
            if entries=="0":
                series+=1
                new_test(f"registration_{series}")
                all_cases.append("\tvar q: FixedArray[u32, 9]=fixed_new()")
                # Already-open launch. Initialize the exact state of the
                # successful or refused kit, checked independently above.
                all_cases.append(f"\tq[1]={int(flags)&1}")
                if not int(flags)&1 and at=="0":
                    all_cases.append(f"\tq[2]={14+(int(flags)>>1)}")
            effects=[] if not log else list(map(int,log[0].split(",")))
            step(3,loaded,entries,effects[0] if effects else 0)
            if effects:
                assert effects in ([9],[7,9],[8,5,9])
                step(5,0,0,9)
        elif op=="end":
            end,answer=v
            step(6,0,0,10)
            step(7,0,end,answer)
            if end=="1" and previous=="1":
                all_cases.append("\treturn true")
            previous=end
        else: raise ValueError(op)
    for i in range(0,len(opened),12):
        new_test(f"open_{i}")
        for expr in opened[i:i+12]:
            check("not "+expr)
        all_cases.append("\treturn true")
    return len(rows),"\n".join(all_cases)+"\n"
