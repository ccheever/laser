import SInline.HomeExtension.Steps
import SInline.RootPath
import S4Shape.V2.Scan.Paths

-- @ref LLP 0002.003#118-s4-the-route — reuse read-only loop paths against enlarged declarations with identical complete states and real suspended callers.
namespace SInline.HomeExtension
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

 theorem safe (homes : Homes c.frame target holes) (layouts : q.layouts = p.layouts)
    (regions : ∀ a, entryRegions q a = entryRegions p a)
    (path : Steps p n c t) (plain : NoTransferThrough p n c) (safe : AccessSafe p a n c) :
    AccessSafe q a n (config target holes saved c) := by
  induction path with
  | refl => trivial
  | @cons c middle count final first tail ih =>
    have noTransfer := plain 0 _ (by omega) (.refl _)
    have metadata := Statements.preserves_frame noTransfer first
    have nextHomes : Homes middle.frame target holes := by simpa only [metadata.1] using homes
    have transported := step homes layouts noTransfer first (saved := saved)
    simp only [AccessSafe,first] at safe
    simp only [AccessSafe,transported]
    refine ⟨?_,ih nextHomes (no_transfer_tail first plain) safe.2⟩
    simpa only [SafeTransition,AccessAllowed,config,state,regions a] using safe.1

 def widen (frame : Frame) (c : Config) : Config := {c with frame}

 theorem state_empty : state [] saved original = original := rfl
 theorem config_empty : config frame [] saved c = widen frame c := rfl

 theorem read_eq (homes : Homes f g []) (found : f.binding name = .ok b) (s : State) :
    g.read s name = f.read s name := by
  simp only [Frame.read,homes.binding name b found,found]

 theorem read_effect (homes : Homes f g []) (subset : ∀ b ∈ f.bindings, b ∈ g.bindings)
    (declared : ∀ name ∈ readonly, ∃ b, f.binding name = .ok b)
    (read : CoreRules.ReadEffect readonly f s t) : CoreRules.ReadEffect readonly g s t := by
  refine ⟨⟨read.1.1,read.1.2.1,read.1.2.2.1,rfl,?_,?_⟩,read.2⟩
  · intro cell outside
    exact read.1.2.2.2.2.1 cell (fun b member => outside b (subset b member))
  · intro name member
    obtain ⟨b,found⟩ := declared name member
    change g.read t name = g.read s name
    rw [read_eq homes found t,read_eq homes found s]
    exact read.1.2.2.2.2.2 name member

 theorem restore_read_path (homes : Homes c.frame target [])
    (subset : ∀ b ∈ c.frame.bindings, b ∈ target.bindings)
    (declared : ∀ name ∈ readonly, ∃ b, c.frame.binding name = .ok b)
    (layouts : q.layouts = p.layouts) (regions : ∀ a, entryRegions q a = entryRegions p a)
    (positiveP : PositiveFrames p) (positiveQ : PositiveFrames q)
    (scope : c.callers = []) (savedCallers : List Caller)
    (path : CoreRules.ReadPath p a readonly c t) :
    CoreRules.ReadPath q a readonly (withCallers savedCallers (widen target c))
      (withCallers savedCallers (widen target t)) := by
  obtain ⟨n,path,safe_,immutable,frame,callers,read⟩ := path
  have plain := no_transfer_through positiveP scope path read.1.1
  have targetPath := steps homes layouts path plain (saved := c.state)
  have targetSafe := safe homes layouts regions path plain safe_ (saved := c.state)
  simp only [config_empty] at targetPath targetSafe
  have targetPlain := no_transfer_through positiveQ (show (widen target c).callers = [] from scope) targetPath read.1.1
  refine ⟨n,steps_callers targetPath targetPlain,safe_callers targetPath targetPlain targetSafe,?_,rfl,rfl,
    read_effect homes subset declared read⟩
  simpa only [ImmutablePreserved,regions a,withCallers,widen] using immutable

 theorem balanced_read_path (homes : Homes c.frame target [])
    (subset : ∀ b ∈ c.frame.bindings, b ∈ target.bindings)
    (declared : ∀ name ∈ readonly, ∃ b, c.frame.binding name = .ok b)
    (layouts : q.layouts = p.layouts) (regions : ∀ a, entryRegions q a = entryRegions p a)
    (positiveP : PositiveFrames p) (readPath : CoreRules.ReadPath p a readonly c t) :
    CoreRules.ReadPath q a readonly (widen target c) (widen target t) := by
   obtain ⟨n,path,safe_,immutable,frame,callers,read⟩ := readPath
   have plain := balanced_no_transfer positiveP path read.1.1 (congrArg List.length callers)
   have targetPath := steps homes layouts path plain (saved := c.state)
   have targetSafe := safe homes layouts regions path plain safe_ (saved := c.state)
   simp only [config_empty] at targetPath targetSafe
   refine ⟨n,targetPath,targetSafe,?_,rfl,callers,read_effect homes subset declared read⟩
   simpa only [ImmutablePreserved,regions a,widen] using immutable

 theorem path (h : CoreRules.ReadPath p a readonly c t) : S4Shape.V2.ScanProgress.Path p a c t := by
   obtain ⟨n,steps,safe,immutable,frame,callers,read⟩ := h
   exact ⟨n,steps,safe,immutable,frame,callers⟩

 theorem effect (h : CoreRules.ReadPath p a readonly c t) : CoreRules.ReadEffect readonly c.frame c.state t.state :=
   h.choose_spec.2.2.2.2.2

 theorem read_bytes {writes : Addr → Prop} (read : CoreRules.ReadEffect readonly frame s t) : ByteEffect writes s t := by
   refine ⟨fun addr _ => ⟨congrFun read.1.2.1 addr,congrFun read.1.2.2.1 addr⟩,?_,?_⟩
   · intro addr initialized
     rw [read.1.2.2.1]
     exact initialized
   · obtain ⟨delta,trace,noWrites⟩ := read.2
     exact ⟨delta,trace,by intro e member write; rw [noWrites e member] at write; cases write⟩

#print axioms restore_read_path
end SInline.HomeExtension
