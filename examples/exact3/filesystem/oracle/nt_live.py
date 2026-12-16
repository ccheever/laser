"""Windows x64 smoke test for the DLL produced by ./check.sh nt."""
import ctypes as c
from pathlib import Path
import os
import sys
import tempfile


class Info(c.Structure):
    _fields_ = [("volume", c.c_uint64), ("number", c.c_uint64), ("size", c.c_uint64),
                ("attributes", c.c_uint32), ("written", c.c_int64), ("changed", c.c_int64)]


class Job(c.Structure):
    _fields_ = [("slot", c.c_uint32), ("generation", c.c_uint32), ("ticket", c.c_uint64)] + [
        (field, c.c_uint32) for field in
        "kind op status error parent child result start end length access options".split()
    ] + [("held", Info), ("info", Info)]


def main():
    assert c.sizeof(Job) == 160 and c.sizeof(Info) == 48
    import _winapi
    assert sys.platform == "win32" and c.sizeof(c.c_void_p) == 8
    driver = c.WinDLL(str(Path(sys.argv[1]).resolve()), use_last_error=True)
    kernel = c.WinDLL("kernel32", use_last_error=True)
    handle, word = c.c_void_p, c.c_uint32

    def bind(fn, result, *args):
        fn.restype = result
        fn.argtypes = args
        return fn

    run = bind(driver.fs_nt_run, word, handle, word, word, word, c.c_uint64,
               c.c_char_p, word, c.POINTER(Job), c.POINTER(handle))
    create = bind(kernel.CreateFileW, handle, c.c_wchar_p, word, word, handle, word, word, handle)
    close = bind(kernel.CloseHandle, word, handle)
    info = bind(kernel.GetFileInformationByHandle, word, handle, c.POINTER(word))
    read = bind(kernel.ReadFile, word, handle, handle, word, c.POINTER(word), handle)

    def identity(h):
        data = (word * 13)()
        if not info(h, data):
            raise c.WinError(c.get_last_error())
        return data[7], data[11] << 32 | data[12]

    with tempfile.TemporaryDirectory() as work:
        root = Path(work) / "root"
        sub = root / "sub"
        sub.mkdir(parents=True)
        (sub / "note").write_bytes(b"held")
        (root / "marker").write_bytes(b"held")
        held = create(str(root), 0x1000a1, 7, None, 3, 0x02200000, None)
        if held == handle(-1).value:
            raise c.WinError(c.get_last_error())
        original = identity(held)
        moved = root.with_name("moved")
        try:
            root.rename(moved)
            sub.mkdir(parents=True)
            (sub / "note").write_bytes(b"replacement")
            _winapi.CreateJunction(str(sub), str(moved / "junction"))
            cases = [("", 0, 0), ("sub", 1, 0), ("sub/note", 2, 0), ("marker", 3, 0), ("sub\\note", 2, 0), ("sub/note", 1, 1),
                     ("missing", 2, 7), ("missing/CON", 2, 1),
                     ("junction", 1, 4), ("junction/note", 2, 4)]
            for i, (path, kind, expected) in enumerate(cases, 1):
                job, out = Job(), handle()
                data = path.encode("utf-16le")
                assert run(held, 1, i, kind, 1, data, len(data), c.byref(job), c.byref(out)) == 0
                try:
                    assert job.op == 0 and job.status == expected, (path, job.status, job.error)
                    assert original == (job.held.volume, job.held.number) == identity(held)
                    assert bool(out) == bool(kind and not expected)
                    if expected == 7:
                        assert job.error in (2, 3)
                    if out:
                        assert identity(out) == (job.info.volume, job.info.number)
                        if kind == 2:
                            buf, n = c.create_string_buffer(12), word()
                            assert read(out, buf, len(buf), c.byref(n), None)
                            assert buf.raw[:n.value] == b"held"
                        if kind == 3:
                            assert job.info.size == 4 and job.info.written and job.info.changed
                finally:
                    if out:
                        assert close(out)
        finally:
            assert close(held)
        print(len(cases), "live NT jobs passed")


if __name__ == "__main__":
    main()
