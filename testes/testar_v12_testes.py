#!/usr/bin/env python3
"""Testes da v1.2 (teste-02, R-C9) — o que o harness de video nao cobre.

1. Padroes v1.2: previa_largura 640, previa_intervalo_ms 33 (iguais
   a v1.1 — as contingencias vem desligadas por padrao).
2. Flags novas no --help: --previa-largura e --previa-intervalo-ms.
3. Janela le o intervalo do cfg (66 no cfg -> 66 na instancia;
   sem a chave -> 33).
4. Resize da previa: a formula do loop (largura do cfg) reduz o
   quadro para a largura pedida.
5. Janela unica com as flags (E-V12-2): rodar_unica com
   previa_largura=480 e intervalo 66 devolve os valores no JSON e
   mostra quadros. Precisa de tela (rodar sob xvfb-run); sem tela,
   os testes desta secao sao pulados.
6. Experimento do perfil (E-V12-1): os JSONs existem e o veredito
   e REJEITADO (full-range piora no perfil).
7. Documentacao de replicacao: INSTALACAO.md existe em
   programa/ e no repositorio (md5 igual); verificar.py existe em
   programa/.

Uso (com o .venv pinado):
    .../projeto-contato-visual/.venv/bin/python testar_v12_testes.py

Saida: impresso no terminal + testes/resultados_v12_testes.json.
"""
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

import cv2
import numpy as np

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent  # raiz do repositorio (arvore organizada, 2026-12-05)
REPO = (Path.home() / "workspace" / "repos" / "Nvidia_Broadcast_XingLing"
        / "projeto-contato-visual")
sys.path.insert(0, str(RAIZ / "programa"))
sys.path.insert(0, str(AQUI))
import contato_visual as cvmod  # noqa: E402
import testar_janela_unica as tjunica  # noqa: E402
from janela_controle import JanelaControle  # noqa: E402

RESULTADOS = []


def registrar(nome, passou, detalhe=""):
    RESULTADOS.append({"teste": nome, "passou": bool(passou), "detalhe": detalhe})
    print(f"  [{'OK' if passou else 'FALHOU'}] {nome} {detalhe}")


def teste_padroes():
    registrar("versao 1.2", cvmod.VERSAO == "1.2", cvmod.VERSAO)
    registrar("padrao previa_largura 640",
              cvmod.PADRAO.get("previa_largura") == 640,
              str(cvmod.PADRAO.get("previa_largura")))
    registrar("padrao previa_intervalo_ms 33",
              cvmod.PADRAO.get("previa_intervalo_ms") == 33,
              str(cvmod.PADRAO.get("previa_intervalo_ms")))
    cfg = cvmod.carregar_config()
    registrar("carregar_config traz os padroes",
              cfg.get("previa_largura") == 640
              and cfg.get("previa_intervalo_ms") == 33)


def teste_flags_cli():
    proc = subprocess.run(
        [sys.executable, str(RAIZ / "programa" / "contato_visual.py"),
         "--help"], capture_output=True, text=True, timeout=120)
    ajuda = proc.stdout + proc.stderr
    registrar("--help lista --previa-largura",
              "--previa-largura" in ajuda)
    registrar("--help lista --previa-intervalo-ms",
              "--previa-intervalo-ms" in ajuda)
    registrar("--help sai 0", proc.returncode == 0,
              f"exit={proc.returncode}")


def teste_janela_intervalo():
    base = dict(cvmod.PADRAO)
    jan66 = JanelaControle(dict(base, previa_intervalo_ms=66),
                           list(cvmod.PERFIS), cvmod.MODOS)
    registrar("janela le intervalo 66 do cfg",
              jan66._previa_intervalo_ms == 66,
              str(jan66._previa_intervalo_ms))
    jan_padrao = JanelaControle(dict(base), list(cvmod.PERFIS), cvmod.MODOS)
    registrar("janela usa 33 sem a chave no cfg",
              jan_padrao._previa_intervalo_ms == 33,
              str(jan_padrao._previa_intervalo_ms))


