import SInline.Integration.Context

/-! [inferred] Replay the selected headline, statement pins, literal proofs and
integration audit in separate kernel processes. Imported proof objects remain
trusted by this bounded replay, as on the original five-image path.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — generate receipts only after source binding and bounded kernel replay.
-/
-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — extend the existing receipt boundary to the proved v2 layout.
namespace SInline.Integration
open Lean Elab Term

elab "route_toolchain_root%" : term => do
  return toExpr (← IO.FS.realPath ((← IO.appDir) / "..")).toString

private def processOptions : Options :=
  Options.empty.set S4V2R.Audit.kernelCheckOption v2r_kernel_options%

private def toolchainRoot : System.FilePath := System.FilePath.mk route_toolchain_root%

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

private def replayModule (selection : String) (name : Name) : IO Unit := IO.FS.withTempDir fun directory => do
  let libraries := (packages selection).map fun package =>
    repositoryRoot / System.FilePath.mk package / ".lake/build/lib/lean"
  let original := modToFilePath libraries.back! name "olean"
  let alias := directory / "LaserReplay.olean"
  for level in #[OLeanLevel.exported, OLeanLevel.server, OLeanLevel.private] do
    let source := level.adjustFileName original
    if ← source.pathExists then
      IO.FS.writeBinFile (level.adjustFileName alias) (← IO.FS.readBinFile source)
    else if level == .exported then throw (IO.userError s!"missing replay object: {source}")
  let output ← IO.Process.output {
    cmd := "python3"
    args := #["-I", "-c", guardedChecker, (toolchainRoot / "bin/leanchecker").toString]
    cwd := some (repositoryRoot / ("validator-" ++ selection))
    env := #[("LEAN_SYSROOT", some toolchainRoot.toString),
      ("LEAN_PATH", some (System.SearchPath.toString (directory :: libraries.toList))),
      ("LEAN_NUM_THREADS", some "1")] }
  unless output.exitCode == 0 do
    throw (IO.userError s!"kernel replay failed for {name}:\n{output.stdout}{output.stderr}")
  IO.println s!"Kernel replay passed for {name}"
  IO.print output.stdout
  IO.print output.stderr

private def contents (selection : String) : IO Json := do
  let files ← sourceFiles repositoryRoot (roots selection)
  let words := s!"showcase/lexer/arm-d/image/{selection}/lexer-image.words"
  let hashes ← sourceHashes (files ++ configuration selection ++ #[words])
  return Json.mkObj [("format", toJson s!"laser-{selection}-literal-receipt-v1"),
    ("sourceRoots", toJson (roots selection)), ("sha256", hashes)]

def writeReceipt (selection : String) (owner : Name) (snapshot : String) (args : List String) : IO Unit := do
  unless args.isEmpty && selections.contains selection do throw (IO.userError "invalid receipt arguments")
  let cwd ← IO.FS.realPath (← IO.currentDir)
  unless cwd == repositoryRoot / ("validator-" ++ selection) do
    throw (IO.userError "run the receipt from its selected package in the compiled checkout")
  S4V2R.Audit.checkKernelOptions processOptions
  checkCompiled selection snapshot
  let _ ← checkSources selection
  let before ← contents selection
  let target := owner ++ `Integration.Axioms
  let audit ← IO.Process.output {
    cmd := "lake"
    args := #["build", target.toString]
    cwd := some cwd
    env := #[("LAKE_JOBS", some "1"), ("LEAN_NUM_THREADS", some "1")] }
  unless audit.exitCode == 0 do throw (IO.userError s!"image audit failed:\n{audit.stdout}{audit.stderr}")
  IO.print audit.stdout
  IO.print audit.stderr
  -- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — replay the closed bridge headline rather than the older conditional assembly.
  let headline := if selection == "inline" then owner ++ `Complete
    else if selection == "dscan" then owner ++ `Split.Bridge.Headline
    else if selection == "layout" then owner ++ `Proved else owner ++ `Headline
  for name in #[headline, owner ++ `Integration.Literal, owner ++ `Integration.StatementPins, target] do
    replayModule selection name
  checkCompiled selection snapshot
  let receipt ← contents selection
  unless before == receipt do throw (IO.userError "receipt sources changed during kernel replay")
  let destination := repositoryRoot / s!"showcase/lexer/arm-d/image/{selection}/literal-receipt.json"
  let text := receipt.compress ++ "\n"
  let previous ← if ← destination.pathExists then IO.FS.readFile destination else pure ""
  if previous != text then IO.FS.writeFile destination text
  IO.println s!"literal receipt current: {destination}"

end SInline.Integration
