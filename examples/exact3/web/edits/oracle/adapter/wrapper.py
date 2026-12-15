#!/usr/bin/env python3
"""Only the scratched web module imports the standalone generated binding."""
import os, sys
cmd=sys.argv[1:]
if '--crate-name' in cmd and cmd[cmd.index('--crate-name')+1]=='exact_static_web':
    cmd+=['--extern','web_edits='+os.environ['WEB_RLIB']]
if "--crate-name" in cmd:
    cmd+=["-L", "dependency="+os.path.dirname(os.environ["WEB_RLIB"])]
os.execvp(cmd[0],cmd)
