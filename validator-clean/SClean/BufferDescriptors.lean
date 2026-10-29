import Validator.Lower.FragmentV1.Simulation.Frames.Prepare
import Validator.Lower.FragmentV1.Simulation.Frames.Setup
import Validator.Lower.FragmentV1.Simulation.Statements.Source
import Validator.Lower.FragmentV1.Simulation.Boundary.EntrySource

/-!
[observed] Adapt the generic frame-transfer proof in
SPromote/BufferProvenance.lean, preserving the complete descriptor shape rather
than just its region name. [inferred] Formal names and borrow modes may change;
region, role, base, length, and layout do not.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain descriptor geometry for pool/public-memory transport.
-/
namespace SClean.BufferDescriptors
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

structure Shape where
  region : Name
  role : BufferRole
  base : Addr
  length : Nat
  layout : Name
  deriving Repr, DecidableEq

def shape (buffer : Buffer) : Shape := ⟨buffer.region,buffer.role,buffer.base,buffer.length,buffer.layout⟩

def FrameShapes (property : Shape → Prop) (frame : Frame) : Prop := ∀ buffer ∈ frame.buffers, property (shape buffer)

def ConfigShapes (property : Shape → Prop) (config : Config) : Prop :=
  FrameShapes property config.frame ∧ ∀ caller ∈ config.callers, FrameShapes property caller.frame

theorem buffer_member (frame : Frame) (name : Name) (buffer : Buffer) (found : frame.buffer name = .ok buffer) : buffer ∈ frame.buffers := by
  unfold Frame.buffer at found
  cases lookup : frame.buffers.find? (·.name == name) with
  | none => simp only [lookup,Option.toExcept] at found; contradiction
  | some actual =>
    have same : actual = buffer := Except.ok.inj (by simpa only [lookup,Option.toExcept] using found)
    exact same ▸ List.mem_of_find?_eq_some lookup

theorem argument (property : Shape → Prop) (caller : Frame) (before after : Prepared) (param : Param) (arg : CallArg)
    (callerRegions : FrameShapes property caller) (beforeRegions : FrameShapes property before.callee)
    (prepared : prepareArg caller before param arg = .ok after) : FrameShapes property after.callee := by
  have transfer := Simulation.Frames.argumentTransfer caller before after param arg prepared
  cases transfer with
  | value => exact beforeRegions
  | inout => exact beforeRegions
  | buffer spec actual buffer found _ _ _ _ _ =>
    intro result member
    rcases List.mem_append.mp member with old | fresh
    · exact beforeRegions result old
    · have same := List.mem_singleton.mp fresh
      subst result
      exact callerRegions buffer (buffer_member caller actual buffer found)

theorem arguments (property : Shape → Prop) (caller : Frame) (before after : Prepared) (params : List Param) (args : List CallArg)
    (callerRegions : FrameShapes property caller) (beforeRegions : FrameShapes property before.callee)
    (prepared : prepareArgs caller before params args = .ok after) : FrameShapes property after.callee := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => have same := Except.ok.inj prepared; subst after; exact beforeRegions
    | cons arg args => simp only [prepareArgs] at prepared; contradiction
  | cons param params ih =>
    cases args with
    | nil => simp only [prepareArgs] at prepared; contradiction
    | cons arg args =>
      cases first : prepareArg caller before param arg with
      | error message => simp only [prepareArgs,first,bind,Except.bind] at prepared; contradiction
      | ok middle =>
        have rest : prepareArgs caller middle params args = .ok after := by
          simpa only [prepareArgs,first,bind,Except.bind] using prepared
        exact ih middle args (argument property caller before middle param arg callerRegions beforeRegions first) rest

