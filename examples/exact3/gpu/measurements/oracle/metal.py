"""Check for the same SDK tools as the original Metal build script."""
import os
from pathlib import Path
import subprocess
import sys

def unavailable():
    if sys.platform != "darwin":
        return "requires macOS Metal"
    root = os.environ.get("EXACT_METAL_TOOLCHAIN")
    if root is not None:
        if not os.environ.get("EXACT_METAL_SDK_MACOSX"):
            raise RuntimeError("EXACT_METAL_TOOLCHAIN needs EXACT_METAL_SDK_MACOSX")
        for tool in ("metal", "metallib"):
            if not os.access(Path(root)/tool, os.X_OK):
                raise RuntimeError(f"configured Metal toolchain lacks {tool}")
        return None
    for tool in ("metal", "metallib"):
        result = subprocess.run(["xcrun", "--sdk", "macosx", "--find", tool],
                                text=True, capture_output=True)
        if result.returncode:
            return f"macOS SDK tool {tool} unavailable"
    return None

def skip(name, reason):
    print(f"Skipping {name} ({reason})", flush=True)
    return {"skipped": reason}
