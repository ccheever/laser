import SDscan.Split.HelperIdent.ScalarCode

/-! [observed] Untrusted literal scalar letter plans with independently checked source pins. -/
namespace SDscan.Split.HelperIdent.Alpha
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
open SShape.Split.Values.MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
local instance : Inhabited Instr := ⟨.branch false 0⟩

def code_1870 : Instr := one_target_instruction% 1870
def code_1871 : Instr := one_target_instruction% 1871
def code_1872 : Instr := one_target_instruction% 1872
def code_1873 : Instr := one_target_instruction% 1873
def code_1874 : Instr := one_target_instruction% 1874
def code_1875 : Instr := one_target_instruction% 1875
def code_1876 : Instr := one_target_instruction% 1876
def code_1877 : Instr := one_target_instruction% 1877
def code_1878 : Instr := one_target_instruction% 1878
def code_1879 : Instr := one_target_instruction% 1879
def code_1880 : Instr := one_target_instruction% 1880
def code_1881 : Instr := one_target_instruction% 1881
def code_1883 : Instr := one_target_instruction% 1883
def code_1885 : Instr := one_target_instruction% 1885
def code_2178 : Instr := one_target_instruction% 2178
def code_2179 : Instr := one_target_instruction% 2179
def code_2180 : Instr := one_target_instruction% 2180
def code_2181 : Instr := one_target_instruction% 2181
def code_2182 : Instr := one_target_instruction% 2182
def code_2183 : Instr := one_target_instruction% 2183
def code_2184 : Instr := one_target_instruction% 2184
def code_2185 : Instr := one_target_instruction% 2185
def code_2186 : Instr := one_target_instruction% 2186
def code_2187 : Instr := one_target_instruction% 2187
def code_2188 : Instr := one_target_instruction% 2188
def code_2189 : Instr := one_target_instruction% 2189
def code_2190 : Instr := one_target_instruction% 2190
def code_2191 : Instr := one_target_instruction% 2191
def code_2192 : Instr := one_target_instruction% 2192
def code_2193 : Instr := one_target_instruction% 2193
def code_2194 : Instr := one_target_instruction% 2194
def pH0 : Plan := [(1870,code_1870),(1871,code_1871),(1872,code_1872),(1874,code_1874),(1875,code_1875),(1876,code_1876),(1877,code_1877),(1879,code_1879),(1880,code_1880),(1881,code_1881)]
def pH1 : Plan := [(1870,code_1870),(1871,code_1871),(1872,code_1872),(1874,code_1874),(1875,code_1875),(1876,code_1876),(1877,code_1877),(1879,code_1879),(1880,code_1880),(1881,code_1881)]
def pH2 : Plan := [(1870,code_1870),(1871,code_1871),(1872,code_1872),(1874,code_1874),(1875,code_1875),(1876,code_1876),(1877,code_1877),(1879,code_1879),(1880,code_1880),(1881,code_1881)]
def pH3 : Plan := [(1870,code_1870),(1871,code_1871),(1872,code_1872),(1873,code_1873),(1874,code_1874),(1879,code_1879),(1880,code_1880),(1883,code_1883),(1885,code_1885)]
def pH4 : Plan := [(1870,code_1870),(1871,code_1871),(1872,code_1872),(1873,code_1873),(1874,code_1874),(1875,code_1875),(1876,code_1876),(1877,code_1877),(1879,code_1879),(1880,code_1880),(1881,code_1881)]
def pH5 : Plan := [(1870,code_1870),(1871,code_1871),(1872,code_1872),(1873,code_1873),(1874,code_1874),(1875,code_1875),(1876,code_1876),(1877,code_1877),(1879,code_1879),(1880,code_1880),(1881,code_1881)]
def pH6 : Plan := [(1870,code_1870),(1871,code_1871),(1872,code_1872),(1873,code_1873),(1874,code_1874),(1875,code_1875),(1876,code_1876),(1877,code_1877),(1879,code_1879),(1880,code_1880),(1881,code_1881)]
def pH7 : Plan := [(1870,code_1870),(1871,code_1871),(1872,code_1872),(1873,code_1873),(1874,code_1874),(1875,code_1875),(1876,code_1876),(1877,code_1877),(1878,code_1878),(1879,code_1879),(1880,code_1880),(1883,code_1883),(1885,code_1885)]
def pH8 : Plan := [(1870,code_1870),(1871,code_1871),(1872,code_1872),(1873,code_1873),(1874,code_1874),(1875,code_1875),(1876,code_1876),(1877,code_1877),(1878,code_1878),(1879,code_1879),(1880,code_1880),(1881,code_1881)]
def pG0 : Plan := [(2178,code_2178),(2179,code_2179),(2180,code_2180),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2192,code_2192),(2193,code_2193),(2194,code_2194)]
def pG1 : Plan := [(2178,code_2178),(2179,code_2179),(2180,code_2180),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2192,code_2192),(2193,code_2193),(2194,code_2194)]
def pG2 : Plan := [(2178,code_2178),(2179,code_2179),(2180,code_2180),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2192,code_2192),(2193,code_2193),(2194,code_2194)]
def pG3 : Plan := [(2178,code_2178),(2179,code_2179),(2180,code_2180),(2181,code_2181),(2182,code_2182),(2183,code_2183),(2184,code_2184),(2185,code_2185),(2192,code_2192),(2193,code_2193),(2194,code_2194)]
def pG4 : Plan := [(2178,code_2178),(2179,code_2179),(2180,code_2180),(2181,code_2181),(2182,code_2182),(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2192,code_2192),(2193,code_2193),(2194,code_2194)]
def pG5 : Plan := [(2178,code_2178),(2179,code_2179),(2180,code_2180),(2181,code_2181),(2182,code_2182),(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2192,code_2192),(2193,code_2193),(2194,code_2194)]
def pG6 : Plan := [(2178,code_2178),(2179,code_2179),(2180,code_2180),(2181,code_2181),(2182,code_2182),(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2192,code_2192),(2193,code_2193),(2194,code_2194)]
def pG7 : Plan := [(2178,code_2178),(2179,code_2179),(2180,code_2180),(2181,code_2181),(2182,code_2182),(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)]
def pG8 : Plan := [(2178,code_2178),(2179,code_2179),(2180,code_2180),(2181,code_2181),(2182,code_2182),(2183,code_2183),(2184,code_2184),(2186,code_2186),(2187,code_2187),(2188,code_2188),(2189,code_2189),(2190,code_2190),(2191,code_2191),(2192,code_2192),(2193,code_2193),(2194,code_2194)]

