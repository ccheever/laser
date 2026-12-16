#!/usr/bin/env python3
"""Only the scratched web module imports the standalone generated binding."""
import os, sys
cmd=sys.argv[1:]
if '--crate-name' in cmd and cmd[cmd.index('--crate-name')+1]=='exact_static_web':
    cmd+=['--extern','design='+os.environ['WEB_RLIB']]
    if os.getenv('DESIGN_LOG'):
        cmd+=['--extern','design_storage='+os.environ['DESIGN_LOG']]
        cmd+=['--extern','design_imports='+os.environ['DESIGN_IMPORTS']]
        cmd+=['--extern','design_styles='+os.environ['DESIGN_STYLES']]
if '--crate-name' in cmd and cmd[cmd.index('--crate-name')+1]=='exact_forma' and os.getenv('DESIGN_FORMA'):
    cmd+=['--extern','laser_forma='+os.environ['WEB_RLIB']]
if "--crate-name" in cmd:
    cmd+=["-L", "dependency="+os.path.dirname(os.environ["WEB_RLIB"])]
os.execvp(cmd[0],cmd)
