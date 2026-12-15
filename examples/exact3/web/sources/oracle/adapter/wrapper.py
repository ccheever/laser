#!/usr/bin/env python3
"""Only redirect the library source. Integration tests retain their stock paths."""
import os, sys
from pathlib import Path

args=sys.argv[1:]
work=Path(os.environ['WEB_SOURCES_BUILD'])
if 'exact_static_web' in args and '--crate-name' in args:
    index=next(i for i,p in enumerate(args) if p.endswith('web/src/lib.rs'))
    args[index]=str(work/'tree/web/src/lib.rs')
    if 'WEB_SOURCES_VECTORS' in os.environ:
        import json
        deps=[]
        for key,value in zip(args,args[1:]):
            if key=='-L' and value.startswith('dependency='):
                deps.extend([key,value])
            if key=='--extern' and value.startswith(('serde_json=','exact_plan=')):
                deps.extend([key,value.replace('exact_plan=', 'plan_oracle=')])
        (work/'deps.json').write_text(json.dumps(deps))
    else:
        args.extend(['--extern','web_sources_abi='+str(work/'libweb_sources_abi.rlib'),'-L',str(work)])
elif 'exact_static_web' in ' '.join(args) or 'exact_session_web' in ' '.join(args):
    args.extend(['-L',str(work)])
os.execvp(args[0],args)
