#!/usr/bin/env python3
"""Select the unlinked Android image presenter with the same engine libraries."""
import os
import sys

args = sys.argv[1:]
if os.environ.get("CARGO_PKG_NAME") == "exact-android" and "--crate-name" in args:
    name = args[args.index("--crate-name") + 1]
    if name in ("exact_android", "apps"):
        i = args.index("exact_canvas_images")
        assert args[i - 1] == "--cfg"
        del args[i-1:i+1]
        print("session image-disabled build", name, file=sys.stderr)
os.execvp(args[0], args)
