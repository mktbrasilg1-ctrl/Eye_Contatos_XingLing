#!/bin/bash
# BATERIA COMPLETA POS-FIX: bateria 7 vídeos × 3 modos + warp puro.
# UMA corrida de cada vez, máquina quieta. Portão de silêncio ÚNICO no
# arranque: se houver outro contato_visual a correr, espera até 30 min;
# se não abrir, ABORTA (não se mede contaminado — ver M1 §Problemas 4;
# o bloqueio fica registado e a bateria fica para depois do portão).
# Cada corrida: --uma-passagem (o binário sai sozinho com as estatísticas
# finais: quadros, ms médio, p90 por quadro verdadeiro, deteção %).
# RSS de pico: VmHWM do /proc/PID/status, amostrado a cada 0,2 s.
# Saída: medicao_bateria_fix/<video>_<modo>.log + corridas.log
cd /home/hatch/workspace/prototipo-teste/teste-03/contato-visual || exit 1
export ORT_DYLIB_PATH="$HOME/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0"
BIN=target/release/contato_visual
VIDEOS=/home/hatch/workspace/repos/Nvidia_Broadcast_XingLing/projeto-contato-visual/teste_video/videos
OUT=medicao_bateria_fix
mkdir -p "$OUT"

md5sum "$BIN" > "$OUT/binario.md5"
echo "binario: $(cat "$OUT/binario.md5")"
echo "ORT: $ORT_DYLIB_PATH"

outro_a_correr() {
    # Qualquer contato_visual que não seja filho deste script.
    pgrep -x contato_visual 2>/dev/null | while read -r p; do
        pp=$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')
        [ "$pp" != "$$" ] && echo "$p"
    done | grep -q .
}

# --- portão de silêncio (30 min) ---
esperas=0
while outro_a_correr && [ $esperas -lt 180 ]; do
    [ $((esperas % 6)) -eq 0 ] && echo "$(date -u +%H:%M:%S) a espera que outro contato_visual termine (PID: $(pgrep -x contato_visual | tr '\n' ' '))" | tee -a "$OUT/portao.log"
    sleep 10; esperas=$((esperas + 1))
done
if outro_a_correr; then
    echo "ABORTO: outro contato_visual continua a correr após 30 min: $(pgrep -x contato_visual | tr '\n' ' ')" | tee -a "$OUT/portao.log"
    ps -eo pid,ppid,etime,%cpu,rss,args | grep -E "contato_visual|ffmpeg" | grep -v grep >> "$OUT/portao.log"
    echo "RAM disponivel: $(awk '/MemAvailable/ {print int($2/1024)}' /proc/meminfo) MB; load: $(cat /proc/loadavg)" >> "$OUT/portao.log"
    exit 3
fi
echo "portao aberto $(date -u): maquina quieta (load: $(cat /proc/loadavg))" | tee -a "$OUT/portao.log"

VIDS="v01:v01_videoconferencia.mp4 v02:v02_olhando_tela.mp4 v03:v03_fone_tela.mp4 v04:v04_telefone_tela.mp4 v05:v05_oculos_tela.mp4 v06:v06_oculos_luz_fraca.mp4 v07:v07_lado_oculos.mp4"
MODOS="warp-puro:warp:--sem-auto-geometrico warp:warp: geometrico:geometrico: overlay:overlay:"

correr() {
    local video="$1" ficheiro="$2" etiqueta="$3" modo="$4" extra="$5"
    local log="$OUT/${video}_${etiqueta}.log"
    local load1 disp
    load1=$(cut -d' ' -f1 /proc/loadavg)
    disp=$(awk '/MemAvailable/ {print int($2/1024)}' /proc/meminfo)
    echo "=== $video $etiqueta modo=$modo extra='$extra' inicio=$(date -u +%H:%M:%S) load1=$load1 disp=${disp}MB ===" | tee -a "$OUT/corridas.log"
    local t0 t1
    t0=$(date +%s)
    "$BIN" --video "$VIDEOS/$ficheiro" --modo "$modo" --uma-passagem $extra > "$log" 2>&1 &
    local pid=$!
    local pico=0
    while kill -0 $pid 2>/dev/null; do
        if [ -r /proc/$pid/status ]; then
            local v
            v=$(awk '/VmHWM/ {print $2}' /proc/$pid/status)
            [ -n "$v" ] && [ "$v" -gt "$pico" ] && pico=$v
        fi
        sleep 0.2
    done
    wait $pid
    local rc=$?
    t1=$(date +%s)
    echo "rc=$rc duracao=$((t1 - t0))s rss_pico_kib=$pico" >> "$log"
    echo "=== $video $etiqueta fim rc=$rc duracao=$((t1 - t0))s rss_pico_kib=$pico ===" | tee -a "$OUT/corridas.log"
}

for v in $VIDS; do
    video="${v%%:*}"; ficheiro="${v##*:}"
    for m in $MODOS; do
        etiqueta="${m%%:*}"; resto="${m#*:}"
        modo="${resto%%:*}"; extra="${resto##*:}"
        correr "$video" "$ficheiro" "$etiqueta" "$modo" "$extra"
    done
done
echo "bateria fix terminada $(date -u)" | tee -a "$OUT/corridas.log"
