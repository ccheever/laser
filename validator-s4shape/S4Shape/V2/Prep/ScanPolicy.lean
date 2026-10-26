import S4Shape.V2.Prep.EmitPolicy

-- @ref LLP 0002.003#118-s4-the-route — prove root-to-scan read-only policy from the actual forwarded state and bad-column fields.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

/-- The root's two value formals are distinct from every forwarded scan field. -/
theorem scan_forwarded_readonly
    (state : StateForwarding "s@5117" "s@1319" caller base)
    (bad : ∃ b e, caller.frame.binding "bad_col@6782" = .ok b ∧ base.frame.binding "bad_col@1360" = .ok e ∧ e.cell = b.cell) :
    ForwardedReadonly LaserFragment.fn_935 LaserFragment.fn_934 [] scanMutable caller base := by
  obtain ⟨slots,bundle,entered⟩ := state
  intro name formal
  change name ∈ ["s@1319.ntok","s@1319.nref","s@1319.depth","s@1319.line","s@1319.base","s@1319.seen","s@1319.first","s@1319.second","bad_col@1360"] at formal
  simp only [List.mem_cons,List.not_mem_nil,or_false] at formal
  rcases formal with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · refine ⟨"s@5117.ntok",⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slots.ntok,slots.root⟩,⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩,entered ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slots.ntok,slots.root⟩ (by simp [stateBindings]),bundle.lookup ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intro impossible _
    change "s@5117.ntok" ∈ ["n@4773","tok_cap@4807"] at impossible
    simp at impossible
  · refine ⟨"s@5117.nref",⟨⟨"s@1319.nref",.int .w64 .unsigned .size,"s@1319"⟩,slots.nref,slots.root⟩,⟨⟨"s@5117.nref",.int .w64 .unsigned .size,"s@5117"⟩,slots.nref,slots.root⟩,entered ⟨⟨"s@1319.nref",.int .w64 .unsigned .size,"s@1319"⟩,slots.nref,slots.root⟩ (by simp [stateBindings]),bundle.lookup ⟨⟨"s@5117.nref",.int .w64 .unsigned .size,"s@5117"⟩,slots.nref,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intro impossible _
    change "s@5117.nref" ∈ ["n@4773","tok_cap@4807"] at impossible
    simp at impossible
  · refine ⟨"s@5117.depth",⟨⟨"s@1319.depth",.int .w64 .unsigned .size,"s@1319"⟩,slots.depth,slots.root⟩,⟨⟨"s@5117.depth",.int .w64 .unsigned .size,"s@5117"⟩,slots.depth,slots.root⟩,entered ⟨⟨"s@1319.depth",.int .w64 .unsigned .size,"s@1319"⟩,slots.depth,slots.root⟩ (by simp [stateBindings]),bundle.lookup ⟨⟨"s@5117.depth",.int .w64 .unsigned .size,"s@5117"⟩,slots.depth,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intro impossible _
    change "s@5117.depth" ∈ ["n@4773","tok_cap@4807"] at impossible
    simp at impossible
  · refine ⟨"s@5117.line",⟨⟨"s@1319.line",.int .w32 .unsigned .machine,"s@1319"⟩,slots.line,slots.root⟩,⟨⟨"s@5117.line",.int .w32 .unsigned .machine,"s@5117"⟩,slots.line,slots.root⟩,entered ⟨⟨"s@1319.line",.int .w32 .unsigned .machine,"s@1319"⟩,slots.line,slots.root⟩ (by simp [stateBindings]),bundle.lookup ⟨⟨"s@5117.line",.int .w32 .unsigned .machine,"s@5117"⟩,slots.line,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intro impossible _
    change "s@5117.line" ∈ ["n@4773","tok_cap@4807"] at impossible
    simp at impossible
  · refine ⟨"s@5117.base",⟨⟨"s@1319.base",.int .w64 .unsigned .size,"s@1319"⟩,slots.base,slots.root⟩,⟨⟨"s@5117.base",.int .w64 .unsigned .size,"s@5117"⟩,slots.base,slots.root⟩,entered ⟨⟨"s@1319.base",.int .w64 .unsigned .size,"s@1319"⟩,slots.base,slots.root⟩ (by simp [stateBindings]),bundle.lookup ⟨⟨"s@5117.base",.int .w64 .unsigned .size,"s@5117"⟩,slots.base,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intro impossible _
    change "s@5117.base" ∈ ["n@4773","tok_cap@4807"] at impossible
    simp at impossible
  · refine ⟨"s@5117.seen",⟨⟨"s@1319.seen",.int .w64 .unsigned .size,"s@1319"⟩,slots.seen,slots.root⟩,⟨⟨"s@5117.seen",.int .w64 .unsigned .size,"s@5117"⟩,slots.seen,slots.root⟩,entered ⟨⟨"s@1319.seen",.int .w64 .unsigned .size,"s@1319"⟩,slots.seen,slots.root⟩ (by simp [stateBindings]),bundle.lookup ⟨⟨"s@5117.seen",.int .w64 .unsigned .size,"s@5117"⟩,slots.seen,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intro impossible _
    change "s@5117.seen" ∈ ["n@4773","tok_cap@4807"] at impossible
    simp at impossible
  · refine ⟨"s@5117.first",⟨⟨"s@1319.first",.int .w32 .unsigned .machine,"s@1319"⟩,slots.first,slots.root⟩,⟨⟨"s@5117.first",.int .w32 .unsigned .machine,"s@5117"⟩,slots.first,slots.root⟩,entered ⟨⟨"s@1319.first",.int .w32 .unsigned .machine,"s@1319"⟩,slots.first,slots.root⟩ (by simp [stateBindings]),bundle.lookup ⟨⟨"s@5117.first",.int .w32 .unsigned .machine,"s@5117"⟩,slots.first,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intro impossible _
    change "s@5117.first" ∈ ["n@4773","tok_cap@4807"] at impossible
    simp at impossible
  · refine ⟨"s@5117.second",⟨⟨"s@1319.second",.int .w32 .unsigned .machine,"s@1319"⟩,slots.second,slots.root⟩,⟨⟨"s@5117.second",.int .w32 .unsigned .machine,"s@5117"⟩,slots.second,slots.root⟩,entered ⟨⟨"s@1319.second",.int .w32 .unsigned .machine,"s@1319"⟩,slots.second,slots.root⟩ (by simp [stateBindings]),bundle.lookup ⟨⟨"s@5117.second",.int .w32 .unsigned .machine,"s@5117"⟩,slots.second,slots.root⟩ (by simp [stateBindings]),rfl,?_⟩
    intro impossible _
    change "s@5117.second" ∈ ["n@4773","tok_cap@4807"] at impossible
    simp at impossible
  · obtain ⟨b,e,parent,callee,same⟩ := bad
    refine ⟨"bad_col@6782",e,b,callee,parent,same,?_⟩
    intro impossible _
    change "bad_col@6782" ∈ ["n@4773","tok_cap@4807"] at impossible
    simp at impossible

#print axioms scan_forwarded_readonly
end S4Shape.Callee