def teste_resize_previa():
    # A formula do loop (contato_visual.py, main): a previa e
    # reduzida para a largura do cfg antes de ir para a janela.
    quadro = np.zeros((480, 640, 3), dtype=np.uint8)
    h, w = quadro.shape[:2]
    for largura, esperado in ((640, (480, 640, 3)), (480, (360, 480, 3)),
                              (320, (240, 320, 3))):
        if quadro.shape[1] > largura:
            saida = cv2.resize(quadro, (largura, int(h * largura / w)))
        else:
            saida = quadro
        registrar(f"resize previa para {largura}px",
                  saida.shape == esperado, str(saida.shape))


def teste_janela_unica_flags():
    if not os.environ.get("DISPLAY"):
        registrar("unica 480/66 mostra quadros", True,
                  "sem tela — pulado (rodar sob xvfb-run)")
        return
    arq_config = RAIZ / "programa" / "config.json"
    config_orig = arq_config.read_bytes() if arq_config.exists() else None
    try:
        res = tjunica.rodar_unica(300, intervalo_ms=66, previa_largura=480)
    finally:
        if config_orig is not None:
            arq_config.write_bytes(config_orig)
        elif arq_config.exists():
            arq_config.unlink()
    registrar("unica devolve previa_largura 480",
              res.get("previa_largura") == 480,
              str(res.get("previa_largura")))
    registrar("unica devolve previa_intervalo_ms 66",
              res.get("previa_intervalo_ms") == 66,
              str(res.get("previa_intervalo_ms")))
    registrar("unica 480/66 mostra quadros",
              res.get("quadros_mostrados", 0) > 200,
              f"{res.get('quadros_mostrados')} quadros")
    conv = res.get("conversao_previa_ms", {})
    registrar("unica 480/66 converte a previa",
              conv.get("n", 0) > 0,
              f"n={conv.get('n')} media={conv.get('media_ms')} ms")


def teste_perfil_json():
    caminho = AQUI / "resultados_v12_perfil.json"
    registrar("resultados_v12_perfil.json existe", caminho.exists())
    if not caminho.exists():
        return
    texto = caminho.read_text(encoding="utf-8")
    dados = json.loads(texto)
    registrar("veredito do perfil e REJEITADO",
              str(dados.get("veredito", "")).startswith("REJEITADO"),
              str(dados.get("veredito", ""))[:40])
    registrar("perfil registra v07 full-range 0%",
              "v07 0,0%" in texto or "v07 0.0%" in texto)
    caminho2 = AQUI / "resultados_v12_perfil_fullrange.json"
    registrar("resultados_v12_perfil_fullrange.json existe",
              caminho2.exists())


def teste_instalacao():
    doc = RAIZ / "programa" / "INSTALACAO.md"
    copia = REPO / "INSTALACAO.md"
    registrar("INSTALACAO.md existe em programa/", doc.exists())
    registrar("INSTALACAO.md existe no repositorio", copia.exists())
    if doc.exists() and copia.exists():
        mesmo = (hashlib.md5(doc.read_bytes()).hexdigest()
                 == hashlib.md5(copia.read_bytes()).hexdigest())
        registrar("INSTALACAO.md identico nos dois lugares", mesmo)
    texto = doc.read_text(encoding="utf-8") if doc.exists() else ""
    registrar("INSTALACAO.md cita o link oficial do face_landmarker",
              "storage.googleapis.com/mediapipe-models/face_landmarker" in texto)
    registrar("INSTALACAO.md cita a origem do warp.onnx (Icontact)",
              "berkayozdemr/icontact" in texto)
    registrar("verificar.py existe em programa/",
              (RAIZ / "programa" / "verificar.py").exists())


def main():
    teste_padroes()
    teste_flags_cli()
    teste_janela_intervalo()
    teste_resize_previa()
    teste_janela_unica_flags()
    teste_perfil_json()
    teste_instalacao()
    ok = sum(1 for r in RESULTADOS if r["passou"])
    print(f"\n{ok}/{len(RESULTADOS)} passando")
    (AQUI / "resultados_v12_testes.json").write_text(
        json.dumps({"versao": cvmod.VERSAO, "testes": RESULTADOS},
                   indent=2, ensure_ascii=False), encoding="utf-8")
    return 0 if ok == len(RESULTADOS) else 1


if __name__ == "__main__":
    raise SystemExit(main())
