#!/usr/bin/env python3
"""Compara Rust vs Python e dá o veredito PASSA/FALHA da Fase 1.

Lê, em <dir> (padrão: poc/resultados/):
  - resultados_fase1.json (do binário Rust: detecção %, ms/quadro, pico de memória)
  - landmarks_<video>.bin        (Rust: f32 LE [quadro][478][x,y,z] px)
  - landmarks_<video>_python.bin (Python: mesmo layout, ver dump_landmarks_python.py)

Limites decididos (delegação do Silvio, 2026-12-05 ~16:42; precedente v0.9):
  (1) 478 pontos por rosto; diferença média ≤ 2 px e máxima ≤ 8 px
  (2) detecção igual à do Python em cada vídeo (diferença ≤ 2 pp)
  (3) ms/quadro não pior que o Python (loop sem janela 7,8–14,0 ms)
  (4) pico de memória ≤ 1 GB, rodando sem travar neste servidor

A diferença é calculada só nos quadros em que AMBOS detectaram (x e y, em
px; z não entra — o Python usa z*w e o Rust também, mas o critério da v0.9
é sobre x/y na tela). Quadros em que só um lado detectou contam na
detecção % e são listados como divergência de detecção.

Uso: python3 comparar.py [--dir DIR] [--saida ARQ]
Saída: tabela no terminal + veredito JSON (PASSA ou FALHA, com o motivo).
Só stdlib — não precisa de numpy nem do venv.
"""

import argparse
import json
import math
import os
import struct
import sys

VIDEOS = [
    "v01_videoconferencia.mp4",
    "v02_olhando_tela.mp4",
    "v03_fone_tela.mp4",
    "v04_telefone_tela.mp4",
    "v05_oculos_tela.mp4",
    "v06_oculos_luz_fraca.mp4",
    "v07_lado_oculos.mp4",
]
N = 478
LIM_DIF_MEDIA = 2.0
LIM_DIF_MAX = 8.0
LIM_DET_PP = 2.0
LIM_MS = (7.8, 14.0)
LIM_MEM_MB = 1024.0


