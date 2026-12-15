def records(data):
    lines=[]
    add=lines.append
    query="q: q.as_slice()"
    edit="edit q: q.as_mut_slice()"
    key=37+(2<<32)
    def check(expression,expect):
        add(f"\tif {expression}!={expect}: return false")
    def transfer():
        check(f"ce_drawing_transfer({edit}, edit retired: retired.as_mut_slice())",0)
    def take(block,stamp,expected):
        check(f"ce_drawing_next({edit})",1)
        check(f"ce_drawing_take({edit}, slot: 1, block: {block}, stamp: {stamp}, scale: 4607182418800017408)",expected)
        check(f"ce_drawing_next({edit})",0)
    def publish(n,reset):
        check(f"ce_drawing_publish({edit})",int(n)+(int(reset=="true")<<32))
        check(f"ce_drawing_publish({edit})",0)
    for row in data:
        op,*f=row.split()
        if op=="begin":
            if lines: add("\treturn true")
            tag,width,changed,same,n,mount=f
            add(f"pub fn test_ce_drawing_trace_{tag}() -> bool:")
            add("\tvar q: FixedArray[u64, 40]=fixed_new()")
            add("\tvar layout: FixedArray[u64, 6]=fixed_new()")
            add("\tvar retired: FixedArray[u64, 2]=fixed_new()")
            add(f"\tlayout[2]={width}")
            add("\tlayout[3]=1065353216")
            check(f"ce_drawing_observe({edit}, key: {key}, now: 4607182418800017408, same: false)",1)
            for verdict in [changed,same]:
                check(f"ce_drawing_layout({edit}, slot: 1, layout: layout.as_slice())",verdict)
            if tag=="6":
                take(1,1,0)
                add(f"\tce_drawing_wake({edit}, resource: 1)")
            take(0,int(tag=="6"),n)
            check(f"ce_core_drawing_waiting_on_canvas_mount({query}, images: true)",mount)
        elif op=="issued":
            for i,value in zip([27,28,29,39],f): check(f"q[{i}]",value)
            check(f"ce_drawing_check({query}, key: {key}, version: 1)",0)
        elif op=="stale":
            check(f"ce_drawing_check_resources({edit}, slot: 1, stamp: 1, blocked: true)",f[0])
            transfer()
        elif op=="reply":
            check(f"ce_drawing_deliver({edit}, slot: 1, reply: {f[0]})",f[1])
            transfer()
            check(f"ce_core_drawing_waiting_on_canvas_mount({query}, images: true)",f[2])
        elif op=="check":
            for pair,version,answer in [(key,1,f[0]),(key,2,f[1]),(key+(1<<32),1,f[2])]:
                check(f"ce_drawing_check({query}, key: {pair}, version: {version})",answer)
            check("ce_drawing_ready(q.as_slice())",f[3])
        elif op=="publish": publish(*f)
        elif op=="retry":
            check(f"ce_drawing_next({edit})",0)
            add(f"\tce_core_drawing_draw_queue_room({edit}, room: 1)")
            take(0,0,1)
            check("q[27]",f[0])
            check("q[28]",f[1])
        elif op=="move":
            add("\tlayout[0]=1065353216")
            check(f"ce_drawing_layout({edit}, slot: 1, layout: layout.as_slice())",f[0])
            transfer()
            publish(*f[1:])
        elif op=="retired":
            check(f"ce_core_drawing_take_draw_retirements({edit})",f[0])
            check("retired[0]",f[1])
        elif op=="removed":
            check(f"ce_drawing_remove({edit}, slot: 1, live: layout.as_slice().take(0))","true")
            check(f"ce_drawing_check({query}, key: {key}, version: 1)",f[0])
        else: raise ValueError(row)
    if lines: add("\treturn true")
    return "\n".join(lines)+"\n"
