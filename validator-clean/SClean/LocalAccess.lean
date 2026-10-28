import SClean.AccessRelocation

/-!
[inferred] Assemble checked address and byte transport from descriptor
provenance, public region equality, and explicit canonical-pool invariants.
These are heap invariants to establish at entry and preserve over execution;
they are not assumptions of a claimed refinement headline.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — isolate the exact remaining heap invariant for IR pool relocation.
-/
namespace SClean.LocalAccess
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions AccessComputations
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure Facts (move : Addr → Addr) (p : Program) (a : EntryInput) (f : Frame) (source target : State) : Prop where
  program : ProgramContract p
  cells : source.cells = target.cells
  publicBytes : RegionMemory.EqualOn (RegionMemory.Public p a) source target
  geometry : ∀ b ∈ f.buffers, DescriptorGeometry.Geometry p a b
  pool : ∀ b ∈ f.buffers, b.role = .constant →
    b.layout = "u8" ∧ b.length = 309 ∧ b.base.toNat+309 ≤ 2^64 ∧ (move b.base).toNat+309 ≤ 2^64 ∧
    (∀ i, i < 309 → initializedRange source (b.base+BitVec.ofNat 64 i) 1 = true) ∧
    (∀ i, i < 309 → initializedRange target (move b.base+BitVec.ofNat 64 i) 1 = true) ∧
    (∀ i, i < 309 → source.mem (b.base+BitVec.ofNat 64 i) = target.mem (move b.base+BitVec.ofNat 64 i))

theorem guards (move : Addr → Addr) (p : Program) (a : EntryInput) (f : Frame) (source target : State)
    (facts : Facts move p a f source target) (name fieldName : Name) (write : Bool)
    (b : Buffer) (found : f.buffer name = .ok b) (layout : Layout) (layoutFound : p.layout b.layout = .ok layout)
    (valid : layout.valid = true) (field : Field) (fieldFound : layout.fields.find? (·.name == fieldName) = some field) (index : Nat) :
    checked b layout field index source write = checked (buffer move b) layout field index target write := by
  have member := BufferDescriptors.buffer_member f name b found
  by_cases role : b.role = .constant
  · obtain ⟨layoutEq,length,nowrap,targetNoWrap,initialized,targetInit,bytes⟩ := facts.pool b member role
    have actualLayout : p.layout b.layout = .ok sourceLayout := by rw [layoutEq]; exact facts.program.2.2.2.2.2.2.2.1
    have sameLayout := Except.ok.inj (layoutFound.symm.trans actualLayout)
    subst layout
    have sameField : field = PoolAccess.byteField := by
      simpa only [sourceLayout,PoolAccess.byteField,List.mem_singleton] using List.mem_of_find?_eq_some fieldFound
    subst field
    apply PoolGuard.equal b (buffer move b) source target index write role (by exact role) length (by exact length) nowrap
    · simpa only [buffer,role,↓reduceIte] using targetNoWrap
    · exact initialized
    · simpa only [buffer,role,↓reduceIte] using targetInit
  · rw [AccessComputations.nonconstant move b role]
    exact PublicGuard.checked_equal p a b layout field index source target facts.publicBytes
      (facts.geometry b member) role layoutFound valid (List.mem_of_find?_eq_some fieldFound) write

theorem access (move : Addr → Addr) (p : Program) (a : EntryInput) (f : Frame) (source target : State)
    (facts : Facts move p a f source target) (name fieldName : Name) (index : Expr) (write : Bool) :
    accessAddress p (frame move f) target name index fieldName write =
      (accessAddress p f source name index fieldName write).map (AccessRelocation.result move) :=
  AccessRelocation.access move p f source target facts.cells name fieldName index write
    (guards move p a f source target facts name fieldName write)

theorem read (move : Addr → Addr) (p : Program) (a : EntryInput) (memory : Mem) (contract : InputContract p a memory)
    (f : Frame) (source target : State) (facts : Facts move p a f source target) (name fieldName : Name) (index : Expr)
    (b : Buffer) (field : Field) (address : Addr) (site : Site)
    (accessed : accessAddress p f source name index fieldName false = .ok (b,field,address,true)) :
    field.ty.read source.mem address = field.ty.read target.mem (AccessRelocation.moveAddress move b address) := by
  obtain ⟨layout,width,bits,found,layoutFound,valid,fieldFound,evaluated,addressEq,accepted⟩ :=
    AccessComputations.parts p f source name fieldName index false b field address accessed
  have member := BufferDescriptors.buffer_member f name b found
  by_cases role : b.role = .constant
  · obtain ⟨layoutEq,length,nowrap,targetNoWrap,initialized,targetInit,bytes⟩ := facts.pool b member role
    obtain ⟨i,bound,sourceAddress,targetAccess,equal⟩ := PoolAccess.replay_pool move p facts.program f source target facts.cells
      name fieldName index b field address role layoutEq length accessed targetNoWrap targetInit bytes
    rw [sourceAddress] at equal ⊢
    rw [AccessRelocation.constant_address move b (BitVec.ofNat 64 i) role]
    exact equal
  · have permission := GuardPermission.allowed p a memory contract f source name fieldName index false b field address site
      (facts.geometry b member) accessed
    have publicRange := RegionMemory.allowed_public p a source ⟨b.region,b.role,false,address,field.ty.bytes,site⟩ permission role
    rw [AccessRelocation.moveAddress,if_neg role]
    exact RegionMemory.field_read (RegionMemory.Public p a) source target facts.publicBytes address field.ty publicRange

#print axioms access
#print axioms read
end SClean.LocalAccess
