"""Continuation replies supplied at the external command and session boundaries."""
from replay import lit

def replay(oracle):
    out=[(oracle/'tests.lsrk').read_text()]
    def case(name,expr):
        out.append(f'pub fn test_xcli_{name}() -> bool:\n\tfacets fuel\n\treturn {expr}\n')
    case("path","xl_path_check()")
    for i,(tui,args,selected,answer,trace,code,mode) in enumerate([
        (False,[],0,1,'123469',37,2),
        (False,[''],1,1,'169',37,1),
        (False,['app'],2,1,'1269',37,1),
        (False,['-'],0,0,'7',2,1),
        (False,['a','b'],0,0,'7',2,1),
        (False,['a'],3,2,'12369',1,1),
        (False,['a'],4,3,'123468',2,1),
        (True,['-','b'],5,1,'1234569',37,0),
        (True,[],0,2,'1234569',1,0),
        (True,[''],1,3,'168',2,0)
    ]):
        case('tool_'+str(i),f'xl_delegate(tui: {str(tui).lower()},n: {len(args)},first: {lit((args or [""])[0].encode())},chosen: {selected},answer: {answer},trace: {lit(bytes(map(int,trace)))},code: {code},mode: {mode})')
    for i,(tui,part,text) in enumerate([
        (False,0,'exact-agent-mcp'),(True,0,'exact-tui-build'),(False,1,'EXACT_AGENT_MCP'),
        (True,1,'EXACT_TUI_BUILD'),(False,3,'target/release'),(False,4,'target/debug'),
        (True,5,'host/tui-stub/target/release'),
        (False,7,'exact dev-preflight: expected '+chr(96)+'exact dev-preflight [workspace_root]'+chr(96)+'\n'),
        (False,8,'exact dev-preflight: could not launch ~tool~ (bad); build it with ~cargo build -p exact-agent-mcp~ or set ~EXACT_AGENT_MCP~\n'),
        (True,8,'exact tui: could not launch ~tool~ (bad); build it with ~./host/tui-stub/build-stubs.sh~ or set ~EXACT_TUI_BUILD~\n'),
        (False,10,'dev-preflight'),(False,11,'.')
    ]):
        case('label_'+str(i),f'xl_text(tui: {str(tui).lower()},part: {part},want: {lit(text.replace("~",chr(96)).encode())})')
    for i,(n,answer,problem,trace,line,code) in enumerate([
        (0,0,0,'59','usage: exact --session <app> <dir>',2),
        (2,1,0,'12345678','ready',0),(2,1,5,'1234578','ready',0),
        (2,1,6,'12345678','ready',0),(2,2,0,'1234568','attached',0),
        (2,2,5,'123458','attached',0),(2,3,0,'1234569','refused: err',1),
        (2,3,5,'123459','refused: err',1)
    ]):
        case('session_'+str(i),f'xl_session(n: {n},answer: {answer},problem: {problem},trace: {lit(bytes(map(int,trace)))},line: {lit(line.encode()+bytes([10]))},code: {code})')
    return '\n'.join(out)

def mutations(run,body,tests):
    from batch import refuse
    seeds=[
        ('workspace','n>1','n>2','tool_4'),('option','first[0]==45','first[0]!=45','tool_3'),
        ('fallback','request==4 and tui','request==4 and not tui','tool_7'),
        ('default root','if n==0: s[1]=2','if n==0: s[1]=1','tool_0'),
        ('signal','if reply==2: s[3]=1','if reply==2: s[3]=0','tool_5'),
        ('spawn','s[0]=8\n\t\t\ts[3]=2','s[0]=9\n\t\t\ts[3]=2','tool_6'),
        ('tool','b"EXACT_AGENT_MCP"','b"EXACT_AGENT_BAD"','label_2'),
        ('session count','if n!=2:','if n==2:','session_0'),
        ('host','b"engine"','b"engines"','session_1'),
        ('join','s[1]==1: s[0]=7','s[1]==1: s[0]=8','session_2'),
        ('flush','op==5 and reply==1','op==5 and reply==2','session_4'),
        ('refusal','b"refused: "','b"refuse: "','session_6')
    ]
    return refuse(run,body,tests,['delegate','session'],seeds,6,'launch')
