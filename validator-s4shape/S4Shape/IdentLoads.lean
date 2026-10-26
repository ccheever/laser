import S4Shape.Local
import S4Shape.IdentTables
import Validator.Showcase.FragmentV1Rules.ByteRead

-- @ref LLP 0002.003#118-s4-the-route — table reads use actual initialized immutable regions, not a table oracle.
namespace S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem shape_byte_layout : shapeProgram.layout "u8" = .ok sourceLayout := by snapshot_rfl

theorem class_member : classPool ∈ shapeProgram.constants := by rw [tables_exact]; simp
theorem letter_member : letterPool ∈ shapeProgram.constants := by rw [tables_exact]; simp

/-- Every actual load address, initialized byte and permission in a table is
justified directly by V's region contract. The extra pools are immutable. -/
theorem pool_fetch_sound (a : EntryInput) (c : Config) (pool : Constant)
    (member : pool ∈ shapeProgram.constants)
    (contract : InputContract shapeProgram a c.state.mem) (tables : TablesReady a c) :
    ∃ placement : PoolPlacement,
      a.pools.find? (·.name == pool.name) = some placement ∧
      c.frame.buffer pool.name = .ok ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩ ∧
      FetchSound shapeProgram a c.frame c.state.mem c.state.initialized
        (byteFetch pool.name placement.base pool.bytes.length c.state.mem) ∧
      ∀ j, j < pool.bytes.length → c.state.mem (placement.base + BitVec.ofNat 64 j) = pool.bytes[j]! := by
  obtain ⟨placement,found,buffer,bytes⟩ := tables pool member
  let region : Region := ⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩
  have regionMember : region ∈ entryRegions shapeProgram a := by
    apply List.mem_append_right
    apply List.mem_filterMap.mpr
    exact ⟨pool,member,by simp only [found,Option.map_some]; rfl⟩
  have nowrap : region.NoWrap := (contract.2.2.2.2.2.2.1 region regionMember).1
  have fetch := byteFetch_sound shapeProgram a c.frame c.state.mem c.state.initialized
    pool.name region buffer shape_byte_layout regionMember nowrap (fun j hj => (bytes j hj).2)
  exact ⟨placement,found,buffer,fetch,fun j hj => (bytes j hj).1⟩

/-- All 256 loaded class bytes implement the frozen word predicate. -/
theorem loaded_class_test (a : EntryInput) (c : Config)
    (contract : InputContract shapeProgram a c.state.mem) (tables : TablesReady a c) :
    ∃ placement : PoolPlacement,
      c.frame.buffer "$shapeClassTable" = .ok ⟨"$shapeClassTable","$shapeClassTable",.constant,placement.base,256,"u8",false⟩ ∧
      FetchSound shapeProgram a c.frame c.state.mem c.state.initialized
        (byteFetch "$shapeClassTable" placement.base 256 c.state.mem) ∧
      ∀ b : Byte, (c.state.mem (placement.base + BitVec.ofNat 64 b.toNat) != 0) = wordByte b.toNat := by
  obtain ⟨placement,_,buffer,fetch,pinned⟩ := pool_fetch_sound a c classPool class_member contract tables
  refine ⟨placement,?_,?_,?_⟩
  · simpa only [classPool,class_length] using buffer
  · simpa only [classPool,class_length] using fetch
  · intro b
    have value := pinned b.toNat (by simpa only [classPool,class_length] using b.isLt)
    change c.state.mem (placement.base + BitVec.ofNat 64 b.toNat) = classBytes[b.toNat]! at value
    rw [value,List.getElem!_of_getElem? (class_lookup b.toNat b.isLt)]
    cases wordByte b.toNat <;> rfl

/-- All 256 loaded lookahead bytes implement the frozen letter predicate. -/
theorem loaded_letter_test (a : EntryInput) (c : Config)
    (contract : InputContract shapeProgram a c.state.mem) (tables : TablesReady a c) :
    ∃ placement : PoolPlacement,
      c.frame.buffer "$shapeLetterTable" = .ok ⟨"$shapeLetterTable","$shapeLetterTable",.constant,placement.base,256,"u8",false⟩ ∧
      FetchSound shapeProgram a c.frame c.state.mem c.state.initialized
        (byteFetch "$shapeLetterTable" placement.base 256 c.state.mem) ∧
      ∀ b : Byte, (c.state.mem (placement.base + BitVec.ofNat 64 b.toNat) != 0) = letterByte b.toNat := by
  obtain ⟨placement,_,buffer,fetch,pinned⟩ := pool_fetch_sound a c letterPool letter_member contract tables
  refine ⟨placement,?_,?_,?_⟩
  · simpa only [letterPool,letter_length] using buffer
  · simpa only [letterPool,letter_length] using fetch
  · intro b
    have value := pinned b.toNat (by simpa only [letterPool,letter_length] using b.isLt)
    change c.state.mem (placement.base + BitVec.ofNat 64 b.toNat) = letterBytes[b.toNat]! at value
    rw [value,List.getElem!_of_getElem? (letter_lookup b.toNat b.isLt)]
    cases letterByte b.toNat <;> rfl

#print axioms loaded_class_test
#print axioms loaded_letter_test
end S4Shape.IdentProof
