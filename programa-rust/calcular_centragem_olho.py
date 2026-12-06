#!/usr/bin/env python3
"""FASE 3 — M1, tarefas 4 e 5: calculo OFFLINE sobre os dumps Python da Fase 1.

Entrada (SOMENTE LEITURA): teste-03/poc/resultados/landmarks_*_python.bin
Formato: [quadro][478][x, y, z] float32 little-endian, em PIXELS do video
nativo (960x540; v07 540x960); quadro nao detectado = NaN. Detector novo
por video, sem reuso (mesmo metodo do lado Rust da Fase 1).

Tarefa 4 — centragem da iris, nos mesmos quadros, por olho:
  - terco: 8 (cima) / 9 (meio) / 11 (baixo) pela altura da iris (p[468]/p[473]).
  - rolagem: graus(atan2(p[4].x - p[168].x, p[4].y - p[168].y)) (A34/A42).
  - CONTRATO (Rust, contato.rs:deslocamento_centrado, deslocamento_centrado
    = true): |rolagem| < 10 -> (0, 0); senao dx = 3 - rolagem*0.25,
    dy = -(terco - 3)*0.25.
  - PYTHON v1.2 CENTRADO (deslocamento_centrado = True): |rolagem| < 10 ->
    (0, 0); senao dx = -rolagem*0.25, dy = -(terco - 9)*0.25.
  - PYTHON v1.2 CRU (False, o padrao real): dx = -rolagem*0.25,
    dy = -terco*0.25 (mesma regra de cabeca reta).
  Reporta |contrato - python_centrado| (vetor, dx, dy) media/max por video,
  e a fracao de quadros em que a regra de cabeca reta zera os dois.

Tarefa 5 — olho aberto 2D vs 3D, replica EXATA de testar_v10.py (E-V10-1):
  - V_4 dele (A43): angulo entre (p[cima] - p[b]) e o "para cima" (0,-1),
    menos 80; cima = 159 (esq) / 386 (dir), b = 133 (esq) / 263 (dir).
    Fecha > 90 (V_4 > 10), reabre < 85 (V_4 <= 5); aqui, como na v1.0,
    classificacao por quadro sem memoria: fechado = V_4 > 10.
  - V_4 3D: mesma conta com z. V_4 relativo: "para cima" perpendicular
    ao eixo do olho (variante E-V10-1b).
  - NOSSA razao: abertura() = |p[cima]-p[b]| / |p[a]-p[b]|; abre >= 0,18,
    fecha <= 0,10; fechado = razao <= 0,10.
  - Fechado = qualquer um dos dois olhos. Concordancia por quadro.
Saida: medicao_fase3/resultados_calculo.json (+ tabela no stdout).
"""
import json
import math
import os
import struct

import numpy as np

BASE = os.path.expanduser("~/workspace/prototipo-teste/teste-03")
DUMPS = os.path.join(BASE, "poc/resultados")
SAIDA = os.path.expanduser(
    "~/workspace/prototipo-teste/teste-03/contato-visual/medicao_fase3"
)
N = 478
OLHOS = ((33, 133, 468, 159, 145), (362, 263, 473, 386, 374))
VIDEOS = {
    "v01_videoconferencia": (960, 540, 500),
    "v02_olhando_tela": (960, 540, 396),
    "v03_fone_tela": (960, 540, 488),
    "v04_telefone_tela": (960, 540, 277),
    "v05_oculos_tela": (960, 540, 500),
    "v06_oculos_luz_fraca": (960, 540, 495),
    "v07_lado_oculos": (540, 960, 500),
}
FATOR = 0.25


def carregar(video):
    caminho = os.path.join(DUMPS, f"landmarks_{video}_python.bin")
    dados = open(caminho, "rb").read()
    vals = np.frombuffer(dados, dtype="<f4").reshape(-1, N, 3).astype(np.float64)
    return vals


def rolagem_cabeca(p):
    dx = float(p[4, 0] - p[168, 0])
    dy = float(p[4, 1] - p[168, 1])
    if abs(dx) < 1e-6 and abs(dy) < 1e-6:
        return 0.0
    return float(math.degrees(math.atan2(dx, dy)))