def ler_bin(caminho):
    with open(caminho, "rb") as f:
        dados = f.read()
    n_floats = len(dados) // 4
    vals = struct.unpack(f"<{n_floats}f", dados[: n_floats * 4])
    n_quadros = n_floats // (N * 3)
    return vals, n_quadros


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dir", default="/home/hatch/workspace/prototipo-teste/teste-03/poc/resultados")
    ap.add_argument("--saida", default="/home/hatch/workspace/prototipo-teste/teste-03/poc/resultados/veredito_fase1.json")
    args = ap.parse_args()

    with open(os.path.join(args.dir, "resultados_fase1.json")) as f:
        rust = json.load(f)

    veredito = {"limites": {
        "dif_media_px_max": LIM_DIF_MEDIA,
        "dif_max_px_max": LIM_DIF_MAX,
        "deteccao_pp_max": LIM_DET_PP,
        "ms_quadro_python": list(LIM_MS),
        "pico_memoria_mb_max": LIM_MEM_MB,
    }, "videos": {}, "falhas": []}

    print(f"{'video':28} {'det_R%':>7} {'det_P%':>7} {'dif_pp':>6} | {'dif_media_px':>12} {'dif_max_px':>10} {'quadros_both':>11} | {'ms_media':>8} {'ms_p90':>7}")
    for v in rust["videos"]:
        nome = v["video"]
        base = nome[:-4]
        vals_r, n_r = ler_bin(os.path.join(args.dir, f"landmarks_{base}.bin"))
        py_path = os.path.join(args.dir, f"landmarks_{base}_python.bin")
        if not os.path.exists(py_path):
            print(f"{nome}: FALTA o dump Python ({py_path}) — rode dump_landmarks_python.py")
            veredito["falhas"].append(f"{nome}: sem dump Python para comparar landmarks")
            continue
        vals_p, n_p = ler_bin(py_path)
        n = min(n_r, n_p)
        difs_medias = []  # média por quadro (sobre os 478 pontos, x/y)
        dif_max = 0.0
        both = 0
        det_p = 0  # quadros em que o DUMP Python detectou (mesmo método do Rust)
        for q in range(n):
            i0 = q * N * 3
            r_nan = math.isnan(vals_r[i0])
            p_nan = math.isnan(vals_p[i0])
            if not p_nan:
                det_p += 1
            if r_nan or p_nan:
                continue
            both += 1
            soma = 0.0
            for k in range(N):
                dx = vals_r[i0 + k * 3] - vals_p[i0 + k * 3]
                dy = vals_r[i0 + k * 3 + 1] - vals_p[i0 + k * 3 + 1]
                d = math.hypot(dx, dy)
                soma += d
                if d > dif_max:
                    dif_max = d
            difs_medias.append(soma / N)
        dif_media = sum(difs_medias) / len(difs_medias) if difs_medias else float("nan")
        # Detecção do Python medida NO DUMP (mesmo método do Rust), não na
        # referência v12 embutida no JSON do Rust (harness antigo: detector
        # único entre vídeos + pular=1 — outro método, outros números).
        det_p_pct = 100.0 * det_p / n if n else 0.0
        dif_pp = abs(v["deteccao_pct"] - det_p_pct)
        print(f"{nome:28} {v['deteccao_pct']:7.1f} {det_p_pct:7.1f} {dif_pp:6.1f} | "
              f"{dif_media:12.3f} {dif_max:10.3f} {both:11d} | {v['ms_media']:8.2f} {v['ms_p90']:7.2f}")
        veredito["videos"][nome] = {
            "deteccao_rust_pct": round(v["deteccao_pct"], 2),
            "deteccao_python_pct": round(det_p_pct, 2),
            "deteccao_dif_pp": round(dif_pp, 2),
            "dif_media_px": round(dif_media, 3) if dif_media == dif_media else None,
            "dif_max_px": round(dif_max, 3),
            "quadros_ambos_detectaram": both,
            "landmarks": v["landmarks"],
            "ms_media": v["ms_media"],
            "ms_p90": v["ms_p90"],
        }
        if v["landmarks"] != N and v["detectados"] > 0:
            veredito["falhas"].append(f"{nome}: landmarks={v['landmarks']} (esperado {N})")
        if dif_media == dif_media and dif_media > LIM_DIF_MEDIA:
            veredito["falhas"].append(f"{nome}: dif média {dif_media:.2f} px > {LIM_DIF_MEDIA} px")
        if dif_max > LIM_DIF_MAX:
            veredito["falhas"].append(f"{nome}: dif máxima {dif_max:.2f} px > {LIM_DIF_MAX} px")
        if dif_pp > LIM_DET_PP:
            veredito["falhas"].append(f"{nome}: detecção difere {dif_pp:.1f} pp > {LIM_DET_PP} pp")
        if v["ms_media"] > LIM_MS[1]:
            veredito["falhas"].append(f"{nome}: ms/quadro médio {v['ms_media']:.2f} > {LIM_MS[1]} ms do Python")
        if v["ms_p90"] > LIM_MS[1]:
            veredito["falhas"].append(f"{nome}: ms/quadro p90 {v['ms_p90']:.2f} > {LIM_MS[1]} ms do Python")

    pico = rust.get("pico_memoria_mb", 0.0)
    print(f"\nPico de memória (VmHWM): {pico:.1f} MB (limite {LIM_MEM_MB:.0f} MB)")
    if pico > LIM_MEM_MB:
        veredito["falhas"].append(f"pico de memória {pico:.1f} MB > {LIM_MEM_MB:.0f} MB")
    veredito["pico_memoria_mb"] = round(pico, 1)

    if rust.get("warp") and isinstance(rust["warp"], dict) and "erro" in rust["warp"]:
        veredito["falhas"].append(f"warp (ort): {rust['warp']['erro']}")

    veredito["resultado"] = "FALHA" if veredito["falhas"] else "PASSA"
    print(f"\nVEREDITO FASE 1: {veredito['resultado']}")
    for f in veredito["falhas"]:
        print(f"  - {f}")
    with open(args.saida, "w") as f:
        json.dump(veredito, f, indent=2)
    print(f"Veredito escrito em {args.saida}")
    sys.exit(0 if veredito["resultado"] == "PASSA" else 1)


if __name__ == "__main__":
    main()
