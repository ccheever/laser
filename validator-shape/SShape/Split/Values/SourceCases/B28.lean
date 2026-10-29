import SShape.Split.Values.SourcePlans
import SShape.Split.Values.SourceCode

-- @ref LLP 0002.003#34-producers — keep each intermediate machine abstract while checking the actual local path.
namespace SShape.Split.Values.MacroPaths
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Asm ProjectionAsm SourceCode
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local irreducible] Arm64.exec

theorem source_28_aux (state : Arm64.State)
    (state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 state16 state17 state18 state19 state20 state21 state22 state23 : Arm64.State) (base : Addr)
    (e0 : Arm64.exec code_1844 state = state1)
    (e1 : Arm64.exec code_1845 state1 = state2)
    (e2 : Arm64.exec code_1846 state2 = state3)
    (e3 : Arm64.exec code_1847 state3 = state4)
    (e4 : Arm64.exec code_1848 state4 = state5)
    (e5 : Arm64.exec code_1849 state5 = state6)
    (e6 : Arm64.exec code_1850 state6 = state7)
    (e7 : Arm64.exec code_1851 state7 = state8)
    (e8 : Arm64.exec code_1852 state8 = state9)
    (e9 : Arm64.exec code_1853 state9 = state10)
    (e10 : Arm64.exec code_1854 state10 = state11)
    (e11 : Arm64.exec code_1855 state11 = state12)
    (e12 : Arm64.exec code_1856 state12 = state13)
    (e13 : Arm64.exec code_1857 state13 = state14)
    (e14 : Arm64.exec code_1858 state14 = state15)
    (e15 : Arm64.exec code_1859 state15 = state16)
    (e16 : Arm64.exec code_1860 state16 = state17)
    (e17 : Arm64.exec code_1861 state17 = state18)
    (e18 : Arm64.exec code_1862 state18 = state19)
    (e19 : Arm64.exec code_1863 state19 = state20)
    (e20 : Arm64.exec code_1864 state20 = state21)
    (e21 : Arm64.exec code_1865 state21 = state22)
    (e22 : Arm64.exec code_1866 state22 = state23)
    (pc : state.pc = base+7376) (guard : Guard (state.x 12) 8) :
    PCs base 1867 p28 state ∧
      (Lower.execList (instructions p28) state).x 0 = 0 := by
  have bounds := guard
  change 123 ≤ (state.x (⟨12,by decide⟩ : Fin 31)).toNat ∧
    (state.x (⟨12,by decide⟩ : Fin 31)).toNat < 18446744073709551616 at bounds
  have h48l : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat < 48) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h57h : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat > 57) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h65l : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat < 65) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90h : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat > 90) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h95e : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat = 95) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97l : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat < 97) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122h : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat > 122) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h48g : decide (48 ≤ (state.x (⟨12,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h65g : decide (65 ≤ (state.x (⟨12,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h97g : decide (97 ≤ (state.x (⟨12,by decide⟩ : Fin 31)).toNat) = true := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h57b : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat ≤ 57) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h90b : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat ≤ 90) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  have h122b : decide ((state.x (⟨12,by decide⟩ : Fin 31)).toNat ≤ 122) = false := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (PCs base 1867 [(1845,code_1845),(1846,code_1846),(1847,code_1847),(1848,code_1848),(1849,code_1849),(1850,code_1850),(1851,code_1851),(1852,code_1852),(1853,code_1853),(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1844 state))) ∧ (Lower.execList [code_1845,code_1846,code_1847,code_1848,code_1849,code_1850,code_1851,code_1852,code_1853,code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1844 state)).x 0 = 0
  rw [e0]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (PCs base 1867 [(1846,code_1846),(1847,code_1847),(1848,code_1848),(1849,code_1849),(1850,code_1850),(1851,code_1851),(1852,code_1852),(1853,code_1853),(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1845 state1)))) ∧ (Lower.execList [code_1846,code_1847,code_1848,code_1849,code_1850,code_1851,code_1852,code_1853,code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1845 state1)).x 0 = 0
  rw [e1]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (PCs base 1867 [(1847,code_1847),(1848,code_1848),(1849,code_1849),(1850,code_1850),(1851,code_1851),(1852,code_1852),(1853,code_1853),(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1846 state2))))) ∧ (Lower.execList [code_1847,code_1848,code_1849,code_1850,code_1851,code_1852,code_1853,code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1846 state2)).x 0 = 0
  rw [e2]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (PCs base 1867 [(1848,code_1848),(1849,code_1849),(1850,code_1850),(1851,code_1851),(1852,code_1852),(1853,code_1853),(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1847 state3)))))) ∧ (Lower.execList [code_1848,code_1849,code_1850,code_1851,code_1852,code_1853,code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1847 state3)).x 0 = 0
  rw [e3]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (PCs base 1867 [(1849,code_1849),(1850,code_1850),(1851,code_1851),(1852,code_1852),(1853,code_1853),(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1848 state4))))))) ∧ (Lower.execList [code_1849,code_1850,code_1851,code_1852,code_1853,code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1848 state4)).x 0 = 0
  rw [e4]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (PCs base 1867 [(1850,code_1850),(1851,code_1851),(1852,code_1852),(1853,code_1853),(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1849 state5)))))))) ∧ (Lower.execList [code_1850,code_1851,code_1852,code_1853,code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1849 state5)).x 0 = 0
  rw [e5]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (PCs base 1867 [(1851,code_1851),(1852,code_1852),(1853,code_1853),(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1850 state6))))))))) ∧ (Lower.execList [code_1851,code_1852,code_1853,code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1850 state6)).x 0 = 0
  rw [e6]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (PCs base 1867 [(1852,code_1852),(1853,code_1853),(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1851 state7)))))))))) ∧ (Lower.execList [code_1852,code_1853,code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1851 state7)).x 0 = 0
  rw [e7]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (PCs base 1867 [(1853,code_1853),(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1852 state8))))))))))) ∧ (Lower.execList [code_1853,code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1852 state8)).x 0 = 0
  rw [e8]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (PCs base 1867 [(1854,code_1854),(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1853 state9)))))))))))) ∧ (Lower.execList [code_1854,code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1853 state9)).x 0 = 0
  rw [e9]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (PCs base 1867 [(1855,code_1855),(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1854 state10))))))))))))) ∧ (Lower.execList [code_1855,code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1854 state10)).x 0 = 0
  rw [e10]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (PCs base 1867 [(1856,code_1856),(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1855 state11)))))))))))))) ∧ (Lower.execList [code_1856,code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1855 state11)).x 0 = 0
  rw [e11]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (PCs base 1867 [(1857,code_1857),(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1856 state12))))))))))))))) ∧ (Lower.execList [code_1857,code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1856 state12)).x 0 = 0
  rw [e12]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (PCs base 1867 [(1858,code_1858),(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1857 state13)))))))))))))))) ∧ (Lower.execList [code_1858,code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1857 state13)).x 0 = 0
  rw [e13]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (PCs base 1867 [(1859,code_1859),(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1858 state14))))))))))))))))) ∧ (Lower.execList [code_1859,code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1858 state14)).x 0 = 0
  rw [e14]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (state15.pc = base+BitVec.ofNat 64 (4*1859) ∧ (PCs base 1867 [(1860,code_1860),(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1859 state15)))))))))))))))))) ∧ (Lower.execList [code_1860,code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1859 state15)).x 0 = 0
  rw [e15]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (state15.pc = base+BitVec.ofNat 64 (4*1859) ∧ (state16.pc = base+BitVec.ofNat 64 (4*1860) ∧ (PCs base 1867 [(1861,code_1861),(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1860 state16))))))))))))))))))) ∧ (Lower.execList [code_1861,code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1860 state16)).x 0 = 0
  rw [e16]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (state15.pc = base+BitVec.ofNat 64 (4*1859) ∧ (state16.pc = base+BitVec.ofNat 64 (4*1860) ∧ (state17.pc = base+BitVec.ofNat 64 (4*1861) ∧ (PCs base 1867 [(1862,code_1862),(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1861 state17)))))))))))))))))))) ∧ (Lower.execList [code_1862,code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1861 state17)).x 0 = 0
  rw [e17]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (state15.pc = base+BitVec.ofNat 64 (4*1859) ∧ (state16.pc = base+BitVec.ofNat 64 (4*1860) ∧ (state17.pc = base+BitVec.ofNat 64 (4*1861) ∧ (state18.pc = base+BitVec.ofNat 64 (4*1862) ∧ (PCs base 1867 [(1863,code_1863),(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1862 state18))))))))))))))))))))) ∧ (Lower.execList [code_1863,code_1864,code_1865,code_1866] (Arm64.exec code_1862 state18)).x 0 = 0
  rw [e18]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (state15.pc = base+BitVec.ofNat 64 (4*1859) ∧ (state16.pc = base+BitVec.ofNat 64 (4*1860) ∧ (state17.pc = base+BitVec.ofNat 64 (4*1861) ∧ (state18.pc = base+BitVec.ofNat 64 (4*1862) ∧ (state19.pc = base+BitVec.ofNat 64 (4*1863) ∧ (PCs base 1867 [(1864,code_1864),(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1863 state19)))))))))))))))))))))) ∧ (Lower.execList [code_1864,code_1865,code_1866] (Arm64.exec code_1863 state19)).x 0 = 0
  rw [e19]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (state15.pc = base+BitVec.ofNat 64 (4*1859) ∧ (state16.pc = base+BitVec.ofNat 64 (4*1860) ∧ (state17.pc = base+BitVec.ofNat 64 (4*1861) ∧ (state18.pc = base+BitVec.ofNat 64 (4*1862) ∧ (state19.pc = base+BitVec.ofNat 64 (4*1863) ∧ (state20.pc = base+BitVec.ofNat 64 (4*1864) ∧ (PCs base 1867 [(1865,code_1865),(1866,code_1866)] (Arm64.exec code_1864 state20))))))))))))))))))))))) ∧ (Lower.execList [code_1865,code_1866] (Arm64.exec code_1864 state20)).x 0 = 0
  rw [e20]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (state15.pc = base+BitVec.ofNat 64 (4*1859) ∧ (state16.pc = base+BitVec.ofNat 64 (4*1860) ∧ (state17.pc = base+BitVec.ofNat 64 (4*1861) ∧ (state18.pc = base+BitVec.ofNat 64 (4*1862) ∧ (state19.pc = base+BitVec.ofNat 64 (4*1863) ∧ (state20.pc = base+BitVec.ofNat 64 (4*1864) ∧ (state21.pc = base+BitVec.ofNat 64 (4*1865) ∧ (PCs base 1867 [(1866,code_1866)] (Arm64.exec code_1865 state21)))))))))))))))))))))))) ∧ (Lower.execList [code_1866] (Arm64.exec code_1865 state21)).x 0 = 0
  rw [e21]
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (state15.pc = base+BitVec.ofNat 64 (4*1859) ∧ (state16.pc = base+BitVec.ofNat 64 (4*1860) ∧ (state17.pc = base+BitVec.ofNat 64 (4*1861) ∧ (state18.pc = base+BitVec.ofNat 64 (4*1862) ∧ (state19.pc = base+BitVec.ofNat 64 (4*1863) ∧ (state20.pc = base+BitVec.ofNat 64 (4*1864) ∧ (state21.pc = base+BitVec.ofNat 64 (4*1865) ∧ (state22.pc = base+BitVec.ofNat 64 (4*1866) ∧ (PCs base 1867 [] (Arm64.exec code_1866 state22))))))))))))))))))))))))) ∧ (Lower.execList [] (Arm64.exec code_1866 state22)).x 0 = 0
  rw [e22]
  have xp0 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e0).symm
  have fp0 := (congrArg Arm64.State.flags e0).symm
  have pp0 := (congrArg Arm64.State.pc e0).symm
  simp only [code_1844,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp0 fp0 pp0
  have xp1 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e1).symm
  have fp1 := (congrArg Arm64.State.flags e1).symm
  have pp1 := (congrArg Arm64.State.pc e1).symm
  simp only [code_1845,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp1 fp1 pp1
  have xp2 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e2).symm
  have fp2 := (congrArg Arm64.State.flags e2).symm
  have pp2 := (congrArg Arm64.State.pc e2).symm
  simp only [code_1846,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp2 fp2 pp2
  have xp3 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e3).symm
  have fp3 := (congrArg Arm64.State.flags e3).symm
  have pp3 := (congrArg Arm64.State.pc e3).symm
  simp only [code_1847,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp3 fp3 pp3
  have xp4 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e4).symm
  have fp4 := (congrArg Arm64.State.flags e4).symm
  have pp4 := (congrArg Arm64.State.pc e4).symm
  simp only [code_1848,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp4 fp4 pp4
  have xp5 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e5).symm
  have fp5 := (congrArg Arm64.State.flags e5).symm
  have pp5 := (congrArg Arm64.State.pc e5).symm
  simp only [code_1849,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp5 fp5 pp5
  have xp6 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e6).symm
  have fp6 := (congrArg Arm64.State.flags e6).symm
  have pp6 := (congrArg Arm64.State.pc e6).symm
  simp only [code_1850,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp6 fp6 pp6
  have xp7 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e7).symm
  have fp7 := (congrArg Arm64.State.flags e7).symm
  have pp7 := (congrArg Arm64.State.pc e7).symm
  simp only [code_1851,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp7 fp7 pp7
  have xp8 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e8).symm
  have fp8 := (congrArg Arm64.State.flags e8).symm
  have pp8 := (congrArg Arm64.State.pc e8).symm
  simp only [code_1852,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp8 fp8 pp8
  have xp9 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e9).symm
  have fp9 := (congrArg Arm64.State.flags e9).symm
  have pp9 := (congrArg Arm64.State.pc e9).symm
  simp only [code_1853,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp9 fp9 pp9
  have xp10 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e10).symm
  have fp10 := (congrArg Arm64.State.flags e10).symm
  have pp10 := (congrArg Arm64.State.pc e10).symm
  simp only [code_1854,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp10 fp10 pp10
  have xp11 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e11).symm
  have fp11 := (congrArg Arm64.State.flags e11).symm
  have pp11 := (congrArg Arm64.State.pc e11).symm
  simp only [code_1855,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp11 fp11 pp11
  have xp12 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e12).symm
  have fp12 := (congrArg Arm64.State.flags e12).symm
  have pp12 := (congrArg Arm64.State.pc e12).symm
  simp only [code_1856,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp12 fp12 pp12
  have xp13 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e13).symm
  have fp13 := (congrArg Arm64.State.flags e13).symm
  have pp13 := (congrArg Arm64.State.pc e13).symm
  simp only [code_1857,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp13 fp13 pp13
  have xp14 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e14).symm
  have fp14 := (congrArg Arm64.State.flags e14).symm
  have pp14 := (congrArg Arm64.State.pc e14).symm
  simp only [code_1858,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp14 fp14 pp14
  have xp15 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e15).symm
  have fp15 := (congrArg Arm64.State.flags e15).symm
  have pp15 := (congrArg Arm64.State.pc e15).symm
  simp only [code_1859,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp15 fp15 pp15
  have xp16 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e16).symm
  have fp16 := (congrArg Arm64.State.flags e16).symm
  have pp16 := (congrArg Arm64.State.pc e16).symm
  simp only [code_1860,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp16 fp16 pp16
  have xp17 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e17).symm
  have fp17 := (congrArg Arm64.State.flags e17).symm
  have pp17 := (congrArg Arm64.State.pc e17).symm
  simp only [code_1861,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp17 fp17 pp17
  have xp18 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e18).symm
  have fp18 := (congrArg Arm64.State.flags e18).symm
  have pp18 := (congrArg Arm64.State.pc e18).symm
  simp only [code_1862,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp18 fp18 pp18
  have xp19 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e19).symm
  have fp19 := (congrArg Arm64.State.flags e19).symm
  have pp19 := (congrArg Arm64.State.pc e19).symm
  simp only [code_1863,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp19 fp19 pp19
  have xp20 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e20).symm
  have fp20 := (congrArg Arm64.State.flags e20).symm
  have pp20 := (congrArg Arm64.State.pc e20).symm
  simp only [code_1864,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp20 fp20 pp20
  have xp21 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e21).symm
  have fp21 := (congrArg Arm64.State.flags e21).symm
  have pp21 := (congrArg Arm64.State.pc e21).symm
  simp only [code_1865,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp21 fp21 pp21
  have xp22 := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e22).symm
  have fp22 := (congrArg Arm64.State.flags e22).symm
  have pp22 := (congrArg Arm64.State.pc e22).symm
  simp only [code_1866,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true] at xp22 fp22 pp22
  change (state.pc = base+BitVec.ofNat 64 (4*1844) ∧ (state1.pc = base+BitVec.ofNat 64 (4*1845) ∧ (state2.pc = base+BitVec.ofNat 64 (4*1846) ∧ (state3.pc = base+BitVec.ofNat 64 (4*1847) ∧ (state4.pc = base+BitVec.ofNat 64 (4*1848) ∧ (state5.pc = base+BitVec.ofNat 64 (4*1849) ∧ (state6.pc = base+BitVec.ofNat 64 (4*1850) ∧ (state7.pc = base+BitVec.ofNat 64 (4*1851) ∧ (state8.pc = base+BitVec.ofNat 64 (4*1852) ∧ (state9.pc = base+BitVec.ofNat 64 (4*1853) ∧ (state10.pc = base+BitVec.ofNat 64 (4*1854) ∧ (state11.pc = base+BitVec.ofNat 64 (4*1855) ∧ (state12.pc = base+BitVec.ofNat 64 (4*1856) ∧ (state13.pc = base+BitVec.ofNat 64 (4*1857) ∧ (state14.pc = base+BitVec.ofNat 64 (4*1858) ∧ (state15.pc = base+BitVec.ofNat 64 (4*1859) ∧ (state16.pc = base+BitVec.ofNat 64 (4*1860) ∧ (state17.pc = base+BitVec.ofNat 64 (4*1861) ∧ (state18.pc = base+BitVec.ofNat 64 (4*1862) ∧ (state19.pc = base+BitVec.ofNat 64 (4*1863) ∧ (state20.pc = base+BitVec.ofNat 64 (4*1864) ∧ (state21.pc = base+BitVec.ofNat 64 (4*1865) ∧ (state22.pc = base+BitVec.ofNat 64 (4*1866) ∧ (state23.pc = base+BitVec.ofNat 64 (4*1867))))))))))))))))))))))))) ∧ state23.x 0 = 0
  simp only [xp22,fp22,pp22,xp21,fp21,pp21,xp20,fp20,pp20,xp19,fp19,pp19,xp18,fp18,pp18,xp17,fp17,pp17,xp16,fp16,pp16,xp15,fp15,pp15,xp14,fp14,pp14,xp13,fp13,pp13,xp12,fp12,pp12,xp11,fp11,pp11,xp10,fp10,pp10,xp9,fp9,pp9,xp8,fp8,pp8,xp7,fp7,pp7,xp6,fp6,pp6,xp5,fp5,pp5,xp4,fp4,pp4,xp3,fp3,pp3,xp2,fp2,pp2,xp1,fp1,pp1,xp0,fp0,pp0,cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true,cond0_bits,cond1_bits,cond2_bits,cond3_bits,cond8_bits,cond9_bits,Asm.beq_nat,bne,h48l,h57h,h65l,h90h,h95e,h97l,h122h,h48g,h65g,h97g,h57b,h90b,h122b]
  simp only [Bool.false_eq_true,Bool.true_eq_false,↓reduceIte,pc,BitVec.add_assoc]
  repeat' constructor
  all_goals rfl

