"""Generate one checked syntax document with repeated authored sites."""
from pathlib import Path


def document():
    rows,cells,ranges,kinds,edges=[],[],[],[],[]
    def row(kind,*fields,tag=0):
        id=len(rows)//4
        rows.extend([kind,tag,len(cells),len(cells)+len(fields)])
        cells.extend(fields)
        return id
    def array(*items):
        ranges.extend([len(edges),len(edges)+len(items)])
        edges.extend(items)
        kinds.append(1)
        return len(kinds)-1
    none=0xffffffff
    ranges.extend([0,1])
    kinds.append(0)
    empty=array()
    start,inside,byte,second,last,eof=[row(2,line,col,col+1,1,1) for line,col in
                                     [(1,1),(1,2),(1,3),(2,3),(3,1),(3,2)]]
    def element(site,*children):
        return row(54,0,empty,empty,array(*children),site,0)
    # A use at the matching position precedes the element in preorder.
    use=row(54,0,empty,empty,second,tag=1)
    child=element(byte)
    first=element(start,child,element(inside))
    later=element(second)
    duplicate=element(second)
    member=element(last)
    after=element(eof)
    params=row(141,none,none,none,empty)
    anatomy=row(13,empty,empty)
    members=row(134,empty,empty,empty)
    def component(*nodes):
        return row(39,0,empty,empty,empty,0,*([empty]*11),array(*nodes),params,anatomy,members,start)
    a=component(use,first)
    b=component(later)
    c=component(duplicate,member,after)
    exprs=row(17,empty)
    names=row(16,empty,empty,empty,empty,exprs,none,none)
    fields=[empty]*29
    for i in [1,15,16]: fields[i]=none
    fields[0],fields[26],fields[27]=names,array(a,b),c
    root=row(20,*fields)
    data=''
    for label,items,size in [('rows',rows,32),('cells',cells,64),('ranges',ranges,32),
                             ('edges',edges,32),('kinds',kinds,8)]:
        raw=b''.join(i.to_bytes(size//8,'little') for i in items)
        text=''.join('\\x%02x'%i for i in raw)
        if size==8:
            data+=f'\tlet {label}=b"{text}"\n'
        else:
            data+=f'\tvar {label}: FixedArray[u{size},{len(items)}]=fixed_new()\n'
            data+=f'\tlet raw_{label}=b"{text}"\n'
            data+=f'\tfor i in 0..<{len(items)}: {label}[i]=raw_{label}.read_u{size}_le(i*{size//8})\n'
    template=Path(__file__).with_name("declaration_test.lsrk.in").read_text()
    return template.format(data=data,root=root,first=first,child=child,later=later,
                           member=member,after=after,member_field=len(cells)-2)


if __name__=="__main__":
    print(document())
