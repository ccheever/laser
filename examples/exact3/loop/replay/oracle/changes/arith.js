{
offset=base
const q=0x7ff8000000000042n, sn=0x7ff0000000000042n, inf=0x7ff0000000000000n
const solo=[0n,0n,0n,1n,2n,2n,4n,0n,0n]
for (const [a,b] of [[sn,q],[q,q],[inf,inf],[1n,1n],[0n,0n]]) {
  compare(['simulate',[...solo,...solo],[],'',[0n,0n,0n],[],[a,0n],[1n],2n,false,
    [1n,0n,0n,0n,0n,b],2n,{Ok:a===inf?inf:a===1n?1n:0n}])
}
compare(['simulate',solo,[],'',[0n,0n],[],[q],[],2n,false,[0n,0n,q],0n,{Ok:q}])
}
