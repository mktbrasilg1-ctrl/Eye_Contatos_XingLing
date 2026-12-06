#!/bin/bash
# Build da prova de conceito (Fase 1). NÃO roda o teste — só compila.
# Portão de RAM: com menos de 500 MB disponíveis, NÃO tenta (o rustc come
# 1–2 GB por crate pesado e a máquina já está fazendo swap). Uma tarefa
# pesada por vez: se o download do Unity (frente E0) ainda estiver rodando,
# NÃO compila junto.
set -e
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$HOME/workspace/prototipo-teste/teste-03/poc/target"
export TMPDIR="$HOME/workspace/prototipo-teste/teste-03/tmp"
export CARGO_BUILD_JOBS=1
mkdir -p "$TMPDIR" "$CARGO_TARGET_DIR"

if pgrep -f "Unity-2022.3.62f1.tar.xz" >/dev/null 2>&1; then
  echo "BLOQUEADO: o download do Unity (frente E0) ainda está rodando — uma tarefa pesada por vez."
  exit 4
fi
avail=$(free -m | awk '/^Mem:/ {print $7}')
echo "RAM disponível: ${avail} MB (mínimo para tentar: 500 MB)"
if [ "$avail" -lt 500 ]; then
  echo "BLOQUEADO: RAM disponível ${avail} MB < 500 MB — build NÃO tentado. Aguardar memória liberar."
  exit 3
fi
cd "$HOME/workspace/prototipo-teste/teste-03/poc"
cargo build --release
echo "BUILD OK: $CARGO_TARGET_DIR/release/poc_fase1"
