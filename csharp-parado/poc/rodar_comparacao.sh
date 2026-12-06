#!/bin/bash
# Roda a comparação completa da Fase 1 (só quando a prova estiver pronta E
# os limites combinados — ver RELATORIO_PREPARACAO_FASE1.md).
# Passos: (1) build com portão de RAM; (2) fumaça (1 quadro do v02);
# (3) comparação Rust nos 7 vídeos (+ warp); (4) dump Python (recria o
# venv se não houver um Python com mediapipe 0.10.32); (5) veredito.
set -e
POC="$HOME/workspace/prototipo-teste/teste-03/poc"
RES="$POC/resultados"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$POC/target"
export TMPDIR="$POC/tmp"
export CARGO_BUILD_JOBS=1
export ORT_DYLIB_PATH="$HOME/.cache/rust-avaliacao/wheel/onnxruntime/capi/libonnxruntime.so.1.32.0"
mkdir -p "$RES" "$TMPDIR"

"$POC/build.sh"
BIN="$CARGO_TARGET_DIR/release/poc_fase1"

echo "== FUMAÇA (1 quadro do v02) =="
"$BIN" --fumaca --saida "$RES"

echo "== COMPARAÇÃO RUST — 7 vídeos + warp =="
"$BIN" --saida "$RES" --com-warp

echo "== DUMP PYTHON — 7 vídeos =="
PY=""
for cand in "$HOME/workspace/prototipo-teste/teste-02/.venv/bin/python" "$POC/.venv-python/bin/python"; do
  if [ -x "$cand" ] && "$cand" -c "import mediapipe" 2>/dev/null; then PY="$cand"; break; fi
done
if [ -z "$PY" ]; then
  echo "Nenhum Python com mediapipe — criando $POC/.venv-python a partir de requirements.txt..."
  python3 -m venv "$POC/.venv-python"
  "$POC/.venv-python/bin/pip" install -r "$HOME/workspace/prototipo-teste/teste-02/programa/requirements.txt"
  PY="$POC/.venv-python/bin/python"
fi
"$PY" "$POC/dump_landmarks_python.py" --saida "$RES"

echo "== VEREDITO =="
python3 "$POC/comparar.py" --dir "$RES"
