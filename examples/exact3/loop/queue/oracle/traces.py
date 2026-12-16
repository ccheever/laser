"""Private continuation checks. Each scenario names effects in observed order."""
from pathlib import Path
import struct

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def options(tip):
    fields = [b'.', b'lane/fixture', b'message', b'fixture', None, b'cache', None]
    words = [i if x is not None else 0xffffffff for i,x in enumerate(fields)]+[tip]
    data = b''
    for field in fields:
        words.extend([len(data),len(field or b'')])
        data+=field or b''
    return struct.pack('<22Q', *words)+data

def traces():
    lines=[Path('oracle/private.lsrk').read_text()]
    effects={pc:op for op, pcs in [
        (15,[1,19,36,40,42]),(11,[6,37]),(18,[22,24,30,38]),(6,[4,23,25,26]),
        (9,[29,43]),(4,[39]),(5,[47,48,49]),
        (12,[5,7,8,9,10,11,13,14,15,21,27,28,31,34,35,41]),
        (20,[2,3,12,16,17,18,20,32,33,45,46]) ] for pc in pcs}
    def case(name, order, mode=1, tip=0, errors=(), results=None, cancel=0, status=0, flags=0):
        script=bytearray()
        for pc in order:
            script.extend([pc,effects[pc],(results or {}).get(pc,0),int(pc in errors),2 if pc==cancel else 1])
        lines.append(f'pub fn test_lo_queue_{name}() -> bool:')
        lines.append(f'\treturn lo_queue_trace(input: {literal(options(tip))}, script: {literal(script)}, mode: {mode}, status: {status}, flags: {flags})')
    submit=list(range(1,11))+list(range(13,24))
    dry=[x for x in submit if x!=6]+[24,31,32,33]
    persist=submit+[25,26,30,31,32,33,36,37,38,39,40,41]
    release=[48,49]
    case('land',persist+release,flags=1)
    case('replace',submit+[25,26,29]+persist[persist.index(30):]+release,results={26:1},flags=1)
    case('warm',submit+[25,27,28]+persist[persist.index(32):]+release,results={25:1},flags=1)
    case('dry',dry+[34,47,36,49],mode=2)
    case('locked',dry+[34,35,46,36,49],mode=3,errors=[34,35],flags=2)
    case('retry',dry+[34,35,47,36,49],mode=2,errors=[34])
    case('tip',dry[:9]+[11,12]+dry[9:]+[34,47,36,49],mode=3,tip=1)
    case('reject',dry+[45,34,47,49],mode=2,errors=[33],status=1)
    case('preview_add',dry[:dry.index(31)+1]+[45,47,49],mode=3,errors=[31],status=1)
    case('conflict',submit[:submit.index(15)+1]+[19]+release,results={15:1,19:255},status=1,flags=4)
    case('denied',submit[:submit.index(20)+1]+release,results={20:255},status=1)
    case('empty_owner',[1,2,3,49],results={3:255},status=1)
    case('lost_main',persist+[42,45,43]+release,errors=[41],results={41:1},status=1)
    case('cancel_record',persist[:-2]+[43]+release,cancel=39,status=2)
    case('late_cancel',persist+release,cancel=41,flags=1)
    case('cancel_preview',dry[:-1]+[34,47,49],mode=2,cancel=32,status=2)
    for pc in [1,2,4,5,6,7,8,9,10,13,14,15,16,17,18,19,21,22,23,25,26,30,31,33,36,37,38,39,40,41]:
        tail=[45]+([43] if pc>39 else [])+([48] if pc>6 else [])+([49] if pc>1 else [])
        case(f'error_{pc}',persist[:persist.index(pc)+1]+tail,errors=[pc],status=1)
    return '\n'.join(lines)+'\n'
