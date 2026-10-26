import S4Shape.Callee.PrepInput
import Validator.Lower.FragmentV1.Simulation.Frames.CallShape

/-!
[inferred] Prepare the original Invocation once the actual call setups, frozen
callee precondition and original paired entry are supplied. Caller metadata,
the target input contract and inherited initialized pools are derived here.
-- @ref LLP 0002.003#118-s4-the-route — construct PreparedPair at a frozen call prefix with unchanged caller/input metadata.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false

theorem find_filter_selected {xs : List α} {test keep : α → Bool}
    (found : xs.find? test = some value) (selected : keep value = true) :
    (xs.filter keep).find? test = some value := by
  induction xs with
  | nil => cases found
  | cons head tail ih =>
    by_cases hit : test head = true
    · have same : head = value := by simpa only [List.find?_cons,hit,ite_true,Option.some.injEq] using found
      subst head
      simp only [List.filter_cons,selected,ite_true,List.find?_cons,hit]
    · have tailFound : tail.find? test = some value := by simpa [List.find?_cons,hit] using found
      have next := ih tailFound
      cases retained : keep head <;> simp [retained,hit,next]

theorem CallSetup.memory (setup : CallSetup p fn caller base) :
    base.state.mem = caller.state.mem ∧ base.state.initialized = caller.state.initialized := by
  have preserved := Frames.prepareCall_preserves p {caller with todo := setup.rest}
    {base with todo := [.stmt fn.body]} setup.destinations setup.name setup.arguments setup.prepared
  exact ⟨preserved.1,preserved.2.1⟩

theorem CallSetup.constant_buffer (setup : CallSetup p fn caller base)
    (source : caller.frame.buffer buffer.name = .ok buffer) (constant : buffer.role = .constant) :
    base.frame.buffer buffer.name = .ok buffer := by
  obtain ⟨actual,frame,state,prepared,lookup,allocated,arguments,final⟩ := Frames.prepareCall_effect p
    {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
    setup.destinations setup.name setup.arguments setup.prepared
  have found : caller.frame.buffers.find? (·.name == buffer.name) = some buffer := by
    cases lookup : caller.frame.buffers.find? (·.name == buffer.name) <;>
      simp_all [Frame.buffer,Option.toExcept]
  have filtered := find_filter_selected (keep := fun b : Buffer => b.role == .constant) found (show (buffer.role == .constant) = true by rw [constant]; rfl)
  have member := List.mem_of_find?_eq_some filtered
  have collision := Frames.prepareCall_noPoolCollision p {caller with todo := setup.rest}
    {base with todo := [.stmt fn.body]} setup.destinations setup.name setup.arguments actual frame state prepared
    setup.prepared lookup allocated arguments
  have noBuffer : prepared.callee.buffers.find? (·.name == buffer.name) = none := by
    apply List.find?_eq_none.mpr
    intro b memberB
    have noAny := List.any_eq_false.mp collision buffer member
    intro hit
    exact noAny (List.any_eq_true.mpr ⟨b,memberB,hit⟩)
  have buffers : base.frame.buffers = prepared.callee.buffers ++
      caller.frame.buffers.filter (·.role == .constant) := congrArg (fun c : Config => c.frame.buffers) final
  simp only [Frame.buffer,buffers,List.find?_append,noBuffer,filtered,Option.none_or,
    Option.toExcept]

theorem CallSetup.pools (setup : CallSetup p fn caller base)
    (ready : PoolsReady p a caller) : PoolsReady p a base := by
  intro pool member
  obtain ⟨placement,found,buffer,bytes⟩ := ready pool member
  refine ⟨placement,found,setup.constant_buffer
    (buffer := ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩) buffer rfl,?_⟩
  intro j bound
  simpa only [setup.memory.1,setup.memory.2] using bytes j bound

def preparedPair_of_entries
    {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (i : Invocation q caller caller P)
    (paired : Sync writes mutable i c d)
    (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup q vn d baseV)
    (pre : Q i.af baseF) (entries : EntryPair fn vn (Public i.af) baseF baseV)
    (footprint : WritableFootprint q i.av (writes i.af i.frozen)) :
    PreparedPair q fn vn Q c d := by
  have contract : InputContract q i.av d.state.mem :=
    contract_of_effect i.contract (by rw [interface.entry]; decide) footprint paired.variantEffect
  have ready : PoolsReady q i.av d := poolsReady_of_effect i.pools i.contract footprint paired.variantEffect
  refine ⟨⟨i.af,i.av,baseF,baseV,pre,entries,?_,?_,variant.pools ready⟩,frozen,variant⟩
  · rw [frozen.memory.1,variant.memory.1]
    exact sameCaller_of_sync i paired
  · rw [variant.memory.1]
    exact contract

#print axioms CallSetup.constant_buffer
#print axioms preparedPair_of_entries
end S4Shape.Callee
