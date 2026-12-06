#!/usr/bin/env python3
"""FASE 3 — M1: mede o binario (SNAPSHOT, nunca o target/) nos 7 videos x 3 modos.

Metodo (igual a CMP Fase 2, medir_debito.py): o modo arquivo faz loop
infinito; conta as passagens completas pelo video observando os processos
ffmpeg filhos (cada passagem = 1 ffmpeg novo). Mata externamente apos
duracao fixa e regista o codigo de saida. Sem tocar no codigo.

Uso: medir_7_videos_3_modos.py [duracao_s]  (padrao 60)
Saida: medicao_fase3/resumo_medicao.json + medicao_fase3/<video>_<modo>.log
"""
import hashlib
import json
import os
import subprocess
import sys
import time

BASE = os.path.expanduser("~/workspace/prototipo-teste/teste-03/contato-visual")
BIN = os.path.join(BASE, "snapshot_fase3", "contato_visual")
SAIDA = os.path.join(BASE, "medicao_fase3")
VIDEOS = "/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos"
ENV = dict(
    os.environ,
    ORT_DYLIB_PATH=os.path.expanduser(
        "~/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0"
    ),
)
QUADROS = {
    "v01_videoconferencia": 500,
    "v02_olhando_tela": 396,
    "v03_fone_tela": 488,
    "v04_telefone_tela": 277,
    "v05_oculos_tela": 500,
    "v06_oculos_luz_fraca": 495,
    "v07_lado_oculos": 500,
}
MODOS = ["warp", "geometrico", "overlay"]


def md5(caminho):
    h = hashlib.md5()
    with open(caminho, "rb") as f:
        for bloco in iter(lambda: f.read(1 << 20), b""):
            h.update(bloco)
    return h.hexdigest()


def filhos_ffmpeg(pid_pai):
    try:
        out = subprocess.run(
            ["ps", "--ppid", str(pid_pai), "-o", "pid=,comm="],
            capture_output=True, text=True, timeout=5,
        ).stdout
    except Exception:
        return []
    return [l.split()[0] for l in out.splitlines() if "ffmpeg" in l]


def pico_rss_kb(pid):
    try:
        with open(f"/proc/{pid}/status") as f:
            for line in f:
                if line.startswith("VmHWM:"):
                    return int(line.split()[1])
    except Exception:
        return 0
    return 0


def ram_disponivel_mb():
    try:
        with open("/proc/meminfo") as f:
            for line in f:
                if line.startswith("MemAvailable:"):
                    return int(line.split()[1]) // 1024
    except Exception:
        return -1
    return -1


def p90(vals):
    if not vals:
        return None
    s = sorted(vals)
    i = min(len(s) - 1, max(0, int(0.9 * len(s))))
    return s[i]


def medir(video, modo, dur):
    caminho = os.path.join(VIDEOS, video + ".mp4")
    log_path = os.path.join(SAIDA, f"{video}_{modo}.log")
    n_quadros = QUADROS[video]
    ram_antes = ram_disponivel_mb()
    t0 = time.time()
    with open(log_path, "w") as logf:
        p = subprocess.Popen(
            [BIN, "--video", caminho, "--modo", modo],
            stdout=logf, stderr=subprocess.STDOUT, text=True,
            env=ENV, cwd=SAIDA,
        )
        vistos = {}
        pico = 0
        saiu_sozinho = None
        while time.time() - t0 < dur:
            agora = time.time() - t0
            for pid in filhos_ffmpeg(p.pid):
                if pid not in vistos:
                    vistos[pid] = agora
            pico = max(pico, pico_rss_kb(p.pid))
            if p.poll() is not None:
                saiu_sozinho = p.returncode
                break
            time.sleep(0.5)
        if saiu_sozinho is None:
            p.kill()
        try:
            p.wait(timeout=10)
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait()
    with open(log_path, encoding="utf-8", errors="replace") as f:
        texto = f.read()
    linhas = texto.splitlines()
    tempos = sorted(vistos.values())
    intervalos = [b - a for a, b in zip(tempos, tempos[1:])]
    cheios = intervalos[1:] if len(intervalos) >= 2 else []
    ms_por_passagem = [1000 * x / n_quadros for x in cheios]
    res = {
        "video": video,
        "modo": modo,
        "quadros": n_quadros,
        "duracao_s": round(time.time() - t0, 1),
        "ram_antes_mb": ram_antes,
        "passes_observados": len(tempos),
        "tempos_passagem_s": [round(t, 1) for t in tempos],
        "intervalos_cheios_s": [round(x, 2) for x in cheios],
        "ms_por_quadro_medio": round(sum(ms_por_passagem) / len(ms_por_passagem), 1)
        if ms_por_passagem else None,
        "ms_por_quadro_por_passagem": [round(x, 1) for x in ms_por_passagem],
        "p90_passagens_ms": round(p90(ms_por_passagem), 1)
        if ms_por_passagem else None,
        "debito_qps": round(n_quadros / (sum(cheios) / len(cheios)), 1)
        if cheios else None,
        "pico_rss_mib": round(pico / 1024, 1),
        "codigo_saida": p.returncode,
        "saiu_sozinho": saiu_sozinho,
        "banner": [l for l in linhas[:12]],
        "aviso_b18": any("B18" in l for l in linhas),
        "trocou_para_geometrico": any("troquei para o modo Geometric" in l for l in linhas),
        "linhas_lento": sum(1 for l in linhas if l.startswith("Lento (")),
        "linhas_rapido": sum(1 for l in linhas if l.startswith("Rapido (")),
        "linhas_saida": len(linhas),
        "log": log_path,
    }
    print(f"{video} {modo}: passes={len(tempos)} "
          f"ms={res['ms_por_quadro_medio']} p90pass={res['p90_passagens_ms']} "
          f"rss={res['pico_rss_mib']}MiB rc={p.returncode} "
          f"B18={res['aviso_b18']} troca_geo={res['trocou_para_geometrico']} "
          f"lento={res['linhas_lento']}", flush=True)
    return res


def main():
    dur = float(sys.argv[1]) if len(sys.argv) > 1 else 60.0
    os.makedirs(SAIDA, exist_ok=True)
    resumo_path = os.path.join(SAIDA, "resumo_medicao.json")
    inicio = {
        "binario": BIN,
        "md5_snapshot_inicio": md5(BIN),
        "md5_target_inicio": md5(os.path.join(BASE, "target/release/contato_visual")),
        "duracao_por_corrida_s": dur,
        "inicio": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
    }
    resultados = []
    for modo in MODOS:
        for video in QUADROS:
            try:
                resultados.append(medir(video, modo, dur))
            except Exception as e:  # noqa: BLE001 - regista e segue
                print(f"ERRO {video} {modo}: {e}", flush=True)
                resultados.append({"video": video, "modo": modo, "erro": str(e)})
            with open(resumo_path, "w") as f:
                json.dump({**inicio, "resultados": resultados}, f, indent=1, ensure_ascii=False)
    inicio["md5_snapshot_fim"] = md5(BIN)
    inicio["md5_target_fim"] = md5(os.path.join(BASE, "target/release/contato_visual"))
    inicio["fim"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
    with open(resumo_path, "w") as f:
        json.dump({**inicio, "resultados": resultados}, f, indent=1, ensure_ascii=False)
    print("FIM. md5 snapshot inicio/fim:",
          inicio["md5_snapshot_inicio"] == inicio["md5_snapshot_fim"],
          "| md5 target mudou:",
          inicio["md5_target_inicio"] != inicio["md5_target_fim"], flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
