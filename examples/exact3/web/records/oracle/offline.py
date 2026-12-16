"""Optional Linux test runner for a checkout with no network permission."""
import ctypes as c
import errno
import os
import socket
import sys


class Arg(c.Structure):
    _fields_ = [('arg', c.c_uint), ('op', c.c_int), ('a', c.c_uint64), ('b', c.c_uint64)]


def restrict(bind_only):
    lib = c.CDLL('libseccomp.so.2')
    lib.seccomp_init.restype = c.c_void_p
    ctx = c.c_void_p(lib.seccomp_init(0x7fff0000))  # SCMP_ACT_ALLOW
    if not ctx:
        raise RuntimeError('cannot initialize offline runner')
    if bind_only:
        # The server fixture binds two ephemeral loopback ports before
        # building the site. No connections or packet exchange are needed.
        for name in (b'connect', b'accept', b'accept4', b'sendto', b'sendmsg', b'sendmmsg'):
            call = lib.seccomp_syscall_resolve_name(name)
            if lib.seccomp_rule_add_array(ctx, 0x50000 | errno.EPERM, call, 0, None):
                raise RuntimeError('cannot apply offline connection rule')
    else:
        call = lib.seccomp_syscall_resolve_name(b'socket')
        for family in [socket.AF_INET, socket.AF_INET6]:
            if lib.seccomp_rule_add_array(ctx, 0x50000 | errno.EPERM, call, 1,
                                          c.byref(Arg(0, 4, family, 0))):
                raise RuntimeError('cannot apply offline socket rule')
    if lib.seccomp_load(ctx):
        raise RuntimeError('cannot load offline socket rules')
    lib.seccomp_release(ctx)


if __name__ == '__main__':
    bind_only = sys.argv[1] == '--bind-only'
    if bind_only:
        sys.argv.pop(1)
    restrict(bind_only)
    os.execvp(sys.argv[1], sys.argv[1:])
