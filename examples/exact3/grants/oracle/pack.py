"""Lossless fixture transport for already constructed Rust enum values."""
import struct,json
families='net.fetch net.websocket fs.read fs.write env.read sqlite.open secret.keep storage.kv native.module'.split()
schemes=['','http','https','ws','wss','ftp']
methods='GET HEAD POST PUT PATCH DELETE OPTIONS'.split()
def rows(labels):
    data=bytearray()
    table=bytearray()
    for row in labels.split('\n') if labels else []:
        fam,name=row.split(' ',1)
        f=families.index(fam)+1
        kind=scheme=port=0
        mask=128
        ops=''
        if f<=2:
            name,_,ms=name.partition(' methods=')
            if ms:mask=sum(1<<methods.index(m) for m in ms[1:-1].split(','))
            key,name=name.split('=',1)
            kind=['','origin','subdomains','scheme','local-network loopback'].index(key)
            if kind==4:port=int(name=='true');name=''
            elif kind==3:scheme=schemes.index(name[:-1]);name=''
            else:
                proto,rest=name.split('://')
                scheme=schemes.index(proto)
                name,port=rest.removeprefix('*.').rsplit(':',1)
                port=int(port)
        elif f==9:
            name,ops=name.split(' ops=')
            if ops!='*':mask=0
            ops=ops[1:-1]
        elif f in (3,4,6) and name.startswith('"'):name=json.loads(name)
        a=len(data)
        data.extend(name.encode())
        b=len(data)
        data.extend(ops.encode())
        table.extend(struct.pack('<8I',f,kind,scheme,port,a,b,len(data),mask))
    return struct.pack('<I',len(table)//32)+table+data
