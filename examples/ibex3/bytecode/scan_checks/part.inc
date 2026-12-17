// Prepend Row and step unchanged from the existing Ibex3 carry experiment.
fn part(defs,uses:Slice[u64], edit incoming, edit after:Slice[u64], high,low:u32, edit state:Slice[u64]) -> u64:
  facets no_gc, fuel
  certify no_alloc
  var p=state[0]
  var q=state[1]
  var r=state[2]
  var s=state[3]
  var i=high
  while i>low:
    invariant i<=high
    i=i-4
    let row=step(p:,q:,r:,s:,kill:defs.tail(i),usebits:uses.tail(i))
    let a=after.tail_mut(i)
    let l=incoming.tail_mut(i)
    a[0]=row.a
    a[1]=row.b
    a[2]=row.c
    a[3]=row.d
    p=row.w
    q=row.x
    r=row.y
    s=row.z
    l[0]=p
    l[1]=q
    l[2]=r
    l[3]=s
  state[0]=p
  state[1]=q
  state[2]=r
  state[3]=s
  return 1

@export_abi
pub fn split_scan(defs,uses:Slice[u64], edit incoming, edit after:Slice[u64], mid:u32, edit state:Slice[u64]) -> u64:
  facets no_gc, fuel
  certify no_alloc
  let n=defs.len
  if (n&3)!=0 or (mid&3)!=0 or mid>n: return 0
  state[0]=0
  state[1]=0
  state[2]=0
  state[3]=0
  let hi=part(defs:,uses:,edit incoming:,edit after:,high:n,low:mid,edit state:)
  return part(defs:,uses:,edit incoming:,edit after:,high:mid,low:0,edit state:)
