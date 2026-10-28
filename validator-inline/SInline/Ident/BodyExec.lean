import SInline.Ident.Code

-- @ref LLP 0002.003#118-s4-the-route — reuse V2's one-step identifier classification proof through the generic alpha rule.
namespace SInline.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

 theorem range_body_exec (a : EntryInput) (m : Mem) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (gap : cursor < limit) (bound : limit ≤ a.n) :
    ∃ env, rangeExec a m (rangeEnv start limit cursor) identBody =
        .ok (env,if identAdmit a m cursor limit then .normal else .breakLoop) ∧
      Hoare.Symbolic.read env (names "i@857") =
        .ok (u64 (if identAdmit a m cursor limit then cursor+1 else cursor)) := by
  obtain ⟨env,executed,readCursor⟩ := S4Shape.V2.IdentProof.range_body_exec a m start limit cursor hn gap bound
  let sourceAtom := Primitive.rangeReadAtom S4Shape.V2.IdentProof.identLocals S4Shape.V2.IdentProof.rangeProtected
    a m "i@857" "$shapeNext" {} (shapeFetch a m)
  let targetAtom := Primitive.rangeReadAtom identLocals rangeProtected a m (names "i@857") (names "$shapeNext") {} (shapeFetch a m)
  have atom_eq : sourceAtom = S4Shape.V2.IdentProof.rangeReadAtom S4Shape.V2.IdentProof.identLocals
      S4Shape.V2.IdentProof.rangeProtected a m "i@857" "$shapeNext" {} (S4Shape.V2.IdentProof.shapeFetch a m) := by
    funext env stmt
    unfold sourceAtom Primitive.rangeReadAtom S4Shape.V2.IdentProof.rangeReadAtom
    split <;> rfl
  have sourceRun : execControl sourceAtom S4Shape.V2.IdentProof.identLocals S4Shape.V2.IdentProof.rangeProtected
      (sourceLengths a) (S4Shape.V2.IdentProof.rangeEnv start limit cursor) S4Shape.V2.IdentProof.identBody =
      .ok (env,if identAdmit a m cursor limit then .normal else .breakLoop) := by
    rw [atom_eq]
    exact executed
  have tracked := ControlEmbed.execution sourceAtom _ _ _ _ _ _ _ sourceRun
  have declarations := Sites.declarations_of_types _ _ _ types
  have mapping : Alpha.ExecutionMap names id S4Shape.V2.IdentProof.identLocals identLocals
      S4Shape.V2.IdentProof.rangeProtected rangeProtected (sourceLengths a) (sourceLengths a)
      (ControlEmbed.lift sourceAtom) (ControlEmbed.lift targetAtom) (Alpha.TrackedRelation names Eq) :=
    Alpha.executionMap Sites.ident00_names (fun _ => Sound.refl _) declarations writable
      (fun s t stmt s' out paired run => lifted_read_alpha names _ _ _ _ a m "i@857" "$shapeNext" {}
        (shapeFetch a m) Sites.ident00_names declarations writable s t paired run)
  obtain ⟨after,targetRun,related⟩ := Alpha.execution mapping S4Shape.V2.IdentProof.identBody
    (S4Shape.V2.IdentProof.rangeEnv start limit cursor,()) (rangeEnv start limit cursor,())
    ⟨Alpha.renameEnv_related names Sites.ident00_names _,rfl⟩ tracked
  rcases after with ⟨after,⟨⟩⟩
  refine ⟨after,ControlEmbed.reflect_execution targetAtom _ _ _ _ _ _ _ targetRun,?_⟩
  exact related.1 "i@857" _ readCursor

#print axioms range_body_exec
end SInline.Ident
