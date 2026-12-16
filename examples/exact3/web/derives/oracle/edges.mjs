// Frame layout: slots 0-2, derives 3-4, resources 5-6, arms 7-8,
// clean 9. Each expression stores its top in slot 0 unless overridden.
export function edges(call,assert){
    const none=0xffffffff
    const u=(...x)=>Uint32Array.from(x)
    const header=[3,5,7,9]
    const row=(op,id=0,aux=0,extra=0,pc=0)=>[op,pc,id,aux,extra]
    const start=row(61,1,2), end=row(62), load=row(6,1), other=row(6,2)
    const pack=(rows,head=header)=>u(...head,...rows.flat())
    function check(program,mode=0,seeds=[],expected=-3,urls=[],size=10){
        const result=call('visit_writes',[mode,10,program,u(...urls),u(...seeds)],size,'i64',Buffer.alloc(size,255))
        if(Array.isArray(expected)){
            const bytes=Buffer.from(Array.from({length:size},(_,i)=>+expected.includes(i)))
            assert.equal(result.n,bytes.reduce((a,b)=>a+b),program.toString())
            assert.deepEqual(result.data,bytes,program.toString())
        }else assert.equal(result.n,expected,program.toString())
    }
    for(const p of [[],[0],[0,0],[0,0,0],[0,0,0,0,0],[4,3,7,9],[3,5,4,9],[3,5,7,6],[3,5,7,10]])check(u(...p))
    check(pack([]),2)
    check(pack([]),0,[10])
    check(pack([start,row(14),end]),0,[10])
    check(pack([start,load,row(37),end,start,row(38),end]),0,[1],-4)
    check(pack([start,row(14),row(36),row(9,9),end]),0,[])
    check(pack([]),0,[],-3,[],11)
    check(pack([]),0,[9,9],[9])
    check(pack([row(61,10,9),end]),1,[],[])
    check(pack([start,load,row(62,none)]),1,[1],[1])
    check(pack([row(63,1,2),row(63,2,1),row(63,1,3),row(63,3,4),row(63,9,0)]),1,[1,1,9],[1,2,3,4,9])
    for(const rows of [[end],[row(63,10,1)],[row(63,0,10)],[row(61,11,0)],[row(61,0,10)],[start,start],[start,row(63)],[start,load,row(62,10)],[start,load,row(34,3)],[start,load,row(34,0,11)]])check(pack(rows))
    for(const rows of [[start],[start,load,load,end],[start,load,row(30),end],[start,load,row(48),end]])check(pack(rows),0,[],-4)
    const invoke=(rows,mode,seeds,want,urls=[])=>check(pack([start,...rows,end]),mode,seeds,want,urls)
    for(const mode of [0,1]){
        for(const op of [0,1,2,3,4])invoke([row(op)],mode,[1],[1])
        for(const [op,id,src] of [[6,2,2],[7,1,4],[9,3,4],...[8,43,45,50,53,56,57,58,59,60].map(op=>[op,1,6])])invoke([row(op,id)],mode,[src],[0,src])
        for(const op of [44,51,52])invoke([row(op,0,7)],mode,[7],mode?[7]:[0,7])
        for(const op of [40,42,54,55])invoke([load,row(op)],mode,[1],[0,1])
        for(const [op,id] of [[6,3],[7,2],[8,2],[9,9],[64,0]])invoke([row(op,id)],mode,[],-3)
        for(const op of [5,12,15,16,17,18,19,20,21,22,23,24,25,26,27,28]){
            const arity=[5,12,20,27].includes(op)?1:2
            const ok=!mode||op<21||op===28
            const args=[load,other].slice(0,arity)
            for(let s=1;s<=arity;s++)invoke([...args,row(op)],mode,[s],ok?[0,s]:[s])
            invoke([...args.slice(1),row(op)],mode,[],-4)
        }
        invoke([load,row(32)],mode,[1],[0,1])
        const arity='041111222221222111221121132224411222331222221111322511131113211'
        for(let i=0;i<arity.length;i++){
            const args=Array(+arity[i]).fill(load)
            const carried=args.length&&(!mode||![2,3,17,22,34,35,40].includes(i))
            invoke([...args,row(33,i)],mode,[1],carried?[0,1]:[1])
            if(args.length)invoke([...args.slice(1),row(33,i)],mode,[],-4)
        }
        for(const op of [row(13,7,2),row(14,2,7),row(46,1)]){
            invoke([load,other,op],mode,[2],[0,2])
            invoke([load,op],mode,[],-4)
        }
        for(const op of [row(29),row(30),row(31),row(33,arity.length),row(34),row(35,0,1),row(36),row(37),row(38),row(39),row(41,0,1),row(48),row(49)])invoke([op],mode,[],-4)
        invoke([load,other,row(35,0,2)],mode,[1],[1])
        invoke([load,other,row(36)],mode,[1],[0,1])
        invoke([load,row(37),row(38),row(39)],mode,[1],[0,1])
        invoke([load,row(34,2,9)],mode,[1],mode?[1,8]:[1,2])
        invoke([load,row(34,2)],mode,[1],[1,2])
        invoke([load,other,row(41,0,2,1)],mode,[1,2],mode?[1,2,6]:[0,1,2],[1,7,0])
        invoke([load,other,row(41,0,2,1)],mode,[2],mode?[2,8]:[0,2],[7,0,9])
        const jump=row(29,8),ret=row(40,0,0,0,8)
        for(const op of [48,49]){
            const cb=row(op,8)
            invoke([load,cb,other,ret],mode,[1],!mode||op===49?[0,1]:[1])
            invoke([load,cb,other,ret],mode,[2],mode&&op===49?[2]:[0,2])
            invoke([load,cb,row(38,1),ret],mode,[1],mode&&op===48?[1]:[0,1])
            invoke([load,cb,row(39),other,ret],mode,[],-4)
            invoke([load,cb,ret],mode,[],-4)
        }
        invoke([row(41)],mode,[],[])
        invoke([load,row(37),other,row(30),row(39),jump,ret,row(38)],mode,[1],[0,1])
        invoke([load,row(30),other,other,jump,ret],mode,[],-4)
        invoke([load,other,row(30),jump,row(0),ret,row(36)],mode,[1],[0,1])
        invoke([load,row(30),other,row(37),jump,ret],mode,[],-4)
        invoke([row(48,8),row(64)],mode,[],-4)
        // Both arms keep a pre-existing local. Its depth does not change.
        invoke([load,row(37),other,row(30),load,jump,row(0),ret],mode,[1],[0,1])
        // A short circuit may consume one local but cannot remove two.
        invoke([load,row(37),load,row(37),other,row(30),row(39),row(39),jump,ret],mode,[],-4)
        invoke([load,row(14,1)],mode,[1],[0,1])
        const branch=[load,row(30),other,jump,row(0),ret]
        invoke(branch,mode,[1],mode?[1]:[0,1])
        invoke(branch,mode,[2],[0,2])
        invoke([load,row(31),jump,ret],mode,[1],[0,1])
        invoke([load,row(30),other,jump,ret],mode,[],-4)
        invoke([load,row(30),other,other,jump],mode,[],-4)
        invoke([load,row(30),other,row(37),jump],mode,[],-4)
        invoke([load,row(37),load,row(30),row(39),other,jump,row(0),ret],mode,[2],mode?[2]:[0,2])
        for(const store of [row(34),row(41,0,1)])invoke([load,row(30),row(0),store,jump,ret],mode,[1],mode?[1]:[0,1],[1])
    }
    // A new vertex starts with no edges even when the edge arena is nonempty.
    const unrelated=row(63,2,3)
    check(pack([unrelated,start,load,row(5),end]),0,[1],[0,1])
    check(pack([unrelated,start,load,row(30),row(29,8),row(40,0,0,0,8),end]),0,[1],[1])
    invoke([row(10,0,10)],1,[],-3)
    invoke([row(44,0,10)],0,[],-3)
    for(const [op,urls] of [[row(41,0,0,1),[]],[row(41,0,1,1),[1]],[row(41,0,1),[11]]])invoke([load,op],1,[],-3,urls)
    invoke([load,row(41,0,1)],1,[1],[1,9],[10])
    invoke([load,row(34,0,10)],1,[1],[1,9])
    invoke([row(41,3)],0,[],-3)
    invoke([row(46,2147483648)],0,[],-4)
    invoke([load,row(48,8),row(38,1),row(34,2),row(0),row(40,0,0,0,8)],0,[1],[0,1,2])
}
