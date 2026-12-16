"""Directed request and completion traces, including stale replies."""
from pathlib import Path
from verify_vectors import literal

def generate(work):
    tests=[Path(__file__).with_name('flow.in').read_text()]
    def case(opts,ops,expected,yes=(),bad=0):
        args=b''.join(arg.encode()+b'\0' for arg in ('a.contract '+opts).split())
        events=bytes(v for op in ops for v in (op,(op!=bad)+(2 if op in yes else 0)))
        tests.append(f'pub fn test_cli_flow_{len(tests)}() -> bool:\n\treturn cli_flow(args: {literal(args)},events: {literal(events)},stop: {expected})\n')
    case('--map',[],31)
    case('--stdin',[1],32,bad=1)
    case('--stdin',[1,2,3,4,7,11,12],30)
    case('',[3],33,bad=3)
    case('',[3,4],34,bad=4)
    case('--target web',[3,4,5],34,bad=5)
    case('--target web',[3,4,5,6,7,11,12],30)
    case('-o out',[3,4,6,7,8],35,bad=8)
    case('-o out',[3,4,6,7,8,9],34,[7,8],9)
    case('-o out',[3,4,6,7,8,11,12,13,14],30,[12,13])
    case('-o out',[3,4,6,7,8,9,10,11,12,13,14],30,[6,7,8,12,13])
    case('-o out',[3,4,6,7,8,9,10,11,12,13,14],36,[6,7,8,12,13],14)
    case('',[3,4,6,7,8,11,12],30,[6,12])
    case('-o out',[3,4,6,7,8,11,12,13,14],30,[8])
    refresh=[3,4,6,7,8,10,11,12]
    for ops,stop,bad in [([15],36,15),([15,16,17,19],36,16),([15,16,17,18,19],36,18),([15,16,17,18],30,0),([15,16,17,18],30,10)]:
        case('',refresh+ops,stop,[6,8],bad)
    entry='--entry foo -o out'
    case(entry,[20],37,[20])
    case(entry,[20,21],33,[],21)
    case(entry,[20,21],39)
    case(entry,[20,21,22],38,[21])
    case(entry,[20,21,22,23,24,25],36,[21,22],25)
    case(entry,[20,21,22,23,24,25],30,[21,22,24])
    case(entry+' --errors-only',[20,21,22,24,25],30,[21,22])
    (work/'flow_test.lsrk').write_text('\n'.join(tests))