theorem call (property : Shape → Prop) (p : Program) (ir next : Config) (destinations : List Name) (callee : Name) (args : List CallArg)
    (regions : ConfigShapes property ir) (prepared : prepareCall p ir destinations callee args = .ok next) : ConfigShapes property next := by
  obtain ⟨fn,frame,state,preparedState,_lookup,allocated,preparedArgs,rfl⟩ :=
    Simulation.Frames.prepareCall_effect p ir next destinations callee args prepared
  have empty := (Simulation.Frames.allocateFrame_effect fn ir.state frame state allocated).2.2.1
  have initial : FrameShapes property frame := by intro buffer member; rw [empty] at member; contradiction
  have result := arguments property ir.frame {callee := frame,state} preparedState fn.params args regions.1 initial preparedArgs
  refine ⟨?_,?_⟩
  · intro buffer member
    rcases List.mem_append.mp member with fresh | pool
    · exact result buffer fresh
    · exact regions.1 buffer (List.mem_filter.mp pool).1
  · intro caller member
    rcases List.mem_cons.mp member with rfl | older
    · exact regions.1
    · exact regions.2 caller older

theorem returned (property : Shape → Prop) (ir next : Config) (values : List Value)
    (regions : ConfigShapes property ir) (executed : returnValues ir values = .ok (.next next)) : ConfigShapes property next := by
  obtain ⟨caller,rest,callers,_arity,_typed,_assigned,frame,_todo,remaining⟩ := Simulation.Frames.returnValues_next ir next values executed
  refine ⟨?_,?_⟩
  · rw [frame]
    exact regions.2 caller (callers ▸ List.mem_cons_self)
  · intro older member
    rw [remaining] at member
    exact regions.2 older (callers ▸ List.mem_cons_of_mem caller member)

theorem step (property : Shape → Prop) (p : Program) (ir next : Config)
    (regions : ConfigShapes property ir) (executed : Showcase.FragmentV1.step p ir = .next next) : ConfigShapes property next := by
  by_cases transfer : Simulation.FrameTransfer ir
  · cases Simulation.Frames.sourceTransfer p ir next transfer executed with
    | call destinations callee args site rest todo prepared => exact call property p {ir with todo := rest} next destinations callee args regions prepared
    | returned expressions values rest todo evaluated returned => exact BufferDescriptors.returned property {ir with todo := rest} next values regions returned
    | implicit todo void returned => exact BufferDescriptors.returned property ir next [] regions returned
  · have preserved := Simulation.Statements.preserves_frame transfer executed
    exact ⟨by rw [preserved.1]; exact regions.1,by rw [preserved.2.1]; exact regions.2⟩

theorem steps (property : Shape → Prop) (p : Program) (count : Nat) (ir next : Config)
    (regions : ConfigShapes property ir) (executed : Steps p count ir next) : ConfigShapes property next := by
  induction executed with
  | refl => exact regions
  | cons first rest ih => exact ih (step property p _ _ regions first)

theorem initial (property : Shape → Prop) (p : Program) (a : EntryInput) (memory : Mem) (ir : Config)
    (started : entryStart p a memory = .ok ir) (buffers : ∀ buffer ∈ entryBuffers p a, property (shape buffer)) : ConfigShapes property ir := by
  obtain ⟨fn,_lookup,_function,_bindings,_results,frameBuffers,_todo,callers,_rest⟩ :=
    Simulation.Boundary.entryStart_shape p a memory ir started
  exact ⟨by intro buffer member; rw [frameBuffers] at member; exact buffers buffer member,
    by intro caller member; rw [callers] at member; contradiction⟩

theorem origins (p : Program) (a : EntryInput) (memory : Mem) (initial next : Config) (count : Nat)
    (started : entryStart p a memory = .ok initial) (executed : Steps p count initial next) :
    ConfigShapes (fun descriptor => ∃ buffer ∈ entryBuffers p a, descriptor = shape buffer) next := by
  apply steps _ p count initial next _ executed
  exact BufferDescriptors.initial _ p a memory initial started (fun buffer member => ⟨buffer,member,rfl⟩)

#print axioms step
#print axioms steps
end SClean.BufferDescriptors
