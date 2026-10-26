import S4Shape.V2.Prep.ScanFramePrefix
import S4Shape.V2.Prep.SourcePrepared

-- @ref LLP 0002.003#118-s4-the-route — recover the actual frozen frame slot and depth, and prove the slot bound from the first guard of the successful parent run.
namespace S4Shape.Callee.ScanTemplateSites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem source_arguments (pre : TemplatePre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_947.body :: entry.todo} c)
    (same : c.frame = entry.frame) (live : LiveFrame LaserFragment.fn_947 c)
    (pending : c.todo = .stmt (.call dst "frame" args site) :: rest) :
    ∃ (arg0 arg1 : Name) (index : BitVec 64) (depth : BitVec 32),
      c.todo = .stmt (.call [] "frame" [.buffer "toks",.value (.local arg0),.value (.local arg1)] site) :: rest ∧
      c.frame.read c.state arg0 = .ok (.bits .w64 index) ∧
      c.frame.read c.state arg1 = .ok (.bits .w32 depth) := by
  obtain ⟨start,limit,committed,scratch,slots,entryReady,restPre⟩ := pre
  have fullPre : TemplatePre a entry := ⟨start,limit,committed,scratch,slots,entryReady,restPre⟩
  have old := Round3.template_oldActivation entryReady.2
  have shaped := (source_flow_call_syntax entryReady.2 old returns_certificate shape_certificate scope_certificate reached same pending).1
  have argumentShape : ∃ arg0 arg1,
      c.todo = .stmt (.call [] "frame" [.buffer "toks",.value (.local arg0),.value (.local arg1)] site) :: rest := by
    unfold shape at shaped
    split at shaped <;> simp_all
  obtain ⟨arg0,arg1,pending'⟩ := argumentShape
  obtain ⟨run⟩ := template_frozen a entry fullPre
  obtain ⟨entered,prepared⟩ := call_prepared_of_source entryReady.2 old run reached same pending'
  obtain ⟨index,depth,read0,read1⟩ := arguments_of_prepared (c := {c with todo := rest})
    (fun b member => (live.bounds b member).1) prepared
  exact ⟨arg0,arg1,index,depth,pending',read0,read1⟩

 theorem source_bound (pre : TemplatePre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_947.body :: entry.todo} c)
    (same : c.frame = entry.frame) (live : LiveFrame LaserFragment.fn_947 c) (tokens : Tokens a c)
    (pending : c.todo = .stmt (.call dst "frame" args site) :: rest) :
    ∃ (arg0 arg1 : Name) (index : Nat) (depth : BitVec 32),
      c.todo = .stmt (.call [] "frame" [.buffer "toks",.value (.local arg0),.value (.local arg1)] site) :: rest ∧
      index < a.tokenCapacity ∧ c.frame.read c.state arg0 = .ok (u64 index) ∧
      c.frame.read c.state arg1 = .ok (.bits .w32 depth) := by
  obtain ⟨arg0,arg1,index,depth,pending',read0,read1⟩ := source_arguments pre reached same live pending
  have read0' : c.frame.read c.state arg0 = .ok (u64 index.toNat) := by simpa [u64] using read0
  obtain ⟨ba,binding0⟩ := read_binding read0'
  obtain ⟨bb,binding1⟩ := read_binding read1
  have liveSource : Scanners.Live c := ⟨fun b member => (live.bounds b member).1,live.fresh,
    by rw [live.function]; decide,
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)⟩
  let parent := {c with todo := rest}
  let base := frameCallee a parent index.toNat depth
  let setup : CallSetup lexerS3 LaserFragment.fn_946 c base :=
    ⟨[],"frame",[.buffer "toks",.value (.local arg0),.value (.local arg1)],site,rest,pending',rfl,
      frame_prepare (c := parent) tokens liveSource arg0 arg1 ba bb binding0 read0' binding1 read1⟩
  have prefix_ := reached.trans ((Steps.single setup.step).trans (guard_prefix a parent index depth))
  obtain ⟨run⟩ := template_frozen a entry pre
  obtain ⟨start,limit,committed,scratch,slots,entryReady,restPre⟩ := pre
  have bound := nested_before_return entryReady.2 (Round3.template_oldActivation entryReady.2) run prefix_
    ⟨⟨c.frame,rest,[]⟩,by simp [guardPoint,frameCallee,parent],same⟩
  obtain ⟨t,next⟩ := next_of_steps_positive (by omega) (cancel_prefix prefix_ run.segment.path (Nat.le_of_lt bound))
  exact ⟨arg0,arg1,index.toNat,depth,pending',guard_bound tokens.1.1.2.2.1 next,read0',read1⟩

#print axioms source_arguments
#print axioms source_bound
end S4Shape.Callee.ScanTemplateSites
