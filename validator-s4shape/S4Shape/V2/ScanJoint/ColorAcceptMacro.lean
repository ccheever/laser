import S4Shape.V2.ScanJoint.ColorInvalid
import S4Shape.V2.ScanJoint.ColorAtAtom

-- @ref LLP 0002.003#118-s4-the-route — finite color count and following-byte acceptance in both actual instruction streams.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

macro "joint_color_accept_certificate" : tactic => `(tactic| (
  repeat' first
  | joint_control_step
  | control_step
  | apply ScanSplit.Quoted.color_word_call
  | apply ScanSplit.Quoted.color_dash_call
  | apply at_call false
  | apply at_call true
  | solve | simp (disch := omega) [*,countOut,countInitOut,countInput,
      ScanSplit.Quoted.colorCaptureInput,ScanSplit.Quoted.colorPostInput,
      postKeep,ScanSplit.Quoted.routeKeep,Scan.scanKeep,Scan.scanReadonly,
      Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
      Hoare.Symbolic.eval,Hoare.Symbolic.read,List.find?,Option.toExcept,Ty.accepts,Value.asBool,
      show (Width.w64 == Width.w64) = true from rfl,
      show (Width.w8 == Width.w8) = true from rfl,
      Width.bits,integer,atDest,u64,u8,unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,bits_beq,
      Validator.Showcase.FragmentV1.Hoare.unsigned_eq,Validator.Showcase.FragmentV1.Hoare.unsigned_ge,Validator.Showcase.FragmentV1.Hoare.unsigned_le,
      BitVec.toNat_ofNat,BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq,Nat.mod_eq_of_lt,Nat.reduceMod,
      Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq] <;>
      (first | rfl | omega | constructor <;> rfl)
  | solve | rfl))

end S4Shape.V2.ScanJoint.Quoted.Color
