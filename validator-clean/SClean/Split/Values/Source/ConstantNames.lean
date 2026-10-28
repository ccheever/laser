import SPromote.ScopedStatementRows
import SClean.PoolBytes

/-!
[inferred] Constants retain their global names: the frozen program never
passes `$threshold` as a buffer argument. This prevents a pool descriptor
from being mistaken for an ordinary formal at another read site.
-- @ref LLP 0002.003#34-producers — retain constant descriptor provenance through actual source calls.
-/
namespace SClean.Split.Values.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1
open SPromote
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def FrameNames (frame : Frame) : Prop :=
  ∀ buffer ∈ frame.buffers, buffer.role = .constant → buffer.name = "$threshold" ∧ buffer.layout = "u8"

def ConfigNames (ir : Config) : Prop :=
  FrameNames ir.frame ∧ ∀ caller ∈ ir.callers, FrameNames caller.frame

def cleanArgument : CallArg → Bool
  | .buffer name => name != "$threshold"
  | _ => true

def argumentNodes : Bool := SInline.inlineRecipeImage.nodes.all (fun node =>
  match node.source with
  | .statement (.call _ _ args _) => args.all cleanArgument
  | _ => true)

set_option maxHeartbeats 0 in
theorem argument_nodes_checked : argumentNodes = true := by decide +kernel

theorem buffer_name (frame : Frame) (name : Name) (buffer : Buffer)
    (found : frame.buffer name = .ok buffer) : buffer.name = name := by
  unfold Frame.buffer at found
  cases selected : frame.buffers.find? (·.name == name) with
  | none => simp only [selected,Option.toExcept] at found; contradiction
  | some actual =>
    have same : actual = buffer := Except.ok.inj (by simpa only [selected,Option.toExcept] using found)
    subst actual
    have named := List.find?_some selected
    exact beq_iff_eq.mp named

theorem call_arguments (a : EntryInput) (ir : Config) (source : FragmentV1Machine.State)
    (related : S4Homes.StateRel SInline.inlineProgram SInline.inlineRecipeImage a ir source)
    (destinations : List Name) (callee : Name) (args : List CallArg) (site : Site) (rest : List Task)
    (todo : ir.todo = .stmt (.call destinations callee args site)::rest) : args.all cleanArgument = true := by
  obtain ⟨node,member,_function,matching,_pc⟩ := related.completeControl.head _ _ _ _ _
  have point : node.source = .statement (.call destinations callee args site) :=
    Simulation.Statements.point_eq_head _ _ _ (by simpa only [todo] using matching)
  have checked := List.all_eq_true.mp argument_nodes_checked node member
  simpa only [argumentNodes,point] using checked

theorem names_argument (caller : Frame) (before after : Prepared) (param : Param) (arg : CallArg)
    (callerNames : FrameNames caller) (beforeNames : FrameNames before.callee)
    (clean : cleanArgument arg = true)
    (prepared : prepareArg caller before param arg = .ok after) : FrameNames after.callee := by
  cases Simulation.Frames.argumentTransfer caller before after param arg prepared with
  | value => exact beforeNames
  | inout => exact beforeNames
  | buffer spec actual buffer found _ _ _ _ _ =>
    intro result member constant
    rcases List.mem_append.mp member with old | fresh
    · exact beforeNames result old constant
    · have same := List.mem_singleton.mp fresh
      subst result
      have original := callerNames buffer (BufferProvenance.buffer_member caller actual buffer found) constant
      have actualName := buffer_name caller actual buffer found
      have forbidden : actual ≠ "$threshold" := bne_iff_ne.mp clean
      exact False.elim (forbidden (actualName.symm.trans original.1))

theorem names_arguments (caller : Frame) (before after : Prepared) (params : List Param) (args : List CallArg)
    (callerNames : FrameNames caller) (beforeNames : FrameNames before.callee)
    (clean : args.all cleanArgument = true)
    (prepared : prepareArgs caller before params args = .ok after) : FrameNames after.callee := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => have same := Except.ok.inj prepared; subst after; exact beforeNames
    | cons arg args => simp only [prepareArgs] at prepared; contradiction
  | cons param params ih =>
    cases args with
    | nil => simp only [prepareArgs] at prepared; contradiction
    | cons arg args =>
      simp only [List.all_cons,Bool.and_eq_true] at clean
      cases first : prepareArg caller before param arg with
      | error message => simp only [prepareArgs,first,bind,Except.bind] at prepared; contradiction
      | ok middle =>
        have rest : prepareArgs caller middle params args = .ok after := by
          simpa only [prepareArgs,first,bind,Except.bind] using prepared
        exact ih middle args (names_argument caller before middle param arg callerNames beforeNames clean.1 first) clean.2 rest

