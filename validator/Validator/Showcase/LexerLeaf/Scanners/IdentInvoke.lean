import Validator.Showcase.LexerLeaf.Scanners.IdentCall
import Validator.Showcase.LexerLeaf.Scanners.IdentEnd
import Validator.Showcase.LexerLeaf.Scanners.ReadCall

/-!
[inferred] Vendor scans consume the identifier summary without opening its body.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — ranked identifier call composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {start limit : Nat} {dst : Name}

theorem ident_source (source : Source a c) : Source a (identCallee a c dst start limit) := by
  constructor
  · apply context_restrict (t := identCallee a c dst start limit) source.1 rfl rfl
    · apply nodup_distinct
      change ("b" :: (c.frame.buffers.filter (·.role == .constant)).map (·.name)).Nodup
      refine List.nodup_cons.mpr ⟨?_,?_⟩
      · intro hb
        obtain ⟨b,hb,hn⟩ := List.mem_map.mp hb
        exact source_pool_names source.2 source.1.2.1 b hb hn
      · exact (distinct_nodup source.1.2.1).sublist (List.Sublist.map _ List.filter_sublist)
    · intro b hb
      change b ∈ _ :: _ at hb
      rcases List.mem_cons.mp hb with rfl | hb
      · exact buffer_member source.2
      · exact (List.mem_filter.mp hb).1
  · rfl

theorem ident_inputs (a : EntryInput) (c : Config) (dst : Name) (start limit : Nat) :
    Inputs (identCallee a c dst start limit) [("start@811",u64 start),("limit@824",u64 limit)] := by
  intro pair hp
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl | rfl <;>
    simp (disch := omega) [identCallee,identFrame,Frame.read,Frame.binding,List.find?,State.setCell,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem call_ident_end (source : Source a c) (distinct : CellDistinct c.frame) (live : Live c)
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
        (start < limit → wordByte (byteAt a c.state.mem start) = true → start < result)) ∧
      t.frame = c.frame ∧ AllocReadEffect readonly c.frame c.state t.state ∧
      c.frame.read t.state dst = .ok (u64 result) ∧
      (∀ n, n ≠ dst → c.frame.read t.state n = c.frame.read c.state n) := by
  let callee := identCallee a c dst start limit
  let Q : Nat → Prop := fun result => start ≤ result ∧ result ≤ limit ∧
    (start < limit → wordByte (byteAt a c.state.mem start) = true → start < result)
  let pre : Assertion := fun d => d.frame.function = "ident_end" ∧ Entry LaserFragment.fn_945 callee d ∧
    Source a d ∧ start ≤ limit ∧ limit ≤ a.n ∧ Inputs d [("start@811",u64 start),("limit@824",u64 limit)]
  have summary : Triple lexerS3 a pre LaserFragment.fn_945.body (returns fun vs t =>
      ∃ result, vs = [u64 result] ∧ Q result ∧ Effect LaserFragment.fn_945 callee t (fun _ => False)) := by
    apply triple_consequence (ident_end a callee start limit LaserFragment.fn_945 (by rfl))
      (fun _ h => h)
    intro exit_ vs t h
    cases exit_ <;> simp only [Posts.at,returns] at h
    case returned =>
      obtain ⟨⟨result,he,hlo,hhi,progress⟩,effect⟩ := h
      exact ⟨result,he,⟨hlo,hhi,progress⟩,effect⟩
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

#print axioms call_ident_end
end Validator.Showcase.FragmentV1.Lexer.Scanners
