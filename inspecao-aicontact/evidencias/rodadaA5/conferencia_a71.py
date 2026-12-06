# A5 (A71): conferência final — índice x relatórios A1–A4.
# Varredura mecânica: numeração, duplicatas, correções, totais,
# e verificações por amostragem no IL.
import re

BASE = "/home/hatch/workspace/icontact"
idx = open(f"{BASE}/INDICE_ITENS_AICONTACT.md").read()

# 1) Itens no índice
idx_items = re.findall(r"\| A(\d+) \|", idx)
nums = sorted(int(x) for x in set(idx_items))
print(f"índice: {len(idx_items)} linhas, {len(nums)} únicos, faixa {nums[0]}–{nums[-1]}")
print("faltando (1–69):", [n for n in range(1, 70) if n not in nums])
print("duplicados:", [n for n in set(idx_items) if idx_items.count(n) > 1])

# 2) Cabeçalhos dos relatórios
for r in ["A1", "A2", "A3", "A4"]:
    txt = open(f"{BASE}/INSPECAO_AICONTACT_RODADA_{r}.md").read()
    heads = re.findall(r"^### (A\d+(?:–A\d+)?) ", txt, re.M)
    print(r, "headers:", heads)

# 3) A49/A50/A51 no corpo da A2 (sem cabeçalho próprio)
a2 = open(f"{BASE}/INSPECAO_AICONTACT_RODADA_A2.md").read()
for n in ["A49", "A50", "A51"]:
    print(f"A2 menciona {n}: {a2.count(n)}x")

# 4) Correções no índice
for i in range(1, 11):
    print(f"C-A{i} no índice:", f"C-A{i}" in idx)

# 5) Totais (contagem por rodada)
# A1: 30 resolvidos (A1–A30); A2: +26 (A31–A56) = 56; A3: +7 (A57–A63) = 63; A4: +6 (A64–A69) = 69
print("totais: A1=30, A2=30+26=56, A3=56+7=63, A4=63+6=69")

# 6) Verificações por amostragem no IL
il = open(f"{BASE}/rodadaA2/Assembly-CSharp.il").read()
print("57.29578 no IL:", il.count("57.29578"), "x (A42)")
print("threshold ldfld:", len(re.findall(r"ldfld.*::threshold", il)), "(A48: 0 = morto)")
print("straightFaceBuffer ldfld:", len(re.findall(r"ldfld.*::straightFaceBuffer", il)), "(A48: 0 = morto)")
print("DefaultExecutionOrder no IL:", il.count("DefaultExecutionOrder"), "(A70: 0)")
print("RuntimeInitializeOnLoadMethod no IL:", il.count("RuntimeInitializeOnLoadMethod"), "(A70: 0)")
for k in ["LENS_NUMBER", "IRIS_COLOR_BRIGHTNESS", "SCLERA_COLOR_BRIGHTNESS",
          "PUPIL_COLOR_BRIGHTNESS", "TRIAL_STARTING_DATE", "SUBSCRIPTION_ID",
          "TERMS_AND_CONDITIONS_STATUS", "CREDENTIALS"]:
    print(f"  {k}: {il.count(chr(34)+k+chr(34))}x (A68: esperado 2)")
print("A32 soma:", 1212479 + 2539984 + 222634, "(esperado 3975097)")
