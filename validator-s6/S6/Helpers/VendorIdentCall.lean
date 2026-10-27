import S6.Helpers.VendorModel

-- @ref LLP 0002.003.001#8-the-s6-pilot — retain the exact callee history while resuming its actual caller frame.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {start limit : Nat} {dst : Name}

theorem call_ident_history (source : Source a c) (distinct : CellDistinct c.frame) (live : Live c)
    (rank : 1 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function)
    (hs : start ≤ limit) (hl : limit ≤ a.n)
    (arg1 arg2 dst : Name) (ba1 ba2 bd : Binding) (site : Site)
    (harg1 : c.frame.binding arg1 = .ok ba1) (hread1 : c.frame.read c.state arg1 = .ok (u64 start))
    (harg2 : c.frame.binding arg2 = .ok ba2) (hread2 : c.frame.read c.state arg2 = .ok (u64 limit))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w64 .unsigned .size)
    (unprotected : dst ∉ readonly) :
    ∃ result t, Checked lexerS3 a (.call [dst] "ident_end" [.buffer "b",.value (.local arg1),.value (.local arg2)] site) c .normal [] t ∧
      (start ≤ result ∧ result ≤ limit ∧
        (Surface.Prefix (fun i => identAdmit a c.state.mem i limit) start result ∧ identAdmit a c.state.mem result limit = false)) ∧
      t.frame = c.frame ∧ AllocReadEffect readonly c.frame c.state t.state ∧
      c.frame.read t.state dst = .ok (u64 result) ∧
      (∀ n, n ≠ dst → c.frame.read t.state n = c.frame.read c.state n) := by
  let callee := identCallee a c dst start limit
  let Q : Nat → Prop := fun result => start ≤ result ∧ result ≤ limit ∧
    (Surface.Prefix (fun i => identAdmit a c.state.mem i limit) start result ∧ identAdmit a c.state.mem result limit = false)
  let pre : Assertion := fun d => d.frame.function = "ident_end" ∧ Entry LaserFragment.fn_945 callee d ∧
    Source a d ∧ start ≤ limit ∧ limit ≤ a.n ∧ Inputs d [("start@811",u64 start),("limit@824",u64 limit)]
  have summary : Triple lexerS3 a pre LaserFragment.fn_945.body (returns fun vs t =>
      ∃ result, vs = [u64 result] ∧ Q result ∧ Effect LaserFragment.fn_945 callee t (fun _ => False)) := by
    apply Checked.triple
    intro d hd
    obtain ⟨_,⟨rfl,ready⟩,dsource,ds,dl,di⟩ := hd
    obtain ⟨result,last,checked,frame,effect,lo,hi,stop,history⟩ := ident_joint a callee start limit ready dsource ds dl di
    exact ⟨.returned,[u64 result],last,checked,result,rfl,⟨lo,hi,history,stop⟩,
      effect_of_alloc_read ready frame (checked_callers checked) effect⟩
  have admitted : pre callee :=
    ⟨rfl,⟨rfl,ident_ready live.fresh rank ranks⟩,ident_source source,hs,hl,ident_inputs a c dst start limit⟩
  apply read_call c callee LaserFragment.fn_945 dst "ident_end"
    [.buffer "b",.value (.local arg1),.value (.local arg2)] site u64 Q (.int .w64 .unsigned .size) pre
    (ident_prepare source rank ranks live.bounds arg1 arg2 dst ba1 ba2 bd harg1 hread1 harg2 hread2 hdst htype)
    rfl admitted summary rfl rfl rfl (by change c.state.nextCell ≤ c.state.nextCell+68; omega) ?_ ?_ rfl rfl
    (fun _ => rfl) distinct live.bounds bd hdst htype unprotected
  · intro cell hc
    simp [callee,identCallee,State.setCell,show cell ≠ c.state.nextCell from by omega,
      show cell ≠ c.state.nextCell+1 from by omega]
  · intro b hb
    have hm : b.cell ∈ callee.frame.bindings.map (·.cell) := List.mem_map.mpr ⟨b,hb,rfl⟩
    change b.cell ∈ (identFrame c.state.nextCell _).bindings.map (·.cell) at hm
    rw [ident_frame_cells] at hm
    obtain ⟨j,hj,he⟩ := List.mem_map.mp hm
    omega

#print axioms call_ident_history
end S6.Pilot
