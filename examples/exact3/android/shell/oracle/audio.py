"""Resolve alsa-sys against the installed Linux runtime, without a system install."""
import ctypes
import os
from pathlib import Path
import shlex
import subprocess
import sys

def configure(work):
    if not sys.platform.startswith('linux'):
        return 'not a Linux build'
    pkg = os.environ.get('PKG_CONFIG', 'pkg-config')
    if subprocess.run([pkg, '--exists', 'alsa']).returncode == 0:
        return 'system alsa.pc'
    # Same runtime-only case as the Exact3 game save-check lane. Ask the
    # compiler's search path for the soname, and the actual library for its
    # version. No headers are needed by the pre-generated alsa-sys bindings.
    cc = shlex.split(os.environ.get('CC', 'cc'))
    soname = 'libasound.so.2'
    found = subprocess.check_output([*cc, '-print-file-name='+soname], text=True).strip()
    path = Path(found)
    if not path.is_file():
        # A compiler may omit the runtime loader's multiarch search path.
        loaded = ctypes.CDLL(soname)
        class DlInfo(ctypes.Structure):
            _fields_ = [('filename', ctypes.c_char_p), ('base', ctypes.c_void_p),
                        ('symbol', ctypes.c_char_p), ('address', ctypes.c_void_p)]
        info = DlInfo()
        dladdr = ctypes.CDLL(None).dladdr
        dladdr.argtypes = [ctypes.c_void_p, ctypes.POINTER(DlInfo)]
        if not dladdr(loaded.snd_asoundlib_version, ctypes.byref(info)):
            raise RuntimeError('cannot locate the installed ALSA runtime')
        path = Path(os.fsdecode(info.filename))
    path = path.resolve(strict=True)
    runtime = ctypes.CDLL(str(path))
    runtime.snd_asoundlib_version.restype = ctypes.c_char_p
    version = runtime.snd_asoundlib_version().decode('ascii')
    root = work/'alsa'
    root.mkdir()
    (root/'libasound.so').symlink_to(path)
    (root/'alsa.pc').write_text('Name: alsa\nDescription: installed ALSA runtime\n'
                                 f'Version: {version}\nLibs: -L"'+str(root)+'" -lasound\n')
    prior = os.environ.get('PKG_CONFIG_PATH')
    os.environ['PKG_CONFIG_PATH'] = str(root) + (os.pathsep + prior if prior else '')
    subprocess.run([pkg, '--exists', 'alsa'], check=True)
    return 'runtime libasound.so.2 '+version
