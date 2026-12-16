"""Select the Apple branch of both standalone recording fixtures on any host."""
import sys


def flags():
    # Only for the rustc test harness with a recording xcrun on PATH.
    # Cargo integration and real simulator tests use the actual host cfg.
    if sys.platform == "darwin":
        return []
    return ["-Aexplicit_builtin_cfgs_in_flags", "--cfg", 'target_os="macos"']
