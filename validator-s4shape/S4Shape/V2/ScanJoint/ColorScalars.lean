import S4Shape.V2.ScanJoint.ColorLoop
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorScalars

-- @ref LLP 0002.003#118-s4-the-route — literal color setup and count guards preserve the same scalar and read footprint.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanSplit.Quoted (left right colorCaptureInput)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def init := left (left (arm true .color))
def capture := right (left (right (left (arm true .color))))
def guard := right (right (left (arm true .color)))
def post := right (arm true .color)

theorem arm_shape : arm true .color = .seq (.seq init (.seq (.seq loop capture) guard)) post := rfl

theorem init_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (inside : pos < finish) (bound : finish ≤ a.n) :
    ∃ out, exec a m (env pos finish) init = .ok (out,.normal) ∧
      Hoare.Symbolic.read out "i@1393" = .ok (u64 (pos+1)) := by
  have safe := safe_size_add pos 1 (by omega)
  have sum : BitVec.ofNat 64 pos + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1) := (BitVec.ofNat_add pos 1).symm
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; joint_color_certificate),?_⟩
  simp [Hoare.Symbolic.read,List.find?,Option.toExcept,env,u64,sum]

theorem capture_certificate (a : EntryInput) (m : Mem) (begin next finish : Nat) :
    exec a m (colorCaptureInput begin next finish) capture = .ok (colorCaptureInput begin next finish,.normal) := rfl

theorem guard_certificate (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (ordered : begin ≤ next) (small : next ≤ 9007199254740991) :
    exec a m (colorCaptureInput begin next finish) guard = .ok (colorCaptureInput begin next finish,.normal) := by
  have safe := safe_size_sub next begin ordered small
  change execControl _ _ _ _ _ _ = _
  repeat' first
  | control_step
  | solve | simp [*,colorCaptureInput,exec,keep,ScanSplit.Quoted.quoteKeep,Scan.scanReadonly,
      Hoare.Symbolic.eval,Hoare.Symbolic.read,List.find?,Option.toExcept,Value.asBool,u64,Width.bits,
      Bind.bind,Except.bind,Pure.pure,Except.pure] <;> (first | rfl | omega)
  | solve | rfl

#print axioms init_certificate
#print axioms guard_certificate
end S4Shape.V2.ScanJoint.Quoted.Color
