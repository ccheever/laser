import SShape.Split.Control.NewlineByteCalc
import SShape.Split.Control.NewlineFacts
import SShape.Split.Control.Segments

/-! [inferred] Both newline loads use actual source-prefix provenance. The
first load supplies the descriptor; the next located source instruction then
supplies the byte domain. No target safety or memory row is assumed.
-- @ref LLP 0002.003#34-producers — connect newline memory predicates to actual returning source prefixes.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem descriptor_address (state : Arm64.State) :
    (Arm64.address (Arm64.exec (.memory true .x 1 6 (.offset 19616)) state) 1 (.reg 13 .uxtx 0)).1 = descriptor state+state.x 13 := by
  simp +decide [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.State.readX,Arm64.State.writeX,Arm64.extend,Arm64.Size.bytes,descriptor]

 theorem newline_read_equal (run : Run) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run 80 source target)
    (rest : List Instr) (history : History run (Certificate.source 80::rest) source)
    (located : Word.Located STune.tunedImage (Certificate.source 80::rest) source)
    (segmentLocated : Word.Located STune.tunedImage byteSource.toList source) :
    newlineByte source.machine = newlineByte target.machine := by
  have firstActual : Certificate.source 80 = .memory true .x 1 6 (.offset 19616) := by decide +kernel
  have secondActual : Certificate.source 81 = .memory true .b 3 1 (.reg 13 .uxtx 0) := by decide +kernel
  have firstHistory : History run (.memory true .x 1 6 (.offset 19616)::rest) source := by rw [←firstActual]; exact history
  have firstDomain := history_read_domain run rest source .x 1 6 (.offset 19616) firstHistory (by decide)
  have firstAddress : (Arm64.address source.machine 6 (.offset 19616)).1 = source.machine.x 6+19616 := rfl
  have descriptorEq : descriptor source.machine = descriptor target.machine := by
    have values := STune.Split.Control.read_bytes (readByte run.a) source target heap.bytes
      (Arm64.address source.machine 6 (.offset 19616)).1 8 firstDomain
    change source.machine.mem.readLE (source.machine.x 6+19616) 8 = target.machine.mem.readLE (target.machine.x 6+19616) 8
    rw [firstAddress,heap.sourceBase] at values
    rw [heap.sourceBase,heap.targetBase]
    exact values
  have prefixLocated : Word.Located STune.tunedImage [Certificate.source 80,Certificate.source 81] source := by
    have pin : byteSource.toList = Certificate.source 80::Certificate.source 81::
      [Certificate.source 82,Certificate.source 83,Certificate.source 84,Certificate.source 85,Certificate.source 86,Certificate.source 87] := by decide +kernel
    rw [pin] at segmentLocated
    exact ⟨segmentLocated.1,segmentLocated.2.1,trivial⟩
  obtain ⟨tail,split⟩ := segment_prefix run [Certificate.source 80,Certificate.source 81]
    (Certificate.source 80::rest) source heap.sourceEntry prefixLocated located history.returned
  have secondHistory := history.after [Certificate.source 80] (Certificate.source 81::tail) split
  have typedHistory : History run (.memory true .b 3 1 (.reg 13 .uxtx 0)::tail)
      (Word.exec (.memory true .x 1 6 (.offset 19616)) source) := by
    rw [firstActual,secondActual] at secondHistory
    exact secondHistory
  have domain := history_read_domain run tail _ .b 3 1 (.reg 13 .uxtx 0) typedHistory (by decide)
  have addressEq : (Arm64.address (Word.exec (.memory true .x 1 6 (.offset 19616)) source).machine 1 (.reg 13 .uxtx 0)).1 = descriptor source.machine+source.machine.x 13 :=
    descriptor_address source.machine
  rw [addressEq] at domain
  have values := STune.Split.Control.read_bytes (readByte run.a) source target heap.bytes
    (descriptor source.machine+source.machine.x 13) 1 domain
  unfold newlineByte
  rw [descriptorEq,normal.data.1 13 (by decide +kernel)] at values ⊢
  rw [values]

end SShape.Split.Control