def valid (p : Plan) : Bool := p.all (fun item => decide (item.1 < 4359 ∧ SShape.Certificate.target item.1 = item.2))
theorem valid_H0 : valid pH0 = true := by decide +kernel
theorem valid_H1 : valid pH1 = true := by decide +kernel
theorem valid_H2 : valid pH2 = true := by decide +kernel
theorem valid_H3 : valid pH3 = true := by decide +kernel
theorem valid_H4 : valid pH4 = true := by decide +kernel
theorem valid_H5 : valid pH5 = true := by decide +kernel
theorem valid_H6 : valid pH6 = true := by decide +kernel
theorem valid_H7 : valid pH7 = true := by decide +kernel
theorem valid_H8 : valid pH8 = true := by decide +kernel
theorem valid_G0 : valid pG0 = true := by decide +kernel
theorem valid_G1 : valid pG1 = true := by decide +kernel
theorem valid_G2 : valid pG2 = true := by decide +kernel
theorem valid_G3 : valid pG3 = true := by decide +kernel
theorem valid_G4 : valid pG4 = true := by decide +kernel
theorem valid_G5 : valid pG5 = true := by decide +kernel
theorem valid_G6 : valid pG6 = true := by decide +kernel
theorem valid_G7 : valid pG7 = true := by decide +kernel
theorem valid_G8 : valid pG8 = true := by decide +kernel

end SDscan.Split.HelperIdent.Alpha
