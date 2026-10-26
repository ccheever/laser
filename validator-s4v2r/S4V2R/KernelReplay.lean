import S4V2R.SourceAudit

/-!
[inferred] Re-read object declarations and submit them to Lean's kernel, so
admissions hidden by elaborator environment manipulation cannot earn a receipt.
[observed] Fresh replay exceeded 900 seconds on 2026-10-25 (23.8 GiB sampled
peak RSS). A prefix replay exceeded 40 GB; `ZContract` alone passes 38 GB
(its `decide +kernel` proof of `program_contract`). Exact named modules run in
separate processes; declarations imported from other modules remain trusted by
this per-build replay.
[inferred] The per-build replay therefore covers the S4 headline, audit and literal modules
only; the full closure, `ZContract` included, is replayed once per merge to main
and the result recorded in LLP 0002.003 §11.7.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — replay the actual named proof objects.
-/
namespace S4V2R.Audit
open Lean Elab Term

elab "v2r_toolchain_root%" : term => do
  return toExpr (← IO.FS.realPath ((← IO.appDir) / "..")).toString

private def toolchainRoot : System.FilePath := System.FilePath.mk v2r_toolchain_root%

-- The checker CLI has no heap-limit flag. Keep its PID in the parent that
-- launches it, and stop before the shared machine's 40-GB lane limit.
private def guardedChecker : String := r#"
import ctypes, resource, subprocess, sys, time
libproc = ctypes.CDLL('/usr/lib/libproc.dylib')
libproc.proc_pidinfo.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64,
                               ctypes.c_void_p, ctypes.c_int]
started = time.monotonic()
child = subprocess.Popen([sys.argv[1], 'LaserReplay'],
                         stdout=subprocess.PIPE, stderr=subprocess.PIPE)
peak = 0
misses = 0
failure = None
while child.poll() is None:
    info = ctypes.create_string_buffer(96)
    size = libproc.proc_pidinfo(child.pid, 4, 0, info, 96)
    if size:
        misses = 0
        peak = max(peak, int.from_bytes(info.raw[8:16], sys.byteorder))
    elif child.poll() is None:
        # libproc loses a child while it tears down its heap, before poll sees
        # the exit; fail only after about 2 s of consecutive lost samples.
        misses += 1
        if misses >= 20:
            failure = 'cannot measure kernel replay memory'
    if peak > 38_000_000_000:
        failure = 'kernel replay exceeded 38 GB guard (40 GB lane limit)'
    if time.monotonic() - started > 900:
        failure = 'kernel replay exceeded 900 seconds'
    if failure:
        child.terminate()
        try:
            stdout, stderr = child.communicate(timeout=5)
        except subprocess.TimeoutExpired:
            child.kill()
            stdout, stderr = child.communicate()
        break
    try:
        stdout, stderr = child.communicate(timeout=0.1)
    except subprocess.TimeoutExpired:
        continue
else:
    stdout, stderr = child.communicate()
peak = max(peak, resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
if peak > 38_000_000_000:
    failure = 'kernel replay exceeded 38 GB guard (40 GB lane limit)'
sys.stdout.buffer.write(stdout)
sys.stderr.buffer.write(stderr)
print('replay seconds=%.3f peak_rss_bytes=%d' %
      (time.monotonic() - started, peak), flush=True)
if failure:
    print(failure, file=sys.stderr)
sys.exit(1 if failure or child.returncode else 0)
"#

private def replayModule (name : Name) : IO Unit := IO.FS.withTempDir fun directory => do
  let library := repositoryRoot / "validator-s4v2r/.lake/build/lib/lean"
  let baseLibrary := repositoryRoot / "validator/.lake/build/lib/lean"
  let homesLibrary := repositoryRoot / "validator-s4homes/.lake/build/lib/lean"
  let shapeLibrary := repositoryRoot / "validator-s4shape/.lake/build/lib/lean"
  let original := modToFilePath library name "olean"
  -- leanchecker treats arguments as prefixes. An exact-byte copy under a fresh
  -- module filename selects only this object; its imports retain their names.
  -- Copy every available part, including private proof bodies in module mode.
  let alias := directory / "LaserReplay.olean"
  for level in #[OLeanLevel.exported, OLeanLevel.server, OLeanLevel.private] do
    let source := level.adjustFileName original
    if ← source.pathExists then
      IO.FS.writeBinFile (level.adjustFileName alias) (← IO.FS.readBinFile source)
    else if level == .exported then
      throw (IO.userError s!"missing replay object: {source}")
  let started ← IO.monoMsNow
  let output ← IO.Process.output {
    cmd := "python3"
    args := #["-I", "-c", guardedChecker, (toolchainRoot / "bin/leanchecker").toString]
    cwd := some (repositoryRoot / "validator-s4v2r")
    env := #[("LEAN_SYSROOT", some toolchainRoot.toString),
      ("LEAN_PATH", some (System.SearchPath.toString [directory, library, shapeLibrary, homesLibrary, baseLibrary])),
      ("LEAN_NUM_THREADS", some "1")] }
  unless output.exitCode == 0 do
    throw (IO.userError s!"kernel replay failed for {name}:\n{output.stdout}{output.stderr}")
  IO.println s!"Kernel replay passed for {name} in {(← IO.monoMsNow) - started} ms"
  IO.print output.stdout
  IO.print output.stderr

def replayKernel (variant : Name) : IO Unit := do
  for name in #[variant ++ `Assembly, `S4V2R.Axioms,
      variant ++ `DeployedImage, variant ++ `Literal, variant ++ `MetadataLiteral] do
    replayModule name

end S4V2R.Audit
