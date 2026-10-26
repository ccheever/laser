import S4Shape.Callee.Source
import Validator.Lower.Placement
import Validator.Lower.FragmentV1.Simulation.Statements.Memory
import Validator.Showcase.FragmentV1Rules.Stores

-- @ref LLP 0002.003#118-s4-the-route — replay unchanged loads/stores from public byte equality, retaining initialized bits.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem public_access_byte (allowed : AccessAllowed lexerS3 a s event)
    (role : event.role ≠ .frames) (image : event.region ≠ "$image")
    (j : Nat) (bound : j < event.bytes) : Public a (event.addr + BitVec.ofNat 64 j) := by
  obtain ⟨region,member,name,kind,nowrap,lower,upper,permission⟩ := allowed
  have regionRole : region.role ≠ .frames := by simpa only [kind] using role
  have regionName : region.name ≠ "$image" := by simpa only [name] using image
  have small : j < 2^64 := by unfold Region.NoWrap at nowrap; omega
  have sum : event.addr.toNat+j < 2^64 := by unfold Region.NoWrap at nowrap; omega
  refine ⟨region,member,regionRole,regionName,?_⟩
  change region.base.toNat ≤ _ ∧ _ < region.base.toNat+region.bytes
  rw [Lower.add_toNat event.addr j sum]
  constructor <;> omega

theorem read_equal_of_public (same : PublicEqual visible c d) (ty : Ty) (addr : Addr)
    (bytes : ∀ j, j < ty.bytes → visible (addr + BitVec.ofNat 64 j)) :
    ty.read c.state.mem addr = ty.read d.state.mem addr := by
  cases ty with
  | bool =>
    have equal := (same _ (bytes 0 (by decide))).1
    simpa [Ty.read] using congrArg (fun b => Value.bool (b != 0)) equal
  | int width sign flavor =>
    have equal := Lower.readLE_congr c.state.mem d.state.mem addr (width.bits/8)
      (fun j bound => (same _ (bytes j bound)).1)
    simp only [Ty.read,equal]
  | lane128 =>
    have equal := Lower.readLE_congr c.state.mem d.state.mem addr 16
      (fun j bound => (same _ (bytes j bound)).1)
    simp only [Ty.read,equal]

theorem initializedRange_equal_of_public (same : PublicEqual visible c d) (addr : Addr) (count : Nat)
    (bytes : ∀ j, j < count → visible (addr + BitVec.ofNat 64 j)) :
    initializedRange c.state addr count = initializedRange d.state addr count := by
  have all : ∀ xs : List Nat,
      (∀ j ∈ xs, c.state.initialized (addr + BitVec.ofNat 64 j) =
        d.state.initialized (addr + BitVec.ofNat 64 j)) →
      xs.all (fun j => c.state.initialized (addr + BitVec.ofNat 64 j)) =
        xs.all (fun j => d.state.initialized (addr + BitVec.ofNat 64 j)) := by
    intro xs
    induction xs with
    | nil => intros; rfl
    | cons j xs ih =>
      intro equal
      simp only [List.all_cons,equal j (by simp),ih (fun k member => equal k (by simp [member]))]
  exact all (List.range count) (fun j member => (same _ (bytes j (List.mem_range.mp member))).2)

theorem public_store_equal (same : PublicEqual visible c d) (buffer : Buffer) (field : Field)
    (addr : Addr) (value : Value) (site : Site) :
    PublicEqual visible
      {c with state := storedState c.state buffer field addr value site}
      {d with state := storedState d.state buffer field addr value site} := by
  intro x member
  obtain ⟨memory,initialized⟩ := same x member
  constructor
  · exact Lower.FragmentV1.Simulation.Statements.value_write_congr_at value c.state.mem d.state.mem addr x memory
  · simp only [storedState,recordAccess,State.markInitialized,initialized]

theorem effect_record_read (writes : Addr → Prop) (mutable : List Name)
    (effect : Effect fn before c writes mutable)
    (buffer : Buffer) (field : Field) (addr : Addr) (site : Site) :
    Effect fn before {c with state := recordAccess c.state buffer field addr false site} writes mutable := by
  obtain ⟨frame,callers,grows,fresh,outside,initialized,cells,params,delta,log,bounded⟩ := effect
  refine ⟨frame,callers,grows,fresh,outside,initialized,cells,params,
    ⟨buffer.region,buffer.role,false,addr,field.ty.bytes,site⟩ :: delta,?_,?_⟩
  · simpa only [recordAccess,List.cons_append] using congrArg
      (List.cons ⟨buffer.region,buffer.role,false,addr,field.ty.bytes,site⟩) log
  · intro event member written j bound
    rcases List.mem_cons.mp member with same | old
    · subst event
      cases written
    · exact bounded event old written j bound

#print axioms public_access_byte
#print axioms read_equal_of_public
#print axioms initializedRange_equal_of_public
#print axioms public_store_equal
#print axioms effect_record_read
end S4Shape.Callee
