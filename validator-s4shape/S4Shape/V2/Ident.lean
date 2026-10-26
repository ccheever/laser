import S4Shape.V2.IdentVariant
import S4Shape.Cells

-- @ref LLP 0002.003#118-s4-the-route — assemble exact ident equality from the frozen first-stop proof and the one remaining V row.
namespace S4Shape.V2
open S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Showcase.FragmentV1.Lexer.Scanners V2.IdentProof S4Shape.IdentProof S4Shape.IdentProof.Frozen
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem ident_refines : IdentRefines := by
  intro af av c d pre entries same contract pools
  rcases pre with ⟨start,limit,entry,source,hstart,hlimit,inputs⟩
  have pre' : FrozenIdentEntry af c c start limit := ⟨entry,source,hstart,hlimit,inputs⟩
  have summary := frozen_ident_exact af c start limit LaserFragment.fn_945 (by rfl)
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ := summary c ⟨entries.frozenReady.1,pre'⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    obtain ⟨⟨j,values,stop⟩,effectF⟩ := post
    subst vs
    obtain ⟨jv,u,nv,variant,safeV,immutableV,stopV,effectV⟩ :=
      variant_ident_exact af av c d start limit pre' entries same contract pools
    have equal := first_stop_unique (fun i => identAdmit af c.state.mem i limit) stop stopV
    subst jv
    have formals : ∀ name ∈ LaserFragment.fn_945.params.flatMap paramNames,
        t.frame.read t.state name = u.frame.read u.state name := by
      intro name member
      obtain ⟨_,_,_,_,_,_,_,formalF,_⟩ := effectF
      obtain ⟨_,_,_,_,_,_,_,formalV,_⟩ := effectV
      have memberV : name ∈ shapeIdent.params.flatMap paramNames := by rw [entries.parameterModes]; exact member
      exact (formalF name member (by simp)).trans
        ((entries.formals name member).trans (formalV name memberV (by simp)).symm)
    have cells := caller_cells_equal entries effectF effectV formals
    have bytes : PublicEqual (Public af) t u := by
      intro addr member
      obtain ⟨_,_,_,_,frameF,_,_,_,_⟩ := effectF
      obtain ⟨_,_,_,_,frameV,_,_,_,_⟩ := effectV
      obtain ⟨memF,initF⟩ := frameF addr (by simp)
      obtain ⟨memV,initV⟩ := frameV addr (by simp)
      obtain ⟨mem,init⟩ := entries.memory addr member
      exact ⟨memF.trans (mem.trans memV.symm),initF.trans (init.trans initV.symm)⟩
    exact ⟨[u64 j],t,u,n,nv,segment,variant,safe,safeV,immutable,immutableV,bytes,formals,cells,effectF,effectV⟩

#print axioms ident_refines
end S4Shape.V2
