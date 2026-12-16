export function refusal(call,assert){
    const u=(...x)=>Uint32Array.from(x)
    const b=(...x)=>Buffer.from(x)
    assert.equal(call('private_boundaries',[],0,'i32').n,1)
    for(const [name,sites,args,size,kind] of [
        ['inputs',[172,1172],[b(97),u(...Array(33).fill([0,1]).flat())],4,'words'],
        ['writes',[77,91],[u(41,0),u(0,1,0),1],1],
        ['leaf_reads',[133],[b(1),u(0),u(0)],4,'words'],
        ['seeds',[94],[u(0),u(0,1,0,0),u()],1],
        ['sinks',[153],[u(0,0,0,0,0),b(1)],4,'words']
    ]){
        const run=f=>call('derives_'+name,[f,...args],size,kind).n
        assert.equal(run(0),1,name)
        for(const id of sites)assert.equal(run(id),-1,name+id)
    }
    // Two paths through each join. The unmodified graph must complete
    // first, then each specific synthetic refusal must propagate as -1.
    const row=(op,id=0,aux=0,pc=0)=>[op,pc,id,aux,0]
    const a=row(6,1),b2=row(6,2),jump=row(29,8),ret=row(40,0,0,8)
    // A branch with no value join has just one possible allocation of a
    // control vertex, and only in the exclusion walk.
    const noResult=u(3,5,7,9,...[row(61,1,2),a,row(30),jump,ret,row(62)].flat())
    for(const fault of [40,41,42,43]){
        assert.equal(call('visit_writes',[fault,0,10,noResult,u(),u(1)],10).n,-1)
        assert.equal(call('visit_writes',[fault,1,10,noResult,u(),u(1)],10).n,1)
    }
    const clean=u(3,5,7,9,...[row(61,1,2),a,row(27),row(62)].flat())
    assert.equal(call('visit_writes',[305,1,10,clean,u(),u(1)],10).n,1)
    for(const [sites,rows,address=0] of [
        [[33,62,73,139,174,310],[a]],
        [[159],[row(63,1,2)]],
        [[210],[a,row(37)]],
        [[228,229],[a,row(34)]],
        [[243,244],[a,row(41,0,1)]],
        [[40,41,42,43,97,255],[a,row(30),b2,jump,row(0),ret]],
        [[40,41,42,43],[a,row(30),b2,jump,row(0),ret],1],
        [[259,268],[a,row(31),jump,ret]],
        [[271],[a,row(37),a,row(30),row(39),b2,jump,row(0),ret]],
        [[40,41,42,43,113,278,281,1281],[a,row(48,8),b2,ret]],
        [[305,308],[a,row(5)]]
    ]){
        const body=sites[0]===159?rows:[row(61,1,2),...rows,row(62)]
        const program=u(3,5,7,9,...body.flat())
        const run=f=>call('visit_writes',[f,address,10,program,u(),u(1)],10).n
        assert(run(0)>0,sites.toString())
        for(const id of sites)assert.equal(run(id),-1,'graph line '+id)
    }
}
