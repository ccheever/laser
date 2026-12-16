"""Use the installed ALSA runtime when its development symlink is absent."""
import ctypes
import os
import subprocess
from pathlib import Path

def audio(root):
    if subprocess.run(["pkg-config","--exists","alsa"]).returncode == 0:
        return
    lib = ctypes.CDLL("libasound.so.2")
    lib.snd_asoundlib_version.restype = ctypes.c_char_p
    version = lib.snd_asoundlib_version().decode()
    path = Path(subprocess.check_output(["cc","-print-file-name=libasound.so.2"],text=True).strip()).resolve(strict=True)
    root.mkdir(exist_ok=True)
    link=root/"libasound.so"
    if not link.exists(): link.symlink_to(path)
    (root/"alsa.pc").write_text(f"Name: alsa\nDescription: installed ALSA runtime\nVersion: {version}\nLibs: -L{root} -lasound\n")
    os.environ["PKG_CONFIG_PATH"]=os.pathsep.join(filter(None, [str(root), os.getenv("PKG_CONFIG_PATH")]))
