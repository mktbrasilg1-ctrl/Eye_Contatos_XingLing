#!/bin/bash
# CMP Fase 2 — tentativa de correr o binario nos 7 videos (modo arquivo).
# Esperado: panico no Corretor::novo (todo!() da P1) antes de qualquer quadro.
# NAO contornar, NAO implementar a P1. Regista saida + codigo + tempo + pico de RAM.
CRATE="$HOME/workspace/prototipo-teste/teste-03/contato-visual"
VIDEOS="/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos"
BIN="$CRATE/target/release/contato_visual"
LOG="$CRATE/rodar_7_videos_cmp.log"
: > "$LOG"
echo "$(date -Iseconds) CMP RODAR 7 VIDEOS — binario: $BIN" | tee -a "$LOG"
[ -x "$BIN" ] || { echo "BINARIO AUSENTE — build nao concluiu" | tee -a "$LOG"; exit 2; }
for v in v01_videoconferencia v02_olhando_tela v03_fone_tela v04_telefone_tela v05_oculos_tela v06_oculos_luz_fraca v07_lado_oculos; do
  echo "=== $v ===" | tee -a "$LOG"
  echo "RAM antes: $(free -m | awk '/^Mem:/{print $7}') MB disponiveis" >> "$LOG"
  INICIO=$(date +%s)
  /usr/bin/time -v timeout 120 "$BIN" --video "$VIDEOS/$v.mp4" >> "$LOG" 2>&1
  RC=$?
  FIM=$(date +%s)
  echo "--- $v: codigo=$RC duracao=$((FIM-INICIO))s" | tee -a "$LOG"
done
echo "$(date -Iseconds) FIM rodar 7 videos" | tee -a "$LOG"
