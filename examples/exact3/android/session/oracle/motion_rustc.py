#!/usr/bin/env python3
"""Link each native dependency only in its respective crate."""
import os,sys
args=sys.argv[1:]+['-Ldependency='+os.environ[key] for key in ['MOTION_ABI','DELIVERY_ABI','PLAN_ABI']]
if '--crate-name' in args and args[args.index('--crate-name')+1]=='exact_motion':
    abi=os.environ['MOTION_ABI']
    args+=['--extern=laser_motion='+abi+'/liblaser_motion.rlib']
if '--crate-name' in args and args[args.index('--crate-name')+1]=='exact_delivery':
    abi=os.environ['DELIVERY_ABI']
    args+=['--extern=delivery_k='+abi+'/libdelivery_k.rlib']
if os.environ.get('CARGO_PKG_NAME')=='exact-plan':
    args+=['--extern=plan_codec_k='+os.environ['PLAN_ABI']+'/libplan_codec_k.rlib']
os.execvp(args[0],args)
