import SShape.Split.Values.TunedMonitor

/-! [observed] Check that register allocation retains the reserved frame
base on every direct frame-memory operation. -/
namespace SDscan.Split.HelperIdent.FrameScope
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def tuneFrame (index : Nat) : Bool :=
  match STune.Certificate.source index with
  | .memory _ _ _ 6 _ => STune.Certificate.selected index |>.toList.all (fun i => match i with
    | .memory _ _ _ rn _ => rn == 6
    | _ => false)
  | _ => true

def tuneFrameChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (6027-64*chunk))).all (fun j => tuneFrame (64*chunk+j))

#eval IO.println s!"Tuned frame-base failures: {((List.range 6027).filter (fun i => !tuneFrame i))}"
end SDscan.Split.HelperIdent.FrameScope
