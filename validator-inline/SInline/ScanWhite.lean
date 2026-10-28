import SInline.ScanResources
import SInline.ExtendControl
import SInline.CallerDeclarations
import S4Shape.V2.ScanJoint.White

-- @ref LLP 0002.003#118-s4-the-route — execute the unchanged whitespace prefix and its nearest continue against the actual inline loop marker.
namespace SInline.ScanWhite
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanValues.White (front leftTail rightTail)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 def left := ScanCode.rewrite leftTail
 def right := ScanCode.rewrite rightTail
 theorem body_shape : ScanCode.body = .seq (.seq front left) right := by
   unfold ScanCode.body
   rw [S4Shape.V2.ScanValues.White.body_shape]
   rfl

 theorem body_checked (b : ScanBody.Point o entry)
    (white : spaceByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = true) :
    ∃ t, Checked inlineProgram o.av ScanCode.body
      {b.actual with todo := ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)}
      .continueLoop [] t ∧ t.frame = b.actual.frame ∧
      ReadEffect Scan.scanReadonly b.actual.frame b.actual.state t.state ∧
      Inputs t [("i@1393",u64 (b.logical.cursor+1))] ∧
      (∀ mode, loopExit mode t.todo =
        loopExit mode (ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry))) := by
   let base := {b.actual with todo := ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)}
   let start := {base with todo := .stmt left:: .stmt right::base.todo}
   obtain ⟨bad,inputs⟩ := S4Shape.V2.ScanValues.White.target_inputs b.logical
   have actualInputs : Inputs b.actual (Scan.scanEnv b.logical.current b.logical.cursor o.finish bad) :=
     fun nv member => ScanBody.reads b nv.1 _ (inputs nv member)
   have whiteV : spaceByte (byteAt o.av b.actual.state.mem b.logical.cursor) = true := by
     rw [←ScanResources.byte_eq b b.logical.cursor (by have := b.logical.sync.finish_bound; have := b.logical.inside; omega)]
     exact white
   obtain ⟨env,executed,values⟩ := S4Shape.V2.ScanValues.White.front_exec o.av b.actual.state.mem
     b.logical.current b.logical.cursor o.finish bad
     (by have : o.af.n ≤ 16777214 := b.logical.sync.frozenInv.1.1.1.1; have := o.same.2.2.2.2.1; omega)
     b.logical.inside (by have := b.logical.sync.finish_bound; have := o.same.2.2.2.2.1; omega) whiteV
   have executed' := ExtendControl.read S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan
     Scan.scanReadonly (Scan.sourceLengths o.av) (byteFetch "b" o.av.source (o.av.n+64) b.actual.state.mem)
     front _ _ _ executed
   obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound inlineProgram o.av front start
     b.live.shape b.live.distinct (agrees_of_inputs actualInputs)
     (ScanResources.source_lengths b) (ScanResources.source_fetch b) executed'
   have inner : Checked inlineProgram o.av (.seq front left)
       {base with todo := .stmt right::base.todo} .continueLoop [] t :=
     checked_seq_exit checked (by decide)
   have outer : Checked inlineProgram o.av ScanCode.body base .continueLoop [] t := by
     rw [body_shape]
     exact checked_seq_exit inner (by decide)
   refine ⟨t,outer,frame,effect,?_,?_⟩
   · apply inputs_of_agrees agree
     intro nv member
     rcases List.mem_singleton.mp member with rfl
     exact values ("i@1393",u64 (b.logical.cursor+1)) (by simp)
   · intro mode
     simpa only [start,base,loopExit] using stack mode

#print axioms body_checked
end SInline.ScanWhite
