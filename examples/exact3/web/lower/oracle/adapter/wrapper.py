#!/usr/bin/env python3
import os,sys
lib=os.environ['LOWER_LIB']
args=sys.argv[1:]+['-L','dependency='+lib]
if 'exact_static_web' in args:
    args+=['--extern','lower_abi='+lib+'/liblower_abi.rlib']
if sys.platform=="linux" and "--test" in args:
    # The suite has many large test binaries. Omit their linker symbol
    # tables while retaining the Rust test profile and all assertions.
    args+=["-Clink-arg=-Wl,--no-mmap-output-file","-Clink-arg=-Wl,--threads=1",
           "-Clink-arg=-Wl,--strip-all"]
os.execvp(args[0],args)
