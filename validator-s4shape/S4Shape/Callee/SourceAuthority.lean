import S4Shape.Callee.PublicRegions
import S4Shape.Callee.MemoryFromFrozen
import Validator.Showcase.LexerCore.RootInit.EntryFacts

-- @ref LLP 0002.003#118-s4-the-route — checked access propositions inherit the entry descriptor's region authority.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic (bind_ok)
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Forwarding may rename a descriptor or reduce its writable mode. -/
def BufferAuthority (p : Program) (a : EntryInput) (b : Buffer) : Prop :=
  ∀ layout, p.layout b.layout = .ok layout →
    ∃ r ∈ entryRegions p a, r.name = b.region ∧ r.role = b.role ∧ r.base = b.base ∧
      r.bytes = b.length * layout.stride ∧ (b.writable = true → r.writable = true) ∧ r.NoWrap

theorem entry_buffer_authority (contract : ProgramContract p)
    (wrap : ∀ r ∈ entryRegions p a, r.NoWrap)
    (member : b ∈ entryBuffers p a) : BufferAuthority p a b := by
  intro layout lookup
  simp only [entryBuffers,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl) | pool
  · have same : layout = sourceLayout := Except.ok.inj (lookup.symm.trans contract.2.2.2.2.2.2.2.1)
    subst layout
    let r : Region := ⟨p.entry.source,.source,a.source,a.n+p.entry.paddingBytes,1,false⟩
    have member : r ∈ entryRegions p a := by simp [r,entryRegions]
    refine ⟨r,member,rfl,rfl,rfl,?_,?_,wrap r member⟩
    · simp [r,privateFrameRegion,sourceLayout,contract.2.2.2.2.2.2.1]
    · simp [r,privateFrameRegion]
  · have same : layout = tokenLayout := Except.ok.inj (lookup.symm.trans contract.2.2.2.2.2.2.2.2.1)
    subst layout
    let r : Region := ⟨p.entry.tokens,.tokens,a.tokens,a.tokenCapacity*16,4,true⟩
    have member : r ∈ entryRegions p a := by simp [r,entryRegions]
    refine ⟨r,member,rfl,rfl,rfl,?_,?_,wrap r member⟩
    · simp [r,privateFrameRegion,tokenLayout,contract.2.2.2.2.2.2.1]
    · simp [r,privateFrameRegion]
  · have same : layout = refusalLayout := Except.ok.inj (lookup.symm.trans contract.2.2.2.2.2.2.2.2.2.1)
    subst layout
    let r : Region := ⟨p.entry.refusals,.refusals,a.refusals,20*12,4,true⟩
    have member : r ∈ entryRegions p a := by simp [r,entryRegions]
    refine ⟨r,member,rfl,rfl,rfl,?_,?_,wrap r member⟩
    · simp [r,privateFrameRegion,refusalLayout,contract.2.2.2.2.2.2.1]
    · simp [r,privateFrameRegion]
  · have same : layout = levelLayout := Except.ok.inj (lookup.symm.trans contract.2.2.2.2.2.2.2.2.2.2)
    subst layout
    let r : Region := ⟨p.entry.levels,.levels,a.scratch,p.entry.levelCount*p.entry.levelStride,8,true⟩
    have member : r ∈ entryRegions p a := by simp [r,entryRegions]
    refine ⟨r,member,rfl,rfl,rfl,?_,?_,wrap r member⟩
    · simp [r,privateFrameRegion,levelLayout,contract.2.2.2.2.2.2.1]
    · simp [r,privateFrameRegion]
  · have same : layout = levelLayout := Except.ok.inj (lookup.symm.trans contract.2.2.2.2.2.2.2.2.2.2)
    subst layout
    let r : Region := ⟨p.entry.saved,.saved,a.scratch+BitVec.ofNat 64 (p.entry.levelCount*p.entry.levelStride),p.entry.levelCount*p.entry.levelStride,8,true⟩
    have member : r ∈ entryRegions p a := by simp [r,entryRegions]
    refine ⟨r,member,rfl,rfl,rfl,?_,?_,wrap r member⟩
    · simp [r,privateFrameRegion,levelLayout,contract.2.2.2.2.2.2.1]
    · simp [r,privateFrameRegion]
  · have same : layout = sourceLayout := Except.ok.inj (lookup.symm.trans contract.2.2.2.2.2.2.2.1)
    subst layout
    let r : Region := privateFrameRegion p a
    have member : r ∈ entryRegions p a := by simp [r,entryRegions]
    refine ⟨r,member,rfl,rfl,rfl,?_,?_,wrap r member⟩
    · simp [r,privateFrameRegion,sourceLayout,contract.2.2.2.2.2.2.1]
    · simp [r,privateFrameRegion]
  · obtain ⟨r,member,rfl⟩ := List.mem_map.mp pool
    have same : layout = sourceLayout := Except.ok.inj (lookup.symm.trans contract.2.2.2.2.2.2.2.1)
    subst layout
    have regionMember : r ∈ entryRegions p a := List.mem_append_right _ member
    exact ⟨r,regionMember,rfl,poolRegion_role member,rfl,by simp [sourceLayout],
      (by intro h; cases h),wrap r regionMember⟩

theorem context_buffer_authority (context : Context a entry)
    (lookup : entry.frame.buffer name = .ok b) : BufferAuthority lexerS3 a b := by
  obtain ⟨_,original,member,shape,writable⟩ := context.2.2.1 b (CoreRules.buffer_member lookup)
  have authority := entry_buffer_authority lexerS3_programContract
    (fun r member => (context.1.2.2.2.2.2.2.1 r member).1) member
  intro layout selected
  have layoutEq : b.layout = original.layout := by simpa only using congrArg Buffer.layout shape
  rw [layoutEq] at selected
  obtain ⟨r,member,named,role,base,bytes,mode,nowrap⟩ := authority layout selected
  exact ⟨r,member,named.trans (congrArg Buffer.region shape).symm,
    role.trans (congrArg Buffer.role shape).symm,base.trans (congrArg Buffer.base shape).symm,
    bytes.trans (congrArg (fun b : Buffer => b.length*layout.stride) shape).symm,
    fun h => mode (writable h),nowrap⟩

#print axioms entry_buffer_authority
#print axioms context_buffer_authority
end S4Shape.Callee