theorem names_call (p : Program) (ir next : Config) (destinations : List Name) (callee : Name) (args : List CallArg)
    (names : ConfigNames ir) (clean : args.all cleanArgument = true)
    (prepared : prepareCall p ir destinations callee args = .ok next) : ConfigNames next := by
  obtain ⟨fn,frame,state,preparedState,_lookup,allocated,preparedArgs,rfl⟩ :=
    Simulation.Frames.prepareCall_effect p ir next destinations callee args prepared
  have empty := (Simulation.Frames.allocateFrame_effect fn ir.state frame state allocated).2.2.1
  have initial : FrameNames frame := by intro buffer member; rw [empty] at member; contradiction
  have result := names_arguments ir.frame {callee := frame,state} preparedState fn.params args names.1 initial clean preparedArgs
  refine ⟨?_,?_⟩
  · intro buffer member constant
    rcases List.mem_append.mp member with fresh | pool
    · exact result buffer fresh constant
    · exact names.1 buffer (List.mem_filter.mp pool).1 constant
  · intro caller member
    rcases List.mem_cons.mp member with rfl | older
    · exact names.1
    · exact names.2 caller older

theorem names_returned (ir next : Config) (values : List Value)
    (names : ConfigNames ir) (executed : returnValues ir values = .ok (.next next)) : ConfigNames next := by
  obtain ⟨caller,rest,callers,_arity,_typed,_assigned,frame,_todo,remaining⟩ :=
    Simulation.Frames.returnValues_next ir next values executed
  refine ⟨?_,?_⟩
  · rw [frame]
    exact names.2 caller (callers ▸ List.mem_cons_self)
  · intro older member
    rw [remaining] at member
    exact names.2 older (callers ▸ List.mem_cons_of_mem caller member)

theorem names_step (a : EntryInput) (ir next : Config) (source : FragmentV1Machine.State)
    (related : S4Homes.StateRel SInline.inlineProgram SInline.inlineRecipeImage a ir source)
    (names : ConfigNames ir) (executed : Showcase.FragmentV1.step SInline.inlineProgram ir = .next next) : ConfigNames next := by
  by_cases transfer : Simulation.FrameTransfer ir
  · cases Simulation.Frames.sourceTransfer SInline.inlineProgram ir next transfer executed with
    | call destinations callee args site rest todo prepared =>
      exact names_call SInline.inlineProgram {ir with todo := rest} next destinations callee args names
        (call_arguments a ir source related destinations callee args site rest todo) prepared
    | returned expressions values rest todo evaluated returned => exact names_returned {ir with todo := rest} next values names returned
    | implicit todo void returned => exact names_returned ir next [] names returned
  · have preserved := Simulation.Statements.preserves_frame transfer executed
    exact ⟨by rw [preserved.1]; exact names.1,by rw [preserved.2.1]; exact names.2⟩

theorem entry_buffer_names (a : EntryInput) (buffer : Buffer) (member : buffer ∈ entryBuffers lexerS3 a)
    (constant : buffer.role = .constant) : buffer.name = "$threshold" ∧ buffer.layout = "u8" := by
  unfold entryBuffers at member
  rcases List.mem_append.mp member with fixed | pool
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at fixed
    rcases fixed with rfl | rfl | rfl | rfl | rfl | rfl <;> cases constant
  · obtain ⟨region,regionMember,rfl⟩ := List.mem_map.mp pool
    obtain ⟨declaration,present,matched⟩ := List.mem_filterMap.mp regionMember
    have declarationEq : declaration = PoolBytes.threshold := by
      change declaration ∈ [PoolBytes.threshold] at present
      exact List.mem_singleton.mp present
    subst declaration
    cases selected : a.pools.find? (·.name == PoolBytes.threshold.name) with
    | none => simp only [selected,Option.map_none] at matched; contradiction
    | some placement =>
      have same : (⟨PoolBytes.threshold.name,.constant,placement.base,PoolBytes.threshold.bytes.length,PoolBytes.threshold.alignment,false⟩ : Region) = region :=
        Option.some.inj (by simpa only [selected,Option.map_some] using matched)
      rw [←same]
      exact ⟨rfl,rfl⟩

theorem names_initial (a : EntryInput) (memory : Mem) (ir : Config)
    (started : entryStart SInline.inlineProgram a memory = .ok ir) : ConfigNames ir := by
  obtain ⟨fn,_lookup,_function,_bindings,_results,frameBuffers,_todo,callers,_rest⟩ :=
    Simulation.Boundary.entryStart_shape SInline.inlineProgram a memory ir started
  refine ⟨?_,?_⟩
  · intro buffer member constant
    rw [frameBuffers,SInline.buffers_eq] at member
    exact entry_buffer_names a buffer member constant
  · intro caller member
    rw [callers] at member
    cases member

#print axioms names_step
#print axioms names_initial
end SClean.Split.Values.Source
