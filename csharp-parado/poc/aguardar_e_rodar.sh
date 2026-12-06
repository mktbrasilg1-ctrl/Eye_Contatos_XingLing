#!/bin/bash
# Vigia da Fase 1: aguarda janela de RAM >= 500 MB sem tarefa pesada e roda
# rodar_comparacao.sh (build -> fumaca -> comparacao Rust -> dump Python -> veredito).
# Se nenhuma janela aparecer em 60 min, tenta mesmo assim com JOBS=1 e
# minima concorrencia (alternativa autorizada na ordem), registrando tudo.
# Nao mata processo alheio; nao cria swap; nao apaga nada.
POC="$HOME/workspace/prototipo-teste/teste-03/poc"
RES="$POC/resultados"
LOG="$RES/log_fase1.txt"
mkdir -p "$RES" "$POC/tmp"
echo "$(date -Iseconds) INICIO aguardar_e_rodar — RAM disponivel inicial: $(free -m | awk '/^Mem:/{print $7}') MB" | tee -a "$LOG"
sync; if echo 3 > /proc/sys/vm/drop_caches 2>/dev/null; then
  echo "$(date -Iseconds) drop_caches executado — RAM disponivel agora: $(free -m | awk '/^Mem:/{print $7}') MB" | tee -a "$LOG"
else
  echo "$(date -Iseconds) drop_caches NAO permitido neste ambiente" | tee -a "$LOG"
fi

rodar_tudo() {
  bash "$POC/rodar_comparacao.sh" >> "$LOG" 2>&1
  return $?
}

for i in $(seq 1 60); do
  avail=$(free -m | awk '/^Mem:/{print $7}')
  echo "$(date -Iseconds) tentativa $i/60: RAM disponivel ${avail} MB" | tee -a "$LOG"
  if [ "$avail" -ge 500 ] && ! pgrep -f "Unity-2022.3.62f1.tar.xz" >/dev/null 2>&1 && ! pgrep -x xz >/dev/null 2>&1; then
    echo "$(date -Iseconds) PORTAO ABERTO (${avail} MB, sem tarefa pesada) — rodando rodar_comparacao.sh" | tee -a "$LOG"
    rodar_tudo; rc=$?
    echo "$(date -Iseconds) rodar_comparacao.sh terminou com codigo $rc" | tee -a "$LOG"
    if [ -f "$RES/veredito_fase1.json" ]; then
      echo "$(date -Iseconds) VEREDITO GERADO — fim do vigia" | tee -a "$LOG"
      exit 0
    fi
    if [ "$rc" -eq 3 ] || [ "$rc" -eq 4 ]; then
      echo "$(date -Iseconds) portao interno recusou (RAM caiu) — voltando a aguardar" | tee -a "$LOG"
      continue
    fi
    echo "$(date -Iseconds) FALHA sem veredito (codigo $rc) — fim do vigia, ver log" | tee -a "$LOG"
    exit 2
  fi
  sleep 60
done

echo "$(date -Iseconds) SEM JANELA em 60 min — tentativa com minima concorrencia (JOBS=1), conforme ordem" | tee -a "$LOG"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$POC/target"
export TMPDIR="$POC/tmp"
export CARGO_BUILD_JOBS=1
export ORT_DYLIB_PATH="$HOME/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0"
cd "$POC" || exit 2
cargo build --release >> "$LOG" 2>&1; rc=$?
echo "$(date -Iseconds) cargo build --release direto terminou com codigo $rc" | tee -a "$LOG"
[ "$rc" -ne 0 ] && exit 2
BIN="$CARGO_TARGET_DIR/release/poc_fase1"
mkdir -p "$RES"
echo "== FUMACA (1 quadro do v02) ==" | tee -a "$LOG"
"$BIN" --fumaca --saida "$RES" >> "$LOG" 2>&1 || exit 2
echo "== COMPARACAO RUST — 7 videos + warp ==" | tee -a "$LOG"
"$BIN" --saida "$RES" --com-warp >> "$LOG" 2>&1 || exit 2
echo "== DUMP PYTHON — 7 videos ==" | tee -a "$LOG"
PY=""
for cand in "$HOME/workspace/prototipo-teste/teste-02/.venv/bin/python" "$POC/.venv-python/bin/python"; do
  if [ -x "$cand" ] && "$cand" -c "import mediapipe" 2>/dev/null; then PY="$cand"; break; fi
done
if [ -z "$PY" ]; then
  echo "Nenhum Python com mediapipe — criando $POC/.venv-python a partir de requirements.txt..." | tee -a "$LOG"
  python3 -m venv "$POC/.venv-python" >> "$LOG" 2>&1 || exit 2
  "$POC/.venv-python/bin/pip" install -r "$HOME/workspace/prototipo-teste/teste-02/programa/requirements.txt" >> "$LOG" 2>&1 || exit 2
  PY="$POC/.venv-python/bin/python"
fi
"$PY" "$POC/dump_landmarks_python.py" --saida "$RES" >> "$LOG" 2>&1 || exit 2
echo "== VEREDITO ==" | tee -a "$LOG"
python3 "$POC/comparar.py" --dir "$RES" >> "$LOG" 2>&1; rc=$?
echo "$(date -Iseconds) comparar.py terminou com codigo $rc (0=PASSA, 1=FALHA)" | tee -a "$LOG"
exit 0