def terco(y_iris, altura):
    if y_iris < altura / 3.0:
        return 8.0
    if y_iris < 2.0 * altura / 3.0:
        return 9.0
    return 11.0


def v4_olho_aberto(p, olho):
    _, _, _, cima, _ = olho
    b = olho[1]
    v2 = p[cima, :2] - p[b, :2]
    n2 = float(np.linalg.norm(v2)) or 1.0
    cos2 = float(np.clip((-v2[1]) / n2, -1.0, 1.0))
    theta2 = math.degrees(math.acos(cos2))
    v3 = p[cima] - p[b]
    n3 = float(np.linalg.norm(v3)) or 1.0
    cos3 = float(np.clip((-v3[1]) / n3, -1.0, 1.0))
    theta3 = math.degrees(math.acos(cos3))
    return theta2 - 80.0, theta3 - 80.0


def v4_relativo(p, olho):
    _, _, _, cima, _ = olho
    a, b = olho[0], olho[1]
    eixo = p[b, :2] - p[a, :2]
    comp = float(np.linalg.norm(eixo)) or 1.0
    ao_longo = eixo / comp
    para_cima = np.array([ao_longo[1], -ao_longo[0]])
    v = p[cima, :2] - p[b, :2]
    n = float(np.linalg.norm(v)) or 1.0
    coseno = float(np.clip(float(v @ para_cima) / n, -1.0, 1.0))
    return math.degrees(math.acos(coseno)) - 80.0


def abertura(p, olho):
    a, b, _, cima, _ = olho
    return float(np.linalg.norm(p[cima, :2] - p[b, :2])
                 / (np.linalg.norm(p[a, :2] - p[b, :2]) + 1e-6))


