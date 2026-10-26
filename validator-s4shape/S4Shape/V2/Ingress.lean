import S4Shape.V2.EntryMemory
import S4Shape.V2.Compilation
import S4Shape.Assembly
import Validator.S3.Memory
import Validator.Lower.FragmentV1.Simulation.Assembly

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive V2 ingress from existing static rows and the unchanged generic proof.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

theorem shape_ingress
    (compiled : compiler.compile shapeProgram = .ok shapeImage)
    (certificate : Certificate.LoweringCertificate shapeProgram shapeAllocation shapeImage) :
    Ingress shapeProgram shapeImage := by
  intro a m raw hc he ha ir start
  have frozenContract : InputContract lexerS3 a m := by rw [← input_contract_eq]; exact hc
  have rawContract : InputContract shapeProgram a raw.mem := by
    rw [input_contract_eq]
    apply S3.input_contract_of_regions a m raw.mem frozenContract
    intro r hr addr inside
    have same := he.1 r (by rw [regions_eq]; exact hr) addr inside
    change raw.mem addr = m addr at same
    exact same
  have rawEntry : MachineEntry shapeProgram shapeImage.machine.mem shapeImage.machine.initialized shapeImage.machine.reg
      a raw.mem (FragmentV1Machine.lift shapeProgram a raw) := ⟨by intros; rfl,he.2⟩
  let rawIR : Config := {ir with state := {ir.state with mem := raw.mem}}
  have rawStart : entryStart shapeProgram a raw.mem = .ok rawIR := by
    rw [entry_start_memory shapeProgram a m raw.mem,start]
    rfl
  have static := Simulation.static_of_compile compiler checkerSound placementSound
    shapeProgram shapeAllocation shapeImage (compiles_with_of_compile compiled) certificate
  obtain ⟨n,body,prefix_,related⟩ := Simulation.entry_stateRel shapeProgram shapeAllocation shapeImage
    static a raw rawIR rawContract rawEntry ha rawStart
  have moved := S3.stateRel_with_memory shapeProgram shapeImage a rawIR body m related
    (fun r hr _ addr inside => he.1 r hr addr inside)
  obtain ⟨fn,lookup,name,decls,results,buffers,todo,callers,cells,nextCell,memory,initialized,accesses,fresh⟩ :=
    Simulation.Boundary.entryStart_shape shapeProgram a m ir start
  have restored : {rawIR with state := {rawIR.state with mem := m}} = ir := by
    dsimp only [rawIR]
    rw [← memory]
  rw [restored] at moved
  exact ⟨n,body,prefix_,moved⟩

#print axioms shape_ingress
end S4Shape.V2
