import SPromote.ContextSound
import SPromote.LinksSound
import SPromote.AbstractFlow
import SPromote.AccessScope
import SPromote.Stack

/-!
[inferred] Separate the executable correspondence from finite certificate
validation. Public data and canonical pool bytes have byte equality; private
word equality is demand-sensitive, while saved return addresses have origins.
The source image starts 72 bytes later so both canonical pools share addresses.
-- @ref LLP 0002.003#118-s4-the-route — explicit machine boundary for promotion without whole-register equality.
-/
namespace SPromote.Boundary
open Validator Showcase.FragmentV1 Lower.FragmentV1

abbrev frameWords : Nat := 3238

def DataByte (frame code : Addr) (address : Addr) : Prop :=
  (¬ (frame.toNat ≤ address.toNat ∧ address.toNat < frame.toNat+25904)) ∧
    (¬ (code.toNat ≤ address.toNat ∧ address.toNat < code.toNat+4*8985))

structure Related (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) : Prop where
  sourcePC : source.machine.pc = (code+72)+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = code+BitVec.ofNat 64 (4*Target.point index)
  live : Placement.Related (Context.plan context) (Context.rowAt context index).live
    (WordView.view frameWords frame source.machine) (WordView.view frameWords frame target.machine)
  sourceBase : source.machine.x 6 = frame
  targetBase : target.machine.x 6 = frame
  stack : source.machine.sp = target.machine.sp
  vectors : source.machine.v = target.machine.v
  reserved : source.machine.x 18 = target.machine.x 18 ∧ source.machine.x 29 = target.machine.x 29
  memory : ∀ address, DataByte frame code address → source.machine.mem address = target.machine.mem address
  initialized : ∀ address, DataByte frame code address → source.initialized address = target.initialized address
  retainedInit : ∀ slot : Fin 3238,
    Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot →
    ∀ byte, byte < 8 →
      source.initialized (frame+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true →
      target.initialized (frame+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true
  suspendedInit : ∀ parent call, Stack.Suspended context parent call →
    ∀ location ∈ Target.callAt call,
      SlotInitialized target (frame+BitVec.ofNat 64 (location-100000))
  reachable : (Abstract.atIndex index).reachable = true
  linkReachable : (Links.atRow context index).reachable = true
  sourceLinks : Links.Holds (Links.sourceValue (code+72) host) frame
    (Links.atRow context index) source.machine
  targetLinks : Links.Holds (Links.targetValue code host) frame
    (Links.atRow context index) target.machine
  constants : AbstractSound.Holds (Abstract.atIndex index) source.machine

/-- The return endpoint observes public buffers and physical result registers;
no private-cell equality is part of the scanner observation. -/
structure Returned (frame code host : Addr) (source target : FragmentV1Machine.State) : Prop where
  sourcePC : source.machine.pc = host
  targetPC : target.machine.pc = host
  result : ∀ r : Fin 31, r.val ∈ [0,1,2] → source.machine.x r = target.machine.x r
  hostRegisters : ∀ r : Fin 31, 19 ≤ r.val → r.val ≤ 30 → source.machine.x r = target.machine.x r
  stack : source.machine.sp = target.machine.sp
  vectors : source.machine.v = target.machine.v
  reserved : source.machine.x 18 = target.machine.x 18
  memory : ∀ address, DataByte frame code address → source.machine.mem address = target.machine.mem address
  initialized : ∀ address, DataByte frame code address → source.initialized address = target.initialized address

end SPromote.Boundary
