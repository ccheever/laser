import SInline.RootRead
import S4Shape.V2.RootJoint.PhysicalHalf

-- @ref LLP 0002.003#118-s4-the-route — compose actual inline-program read-only blocks while preserving arbitrary caller cells and public bytes.
namespace SInline.RootRun
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure Run (a : EntryInput) (stmt : Stmt) (c : Config) (exit_ : ControlExit) (t : Config) : Prop where
  checked : Checked inlineProgram a stmt c exit_ [] t
  frame : t.frame = c.frame
  callers : t.callers = c.callers
  effect : Hoare.AllocReadEffect RootPhysical.rootParams c.frame c.state t.state

theorem Run.of_local (checked : Checked inlineProgram a stmt c .normal [] t)
    (frame : t.frame = c.frame) (effect : LocalEffect c.frame RootPhysical.rootParams c.state t.state) :
    Run a stmt c .normal t :=
  ⟨checked,frame,by cases checked.segment <;> assumption,Hoare.AllocReadEffect.of_read (ReadEffect.localUpdate effect)⟩

theorem Run.of_read (checked : Checked inlineProgram a stmt c .normal [] t)
    (frame : t.frame = c.frame) (effect : ReadEffect RootPhysical.keep c.frame c.state t.state) :
    Run a stmt c .normal t :=
  ⟨checked,frame,by cases checked.segment <;> assumption,
    RootPhysical.alloc_restrict (Hoare.AllocReadEffect.of_read effect) (by simp [RootPhysical.keep,RootPhysical.rootParams])⟩

theorem Run.seq (first : Run a left {c with todo := .stmt right :: c.todo} .normal middle)
    (second : Run a right {middle with todo := c.todo} exit_ t) : Run a (.seq left right) c exit_ t :=
  ⟨checked_seq first.checked second.checked,second.frame.trans first.frame,second.callers.trans first.callers,
    first.effect.trans (by simpa only [first.frame] using second.effect)⟩

theorem Run.bytes (run : Run a stmt c exit_ t) : Hoare.ByteEffect (rootWrites a) c.state t.state := by
  refine ⟨fun addr _ => ⟨congrFun run.effect.memory addr,congrFun run.effect.initialized addr⟩,
    fun addr before => by rw [run.effect.initialized]; exact before,?_⟩
  obtain ⟨delta,accesses,readonly⟩ := run.effect.reads
  refine ⟨delta,accesses,?_⟩
  intro event member write j bound
  have zero := readonly event member write
  omega

noncomputable def Run.prefix (run : Run a stmt c exit_ t) :
    RootPath.Prefix (rootWrites a) {c with todo := .stmt stmt :: c.todo} t :=
  ⟨run.checked.count,run.checked.segment.path,run.bytes⟩

#print axioms Run.seq
end SInline.RootRun
