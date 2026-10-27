import SInline.Ident.LoopModel

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — discharge the generic body's whole-loop obligation with V2's first-stop interface.
namespace SInline.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

noncomputable def sourceAtom (start limit result : Nat) := loopAtom S4Shape.V2.IdentProof.rangeLoop
  "i@857" "start@811" "limit@824" start limit result

noncomputable def targetAtom (start limit result : Nat) := loopAtom rangeLoop
  (names "i@857") (names "start@811") (names "limit@824") start limit result

def parameters (start limit : Nat) : Hoare.Symbolic.Env := [("start@811",u64 start),("limit@824",u64 limit)]

theorem source_execution (start limit result : Nat) :
    execTrackedControl (sourceAtom start limit result) S4Shape.V2.IdentProof.identLocals S4Shape.V2.IdentProof.rangeProtected
      noLengths (parameters start limit,()) S4Shape.V2.shapeIdent.body =
    .ok ((S4Shape.V2.IdentProof.rangeEnv start limit result,()),.returned [u64 result]) := by
  classical
  rw [S4Shape.V2.IdentProof.ident_body]
  simp [S4Shape.V2.IdentProof.identCode,S4Shape.V2.IdentProof.rangeLoop,S4Shape.V2.IdentProof.rangeCond,block,List.foldr,
    execTrackedControl,sourceAtom,loopAtom,parameters,S4Shape.V2.IdentProof.rangeEnv,
    S4Shape.V2.IdentProof.identLocals,S4Shape.V2.IdentProof.addedLocals,S4Shape.V2.IdentProof.rangeProtected,
    Hoare.Symbolic.eval,Hoare.Symbolic.evalList,Hoare.Symbolic.read,List.find?,Option.toExcept,
    Ty.accepts,u64,show (Width.w64 == Width.w64) = true from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem loop_alpha (start limit result : Nat) (s t : Hoare.Symbolic.Env × Unit)
    (paired : Alpha.TrackedRelation names Eq s t)
    (run : sourceAtom start limit result s stmt = .ok (s',out)) :
    ∃ t', targetAtom start limit result t (Alpha.statement names id stmt) = .ok (t',out) ∧
      Alpha.TrackedRelation names Eq s' t' := by
  classical
  unfold sourceAtom loopAtom at run
  split at run
  next facts =>
    rcases facts with ⟨rfl,readCursor,readStart,readLimit⟩
    cases run
    refine ⟨(rangeEnv start limit result,()),?_,Alpha.renameEnv_related names Sites.ident00_names _,rfl⟩
    unfold targetAtom
    rw [loop_eq]
    simp only [loopAtom,paired.1 "i@857" _ readCursor,paired.1 "start@811" _ readStart,
      paired.1 "limit@824" _ readLimit,true_and,and_self,↓reduceIte]
    rfl
  next different => contradiction

#print axioms source_execution
#print axioms loop_alpha
end SInline.Ident
