import S4Shape.V2.ScanJoint.PunctRead
import S4Shape.V2.ScanJoint.Candidate
import Validator.Showcase.LexerCore.ScanIdentPunct.Depth

-- @ref LLP 0002.003#118-s4-the-route — literal punctuation cursor and bracket updates precede the shared commit boundary.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def punctTailKeep := ScanSplit.IdentPunct.postRO ++ ["kind@1773"]
def punctTailInput (byte : BitVec 8) (cursor kind depth : Nat) : Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("kind@1773",u32 kind),("s@1319.depth",u64 depth)]
def punctTailReads (byte : BitVec 8) (cursor kind depth : Nat) : Symbolic.Env :=
  [("i@1393",u64 (cursor+ScanSplit.IdentPunct.punctStep kind)),("kind@1773",u32 kind),
   ("s@1319.depth",u64 (ScanSplit.IdentPunct.closed byte (ScanSplit.IdentPunct.opened byte depth)))]

theorem punct_tail_certificate (variant : Bool) (byte : BitVec 8) (cursor kind depth : Nat)
    (cb : cursor ≤ 16777214) (kb : kind ≤ 41) (db : depth+1 ≤ 16777214) :
    ∃ out, pureExec (locals variant) punctTailKeep (punctTailInput byte cursor kind depth)
      (punctLast variant) = .ok (out,.normal) ∧
      ∀ nv ∈ punctTailReads byte cursor kind depth, Symbolic.read out nv.1 = .ok nv.2 := by
  have c64 : cursor < 2^64 := by omega
  have d64 : depth < 2^64 := by omega
  have d164 : depth+1 < 2^64 := by omega
  have k32 : kind < 2^32 := by omega
  have subBits : ∀ (_ : 0 < depth), BitVec.ofNat 64 depth - 1#64 = BitVec.ofNat 64 (depth-1) := by
    intro pos
    exact ofNat64_sub depth 1 (by omega) (by omega)
  have add1 := safe_size_add cursor 1 (by omega : cursor+1 ≤ 9007199254740991)
  have add2 := safe_size_add cursor 2 (by omega : cursor+2 ≤ 9007199254740991)
  have depthAdd := safe_size_add depth 1 (by omega : depth+1 ≤ 9007199254740991)
  have subValue : ∀ (_ : 0 < depth), evalBinary .sub .unsigned (u64 depth) (u64 1) = .ok (u64 (depth-1)) := by
    intro positive
    simp [u64,unsigned_sub,Width.bits,ofNat64_sub depth 1 (by omega),show 1 ≤ depth by omega]
  by_cases pair : kind ≤ 22
  all_goals by_cases positive : 0 < depth
  all_goals have subSafe := fun h : 1 ≤ depth => safe_size_sub depth 1 h (by omega : depth ≤ 9007199254740991)
  all_goals by_cases bracket : byte = 40#8 ∨ byte = 91#8 ∨ byte = 123#8 ∨ byte = 41#8 ∨ byte = 93#8 ∨ byte = 125#8
  all_goals first
    | (rcases bracket with rfl | rfl | rfl | rfl | rfl | rfl)
    | (simp only [not_or] at bracket; rcases bracket with ⟨ne40,ne91,ne123,ne41,ne93,ne125⟩)
  all_goals cases variant <;> refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | joint_control_step
    | solve | simp (disch := omega) [*,punctTailInput,punctTailKeep,ScanSplit.IdentPunct.postRO,
        ScanSplit.IdentPunct.extra,Scan.scanReadonly,ScanSplit.IdentPunct.punctStep,
        Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,Value.asBool,
        u8,u32,u64,unsigned_eq,byte_eq_eval,unsigned_le,unsigned_gt,unsigned_add,
        Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt,←BitVec.ofNat_add,Ty.accepts,
        Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq] <;>
        (first | rfl | omega | constructor <;> rfl)),?_⟩
  all_goals
    intro nv member
    simp only [punctTailReads,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl <;>
      simp [*,punctTailInput,Symbolic.read,List.find?,Option.toExcept,ScanSplit.IdentPunct.punctStep,
        ScanSplit.IdentPunct.closed,ScanSplit.IdentPunct.opened,ScanSplit.IdentPunct.opens,
        ScanSplit.IdentPunct.closes,u64,u32,Width.bits]

#print axioms punct_tail_certificate
end S4Shape.V2.ScanJoint.Identifier
