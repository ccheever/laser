#!/usr/bin/env python3
"""Only redirect the library source. Integration tests retain their stock paths."""
import os, sys
from pathlib import Path

args=sys.argv[1:]
work=Path(os.environ['WEB_SOURCES_BUILD'])
if 'exact_static_web' in args and '--crate-name' in args:
    index=next(i for i,p in enumerate(args) if p.endswith('web/src/lib.rs'))
    args[index]=str(work/'tree/web/src/lib.rs')
    args.extend(['--extern','web_sources_abi='+str(work/'libweb_sources_abi.rlib'),'-L',str(work)])
os.execvp(args[0],args)
