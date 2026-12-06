#!/usr/bin/env python3
"""CMP Fase 2 — corre o binario nos 7 videos (modo arquivo) e regista
codigo de saida, duracao, pico de RSS (VmHWM) e a saida do programa.
Sem /usr/bin/time (nao existe neste servidor)."""
import os
import subprocess
import sys
import time

CRATE = os.path.expanduser("~/workspace/prototipo-teste/teste-03/contato-visual")
VIDEOS = "/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos"
BIN = os.path.join(CRATE, "target/release/contato_visual")
LOG = os.path.join(CRATE, "rodar_7_videos_cmp.log")
# O ort load-dynamic precisa do caminho em RUNTIME (nao so no build).
ENV = dict(
    os.environ,
    ORT_DYLIB_PATH=os.path.expanduser(
        "~/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0"
    ),
)
VIDS = [
    "v01_videoconferencia",
    "v02_olhando_tela",
    "v03_fone_tela",
    "v04_telefone_tela",
    "v05_oculos_tela",
    "v06_oculos_luz_fraca",
    "v07_lado_oculos",
]
TIMEOUT_S = 300


def pico_rss_kb(pid):
    try:
        with open(f"/proc/{pid}/status") as f:
            for line in f:
                if line.startswith("VmHWM:"):
                    return int(line.split()[1])
    except (FileNotFoundError, ProcessLookupError, ValueError):
        return 0
    return 0


def main():
    with open(LOG, "w") as log:
        log.write(f"CMP RODAR 7 VIDEOS — binario: {BIN}\n")
        log.write(f"inicio: {time.strftime('%Y-%m-%dT%H:%M:%S%z')}\n")
        for v in VIDS:
            caminho = os.path.join(VIDEOS, v + ".mp4")
            log.write(f"\n=== {v} ===\n")
            log.write(f"RAM antes: {open('/proc/meminfo').read().split('MemAvailable:')[1].split()[0]} KiB disponiveis\n")
            log.flush()
            t0 = time.time()
            pico = 0
            try:
                p = subprocess.Popen(
                    [BIN, "--video", caminho],
                    stdout=subprocess.PIPE,
                    stderr=subprocess.STDOUT,
                    text=True,
                    env=ENV,
                )
                while p.poll() is None:
                    pico = max(pico, pico_rss_kb(p.pid))
                    if time.time() - t0 > TIMEOUT_S:
                        p.kill()
                        log.write(f"TIMEOUT {TIMEOUT_S}s — processo morto\n")
                        break
                    time.sleep(0.2)
                try:
                    out, _ = p.communicate(timeout=30)
                except subprocess.TimeoutExpired:
                    p.kill()
                    out, _ = p.communicate()
                rc = p.returncode
            except Exception as e:  # noqa: BLE001 — regista e segue
                rc = -1
                out = f"ERRO ao correr: {e}\n"
            dt = time.time() - t0
            linhas = out.splitlines()
            log.write(f"--- {v}: codigo={rc} duracao={dt:.1f}s pico_RSS={pico} KiB ({pico/1024:.1f} MiB) linhas_saida={len(linhas)}\n")
            if len(linhas) <= 80:
                log.write(out)
                if out and not out.endswith("\n"):
                    log.write("\n")
            else:
                log.write("\n".join(linhas[:40]) + "\n... [cortado: %d linhas] ...\n" % (len(linhas) - 80))
                log.write("\n".join(linhas[-40:]) + "\n")
            log.flush()
            print(f"{v}: codigo={rc} duracao={dt:.1f}s pico_RSS={pico/1024:.1f} MiB", flush=True)
        log.write(f"\nfim: {time.strftime('%Y-%m-%dT%H:%M:%S%z')}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
