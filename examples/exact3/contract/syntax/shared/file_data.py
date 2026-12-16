"""Generate K input rows from the pinned syntax tree field order."""
none=0xffffffff
rows, cells, ranges, kinds, edges=[],[],[],[],[]
def row(kind,tag,*fields):
    node=len(rows)//4
    rows.extend([kind,tag,len(cells),len(cells)+len(fields)])
    cells.extend(fields)
    return node
def sequence(*ids):
    ranges.extend([len(edges),len(edges)+len(ids)])
    edges.extend(ids)
    kinds.append(1)
    return len(kinds)-1
def word(a,b):
    ranges.extend([a,b])
    kinds.append(0)
    return len(kinds)-1

name=word(0,1)
message=word(1,4)
empty=sequence()
s=row(2,0,1,1,2,7,9)
t=row(2,0,3,7,9,92,14)
number=row(58,0,0x3ff0000000000000,s)
boolean=row(58,3,1,t)
attr=row(55,0,name,boolean,t,1)
node=row(54,0,name,empty,sequence(attr),empty,t,0)
then=row(51,0,name,number,s)
branch=row(51,7,boolean,sequence(then),empty,t)
action=row(49,0,name,empty,empty,sequence(branch),s)
params=row(141,0,none,none,none,empty)
anatomy=row(13,0,empty,empty)
members=row(134,0,empty,empty,empty)
component=row(39,0,name,empty,empty,empty,0,empty,empty,empty,empty,empty,sequence(action),
              empty,empty,empty,empty,empty,sequence(node),params,anatomy,members,t)
ty=row(38,7,s)
function=row(24,0,name,empty,ty,number,s)
exprs=row(17,0,empty)
names=row(16,0,empty,empty,empty,empty,exprs,none,none)
late=row(145,0,name,message,t)
early=row(145,0,message,name,s)
tie=row(145,0,name,name,s)
fields=[empty]*29
for slot in (1,15,16,27):
    fields[slot]=none
fields[0]=names
fields[20]=sequence(function)
fields[26]=sequence(component)
errors=[late,early,tie]

def literal(data):
    return 'b"'+''.join('\\x%02x'%i for i in data)+'"'