def analisar(video, largura, altura, n_quadros):
    pts = carregar(video)
    assert pts.shape[0] == n_quadros, (video, pts.shape)
    detectado = ~np.isnan(pts[:, 0, 0])
    n_det = int(detectado.sum())
    # --- tarefa 4: centragem ---
    d_vetor, d_dx, d_dy, d_cru = [], [], [], []
    gated = 0
    # --- tarefa 5: olho aberto ---
    v4e, v4d, v4_3d_e, v4r_e, v4r_d, raz_e, raz_d = [], [], [], [], [], [], []
    fechado_dele = fechado_nosso = fechado_rel = concorda = 0
    v4_piscadas, v4r_piscadas = [], []
    for p in pts[detectado]:
        rol = rolagem_cabeca(p)
        reta = abs(rol) < 10.0
        if reta:
            gated += 1
        for olho in OLHOS:
            _, _, i, _, _ = olho
            t = terco(float(p[i, 1]), altura)
            if reta:
                c = (0.0, 0.0)
                pc = (0.0, 0.0)
                pr = (0.0, 0.0)
            else:
                c = (3.0 - rol * FATOR, -(t - 3.0) * FATOR)
                pc = (-rol * FATOR, -(t - 9.0) * FATOR)
                pr = (-rol * FATOR, -t * FATOR)
            d_dx.append(abs(c[0] - pc[0]))
            d_dy.append(abs(c[1] - pc[1]))
            d_vetor.append(math.hypot(c[0] - pc[0], c[1] - pc[1]))
            d_cru.append(math.hypot(c[0] - pr[0], c[1] - pr[1]))
        ve2, ve3 = v4_olho_aberto(p, OLHOS[0])
        vd2, _ = v4_olho_aberto(p, OLHOS[1])
        vre = v4_relativo(p, OLHOS[0])
        vrd = v4_relativo(p, OLHOS[1])
        re = abertura(p, OLHOS[0])
        rd = abertura(p, OLHOS[1])
        v4e.append(ve2); v4d.append(vd2); v4_3d_e.append(ve3)
        v4r_e.append(vre); v4r_d.append(vrd)
        raz_e.append(re); raz_d.append(rd)
        fd = (ve2 > 10.0) or (vd2 > 10.0)
        fn = (re <= 0.10) or (rd <= 0.10)
        fr = (vre > 10.0) or (vrd > 10.0)
        if fd:
            fechado_dele += 1
        if fn:
            fechado_nosso += 1
            v4_piscadas.append(max(ve2, vd2))
            v4r_piscadas.append(max(vre, vrd))
        if fr:
            fechado_rel += 1
        if fd == fn:
            concorda += 1
    nq = max(n_det, 1)
    return {
        "video": video,
        "quadros": n_quadros,
        "detectados": n_det,
        "deteccao_pct": round(100.0 * n_det / n_quadros, 1),
        "centragem": {
            "quadros_cabeca_reta_pct": round(100.0 * gated / nq, 1),
            "delta_contrato_vs_python_centrado_px": {
                "vetor_media": round(float(np.mean(d_vetor)), 3),
                "vetor_max": round(float(np.max(d_vetor)), 3),
                "dx_media": round(float(np.mean(d_dx)), 3),
                "dx_max": round(float(np.max(d_dx)), 3),
                "dy_media": round(float(np.mean(d_dy)), 3),
                "dy_max": round(float(np.max(d_dy)), 3),
            },
            "delta_contrato_vs_python_cru_px_media": round(float(np.mean(d_cru)), 3),
            "delta_contrato_vs_python_cru_px_max": round(float(np.max(d_cru)), 3),
        },
        "olho_aberto": {
            "v4_esq_media": round(float(np.mean(v4e)), 1),
            "v4_dir_media": round(float(np.mean(v4d)), 1),
            "v4_esq_min": round(float(np.min(v4e)), 1),
            "v4_esq_max": round(float(np.max(v4e)), 1),
            "v4_3d_esq_media": round(float(np.mean(v4_3d_e)), 1),
            "v4_rel_esq_media": round(float(np.mean(v4r_e)), 1),
            "v4_rel_esq_max": round(float(np.max(v4r_e)), 1),
            "razao_esq_media": round(float(np.mean(raz_e)), 3),
            "razao_dir_media": round(float(np.mean(raz_d)), 3),
            "fechado_nosso_pct": round(100.0 * fechado_nosso / nq, 1),
            "fechado_dele_pct": round(100.0 * fechado_dele / nq, 1),
            "fechado_dele_relativo_pct": round(100.0 * fechado_rel / nq, 1),
            "v4_nas_piscadas_media": round(float(np.mean(v4_piscadas)), 1)
            if v4_piscadas else None,
            "v4_rel_nas_piscadas_media": round(float(np.mean(v4r_piscadas)), 1)
            if v4r_piscadas else None,
            "concordancia_pct": round(100.0 * concorda / nq, 1),
            "discordancia_pct": round(100.0 * (n_det - concorda) / nq, 1),
        },
    }


def main():
    os.makedirs(SAIDA, exist_ok=True)
    out = []
    for video, (larg, alt, nq) in VIDEOS.items():
        r = analisar(video, larg, alt, nq)
        out.append(r)
        c = r["centragem"]["delta_contrato_vs_python_centrado_px"]
        o = r["olho_aberto"]
        print(f"{video}: det {r['deteccao_pct']}% "
              f"| centr dVetor media {c['vetor_media']} px max {c['vetor_max']} px "
              f"(dx {c['dx_media']}/{c['dx_max']}, dy {c['dy_media']}/{c['dy_max']}) "
              f"cabeca_reta {r['centragem']['quadros_cabeca_reta_pct']}% "
              f"| V4 esq {o['v4_esq_media']} ({o['v4_esq_min']}..{o['v4_esq_max']}) "
              f"razao {o['razao_esq_media']} fechado nosso {o['fechado_nosso_pct']}% "
              f"dele {o['fechado_dele_pct']}% dele_rel {o['fechado_dele_relativo_pct']}% "
              f"concorda {o['concordancia_pct']}%", flush=True)
    with open(os.path.join(SAIDA, "resultados_calculo.json"), "w") as f:
        json.dump(out, f, indent=1, ensure_ascii=False)
    print("OK -> medicao_fase3/resultados_calculo.json")
    return 0


if __name__ == "__main__":
    main()
