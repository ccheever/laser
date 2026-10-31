import SDscan.Split.Line.Setup
import SDscan.Split.Line.Local

/-! [inferred] Complete local substitution from the real entry word 76
through word 84. Every conclusion uses the same encoded target path.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — include the entry branch, descriptor read and gap header in the checked execution.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem entry_codePC (base : Addr) (aligned : base.toNat%4 = 0)
    (nowrap : base.toNat+24420 ≤ 2^64) :
    CodePC (after 3).words (after 3).codeBitmap base (base+304) := by
  have value : (base+304).toNat = base.toNat+304 := Lower.add_toNat base 304 (by omega)
  have words : (after 3).words.length = 6105 := word_count 4
  have index : (base.toNat+304-base.toNat)/4 = 76 := by omega
  simp only [CodePC,InsideImage,value,words,index]
  refine ⟨by omega,⟨by omega,by omega⟩,?_⟩
  decide +kernel

theorem setup_inCode (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+304)
    (aligned : state.entry.input.imageBase.toNat%4 = 0)
    (nowrap : state.entry.input.imageBase.toNat+24420 ≤ 2^64) :
    Word.InCode (after 3).toArtifact setup state := by
  refine ⟨?_,?_,?_,trivial⟩
  · rw [pc]; exact entry_codePC _ aligned nowrap
  · change CodePC (after 3).words (after 3).codeBitmap state.entry.input.imageBase (state.machine.pc+17136)
    have position : state.machine.pc+17136 = state.entry.input.imageBase+BitVec.ofNat 64 (4*(4360+0)) := by rw [pc]; bv_omega
    rw [position]
    exact gap_codePC _ 0 (by decide) aligned nowrap
  · change CodePC (after 3).words (after 3).codeBitmap state.entry.input.imageBase (state.machine.pc+17136+4)
    have position : state.machine.pc+17136+4 = state.entry.input.imageBase+BitVec.ofNat 64 (4*(4360+1)) := by rw [pc]; bv_omega
    rw [position]
    exact gap_codePC _ 1 (by decide) aligned nowrap

theorem entry_execution (a : EntryInput) (state : FragmentV1Machine.State) (start : Nat)
    (area : SourceArea a state) (inside : start ≤ a.n) (nBound : a.n < 2^64)
    (pointer : descriptor state.machine = a.source)
    (home : AccessAllowed state ⟨true,state.machine.readX 6 true+19616,8⟩)
    (cursor : state.machine.x 13 = BitVec.ofNat 64 start)
    (limit : state.machine.x 9 = BitVec.ofNat 64 a.n)
    (sentinel : ScanSpec.byteAt state.machine.mem a.source a.n = 10)
    (pc : state.machine.pc = state.entry.input.imageBase+304)
    (placed : Placed (after 3).words state.entry.input.imageBase state.machine.mem)
    (aligned : state.entry.input.imageBase.toNat%4 = 0)
    (nowrap : state.entry.input.imageBase.toNat+24420 ≤ 2^64) :
    ∃ result code final,
      ScanSpec.LeastBoundary (ScanSpec.lineKeep state.machine.mem a.source) start a.n result ∧
      Word.Decodes code state ∧ final = Word.execute code state ∧
      (after 3).machine.run code.length state = some final ∧
      Word.Safe code state ∧ Word.InCode (after 3).toArtifact code state ∧
      (∀ instruction ∈ code, ReservedInstruction instruction) ∧
      final.machine.x 13 = BitVec.ofNat 64 result ∧
      final.machine.pc = state.entry.input.imageBase+336 ∧
      final.machine.mem = state.machine.mem ∧ final.initialized = state.initialized ∧
      DataFrame state.machine final.machine := by
  let next := Word.execute setup state
  have raw : next.machine = prepared state.machine := (execute_calculate setup state).trans (setup_result state.machine)
  have frame := code_frame setup setup_frames state.machine
  have memory : next.machine.mem = state.machine.mem := by rw [raw]; rfl
  have nextPointer : next.machine.x 1 = a.source := by
    rw [raw]
    simp +decide [prepared,Arm64.State.writeX,Arm64.State.writeV,pointer]
  have nextCursor : next.machine.x 13 = BitVec.ofNat 64 start := by
    rw [raw]
    simp +decide [prepared,Arm64.State.writeX,Arm64.State.writeV,cursor]
  have nextLimit : next.machine.x 9 = BitVec.ofNat 64 a.n := by
    rw [raw]
    simp +decide [prepared,Arm64.State.writeX,Arm64.State.writeV,limit]
  have constant : next.machine.v 1 = Showcase.splat 10 := by
    rw [raw]
    simp +decide [prepared,Arm64.State.writeV]
  have nextPC : next.machine.pc = next.entry.input.imageBase+17448 := by rw [raw]; change state.machine.pc+17144 = state.entry.input.imageBase+17448; rw [pc]; bv_omega
  have nextPlaced : Placed (after 3).words next.entry.input.imageBase next.machine.mem := by
    rw [memory]; exact placed
  obtain ⟨result,body,final,least,_code,bodyDecoded,bodyFinal,ran,safe,inCode,reserved,found,returned,bytes,ghosts,framed⟩ :=
    local_execution a next start (area.execute a state setup) inside nBound nextPointer nextCursor nextLimit constant
      (by rw [memory]; exact sentinel) nextPC nextPlaced aligned nowrap
  let code := setup++body
  have headerDecode := setup_decodes state pc placed
  have headerRun := Word.run_of_decodes setup state headerDecode
  have combined := Word.run_trans headerRun ran
  refine ⟨result,code,final,?_,?_,?_,?_,?_,?_,?_,found,returned,bytes.trans memory,ghosts.trans (setup_ghost state),?_⟩
  · simpa only [memory,Word.execute_entry] using least
  · exact Word.decodes_append setup body state |>.mpr ⟨headerDecode,bodyDecoded⟩
  · rw [Word.execute_append]
    exact bodyFinal
  · change FragmentV1Machine.run (setup++body).length state = some final
    rw [List.length_append]
    exact combined
  · exact Word.safe_append setup body state |>.mpr ⟨setup_safe state home,safe⟩
  · exact Word.inCode_append (after 3).toArtifact setup body state |>.mpr ⟨setup_inCode state pc aligned nowrap,inCode⟩
  · intro instruction member
    rcases List.mem_append.mp member with header | bodyMember
    · have one := setup_frames instruction header
      intro raw
      have frame := one raw
      exact ⟨frame.2.1,frame.2.2.1 6 (by decide),frame.2.2.1 18 (by decide),
        frame.2.2.1 29 (by decide),fun r lo hi => frame.2.2.2 r (by simp; omega)⟩
    · exact reserved instruction bodyMember
  · rw [setup_result] at frame
    rw [raw] at framed
    exact ⟨framed.1.trans frame.1,framed.2.1.trans frame.2.1,
      fun r absent => (framed.2.2.1 r absent).trans (frame.2.2.1 r absent),
      fun r absent => (framed.2.2.2 r absent).trans (frame.2.2.2 r absent)⟩

#print axioms entry_execution
end SDscan.Split.Line
