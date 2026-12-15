from pathlib import Path
import shutil

def overlay(src):
    here = Path(__file__).parent
    stdio = src/'stdio.rs'
    stdio.write_text(stdio.read_text().split('/// Standard RFC 4648 base64 encoder')[0]
                     + (here/'codec.rs').read_text())
    shutil.copy(here/'looks.rs',src/'actionability.rs')
