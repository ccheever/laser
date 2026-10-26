import S4Shape.V2.RootJoint.BlankCode
import Validator.Showcase.LexerCore.RootPhysical.BlankExec

-- @ref LLP 0002.003#118-s4-the-route — finite blank/comment replay certificate includes the direct lookahead call and its actual branch.
namespace S4Shape.V2.RootJoint.Physical.Blank
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem decl0BEq : shapeRoot.locals.find? (fun d => d.name == "$shortCircuitResult96") = some ⟨"$shortCircuitResult96",.bool,"$shortCircuitResult96"⟩ := rfl
theorem decl1BEq : shapeRoot.locals.find? (fun d => d.name == "$shortCircuitResult102") = some ⟨"$shortCircuitResult102",.bool,"$shortCircuitResult102"⟩ := rfl
theorem decl2BEq : shapeRoot.locals.find? (fun d => d.name == "$loadField98") = some ⟨"$loadField98",.int .w8 .unsigned .machine,"$loadField98"⟩ := rfl
theorem decl3BEq : shapeRoot.locals.find? (fun d => d.name == "$callResult106") = some ⟨"$callResult106",.int .w8 .unsigned .machine,"$callResult106"⟩ := rfl
theorem decl4BEq : shapeRoot.locals.find? (fun d => d.name == "s@5117.base") = some ⟨"s@5117.base",.int .w64 .unsigned .size,"s@5117"⟩ := rfl

def site : Site := ⟨"lexer.lsr",224,38,[]⟩
noncomputable def execute (a : EntryInput) (m : Mem) (known : Symbolic.Env) (stmt : Stmt) :=
  execControl (IdentProof.rangeReadAtom shapeRoot.locals RootPhysical.Blank.names a m
    "pos@5780" "$callResult106" site (byteFetch "b" a.source (a.n+64) m))
    shapeRoot.locals RootPhysical.Blank.names (Scan.sourceLengths a) known stmt

theorem read_cons (env : Symbolic.Env) (n x : Name) (v : Value) :
    Symbolic.read ((n,v)::env) x = if n = x then .ok v else Symbolic.read env x := by
  by_cases h : n = x
  · simp [Symbolic.read,List.find?,h,Option.toExcept]
  · simp [Symbolic.read,List.find?,h,show (n == x) = false from beq_eq_false_iff_ne.mpr h,Option.toExcept]

private theorem size_eq (i j : Nat) (hi : i < 2^64) (hj : j < 2^64) :
    evalBinary .eq .unsigned (.bits .w64 (BitVec.ofNat 64 i)) (.bits .w64 (BitVec.ofNat 64 j)) =
      .ok (.bool (decide (i = j))) := by
  simp [unsigned_eq,bits_beq,Nat.mod_eq_of_lt hi,Nat.mod_eq_of_lt hj]

macro "joint_blank_certificate" : tactic => `(tactic| (
  simp [RootPhysical.Blank.flag, *]
  refine ⟨?_,?_,?_⟩
  rotate_left
  · unfold execute
    rw [code_shape]
    simp (disch := omega) [*,execControl,code, Symbolic.eval,read_cons,IdentProof.rangeReadAtom,
      site,RootPhysical.Blank.names,decl0,decl1,decl2,decl3,decl4,
      controlReadAtom,byteFetch,Scan.sourceLengths,u64,u8,size_eq,unsigned_eq .w8,unsigned_lt,
      RootPhysical.size_add_one,Hoare.CoreRules.safe_size_add,byteAt,BitVec.ofNat_toNat,BitVec.setWidth_eq,
      Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq] <;> rfl
  · simp [read_cons,u64, *]))

theorem branch_exec (a : EntryInput) (m : Mem) (known : Symbolic.Env) (base pos finish next : Nat)
    (hn : a.n ≤ 16777214) (ordered : pos ≤ finish) (bound : finish ≤ a.n)
    (rp : Symbolic.read known "pos@5780" = .ok (u64 pos))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rn : Symbolic.read known "next@5638" = .ok (u64 next))
    (rb : Symbolic.read known "s@5117.base" = .ok (u64 base)) :
    ∃ after, execute a m known blankBranch =
        .ok (after,if RootPhysical.Blank.flag a m pos finish then .continueLoop else .normal) ∧
      Symbolic.read after "s@5117.base" =
        .ok (u64 (if RootPhysical.Blank.flag a m pos finish then next else base)) := by
  classical
  have loadBound : pos < a.n+64 := by omega
  have lookBound : pos+1 < a.n+64 := by omega
  have next64 : pos+1 < 2^64 := by omega
  have index : IdentProof.nextIndex (BitVec.ofNat 64 pos) = pos+1 := by
    simp [IdentProof.nextIndex,BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega : pos < 2^64),Nat.mod_eq_of_lt next64]
  by_cases empty : pos = finish
  · joint_blank_certificate
  · by_cases slash : m (a.source+BitVec.ofNat 64 pos) = 47#8
    · by_cases slashNext : m (a.source+BitVec.ofNat 64 (pos+1)) = 47#8
      · joint_blank_certificate
      · joint_blank_certificate
    · joint_blank_certificate

#print axioms branch_exec
end S4Shape.V2.RootJoint.Physical.Blank