theorem source_28 (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+7376) (guard : Guard (state.x 12) 8) :
    PCs base 1867 p28 state ∧ (Lower.execList (instructions p28) state).x 0 = 0 := by
  let state1 := Arm64.exec code_1844 state
  let state2 := Arm64.exec code_1845 state1
  let state3 := Arm64.exec code_1846 state2
  let state4 := Arm64.exec code_1847 state3
  let state5 := Arm64.exec code_1848 state4
  let state6 := Arm64.exec code_1849 state5
  let state7 := Arm64.exec code_1850 state6
  let state8 := Arm64.exec code_1851 state7
  let state9 := Arm64.exec code_1852 state8
  let state10 := Arm64.exec code_1853 state9
  let state11 := Arm64.exec code_1854 state10
  let state12 := Arm64.exec code_1855 state11
  let state13 := Arm64.exec code_1856 state12
  let state14 := Arm64.exec code_1857 state13
  let state15 := Arm64.exec code_1858 state14
  let state16 := Arm64.exec code_1859 state15
  let state17 := Arm64.exec code_1860 state16
  let state18 := Arm64.exec code_1861 state17
  let state19 := Arm64.exec code_1862 state18
  let state20 := Arm64.exec code_1863 state19
  let state21 := Arm64.exec code_1864 state20
  let state22 := Arm64.exec code_1865 state21
  let state23 := Arm64.exec code_1866 state22
  exact source_28_aux state state1 state2 state3 state4 state5 state6 state7 state8 state9 state10 state11 state12 state13 state14 state15 state16 state17 state18 state19 state20 state21 state22 state23 base rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl rfl pc guard
#print axioms source_28
end SShape.Split.Values.MacroPaths
