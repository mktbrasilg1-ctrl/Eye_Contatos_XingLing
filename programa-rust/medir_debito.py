#!/usr/bin/env python3
"""CMP Fase 2 — mede o debito do binario num video (modo arquivo, loop infinito):
conta as passagens completas pelo video observando os processos ffmpeg
filhos (cada passagem = 1 ffmpeg; no fim do arquivo o programa reabre do
inicio). Sem tocar no codigo. Uso: medir_v01.py [video] [segundos]"""
import os
import subprocess
import sys
import time

CRATE = os.path.expanduser("~/workspace/prototipo-teste/teste-03/contato-visual")
VIDEOS = "/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos"
BIN = os.path.join(CRATE, "target/release/contato_visual")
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


def main():
    video = sys.argv[1] if len(sys.argv) > 1 else "v01_videoconferencia"
    dur = float(sys.argv[2]) if len(sys.argv) > 2 else 75.0
    n_quadros = QUADROS[video]
    caminho = os.path.join(VIDEOS, video + ".mp4")
    t0 = time.time()
    p = subprocess.Popen(
        [BIN, "--video", caminho],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, env=ENV,
    )
    vistos = {}
    pico = 0
    while time.time() - t0 < dur:
        agora = time.time() - t0
        for pid in filhos_ffmpeg(p.pid):
            if pid not in vistos:
                vistos[pid] = agora
                print(f"{agora:6.1f}s novo ffmpeg pid={pid}", flush=True)
        pico = max(pico, pico_rss_kb(p.pid))
        if p.poll() is not None:
            print(f"binario saiu sozinho: codigo={p.returncode}", flush=True)
            break
        time.sleep(0.5)
    p.kill()
    try:
        out, _ = p.communicate(timeout=10)
    except subprocess.TimeoutExpired:
        p.kill()
        out, _ = p.communicate()
    tempos = sorted(vistos.values())
    intervalos = [b - a for a, b in zip(tempos, tempos[1:])]
    print(f"video={video} quadros={n_quadros} duracao_medicao={dur:.0f}s")
    print(f"passes_completos_observados={len(tempos)} tempos={[f'{t:.1f}' for t in tempos]}")
    if len(intervalos) >= 2:
        # descarta o 1o intervalo (passagem parcial — o sampler comeca a meio)
        cheios = intervalos[1:]
        media = sum(cheios) / len(cheios)
        print(f"intervalos_cheios={[f'{x:.1f}' for x in cheios]} media={media:.2f}s/passagem")
        print(f"debito={n_quadros/media:.1f} quadros/s ms_por_quadro={1000*media/n_quadros:.1f}")
    print(f"pico_RSS={pico/1024:.1f} MiB codigo_final={p.returncode}")
    print("--- saida do programa (ultimas 25 linhas) ---")
    print("\n".join(out.splitlines()[-25:]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
