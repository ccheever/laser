from disk_vectors import *
# One trace per rule, using the first case that makes the distinction.
items=list(enumerate(vectors()))
def select(op,needle):
 for i,(a,b) in items:
  if len(b)>100000:continue
  p=0;ops=[]
  while p<len(a):
   cmd,id,at,n=struct.unpack_from('<BIQI',a,p)
   ops.append(cmd)
   p+=17+(n if cmd in (3,9,12) else 0)
  if ops[-1]==op and needle(ops,a,b):return i,(a,b)
 raise ValueError(op)
subset=[select(3,lambda ops,a,b:b[-1:]==b'\x03'),select(2,lambda ops,a,b:b[-1:]==b'\x02'),
        select(13,lambda ops,a,b:len(b)>5000),
        select(12,lambda ops,a,b:a.endswith(b'0:20')),
        select(13,lambda ops,a,b:ops.count(3)>32),
        select(10,lambda ops,a,b:7 in ops)]
write(s/'diskmut.lsrk',subset)
