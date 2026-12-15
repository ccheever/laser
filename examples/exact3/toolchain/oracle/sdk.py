"""Find compatible macOS stubs for the bundled ld64.lld."""
from pathlib import Path
import subprocess

def sdk():
    # Some CLT receipts are temporarily unavailable during concurrent
    # pkgutil queries. Prefer the versioned stubs when installed.
    for path in sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk')):
        if (path/'usr/lib/libSystem.tbd').is_file():return path
    def query(flag):
        p=subprocess.run(['pkgutil',flag,'com.apple.pkg.CLTools_macOS_SDK'],
                         text=True,capture_output=True)
        return p.stdout.splitlines()
    volume=next((s[8:] for s in query('--pkg-info') if s.startswith('volume: ')),None)
    if volume:
        for entry in query('--files'):
            if entry.endswith('CommandLineTools/SDKs'):
                for path in sorted((Path(volume)/entry).glob('MacOSX26*.sdk')):
                    if path.is_dir():
                        return path
    return ''
