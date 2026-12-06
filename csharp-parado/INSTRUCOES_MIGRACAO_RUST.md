# Instruções de execução: migração para Rust

## Posicionamento
Seguir com **Rust**, com uma condição: passar primeiro pela prova de conceito (Fase 1). Se ela falhar, parar e apresentar os resultados antes de continuar. O Python v1.2 fica congelado como referência.

Os dados deste documento vêm de um relatório anterior. **Confirme cada um no servidor antes de usar.**

## Servidor (segundo o relatório)
| Recurso | Situação |
|---|---|
| CPU | 4 núcleos, carga baixa |
| RAM | 8 GB, com apenas cerca de 226 MB disponíveis no momento da leitura |
| Swap | 1 GB ativo; ativar outro está bloqueado |
| Disco grande | 150 GB, 141 GB livres |
| Raiz `/` | overlay, 6,8 GB livres |

## Regras
1. Não tentar criar swap novo nem contornar o bloqueio. Isso inclui zram sem autorização do administrador.
2. Não apagar, mover ou sobrescrever o Python, outras tecnologias ou mapas de referência sem aprovação explícita do responsável.
3. Não contratar serviço pago, criar conta ou aceitar licença em nome do responsável.
4. Não encerrar processos que você não iniciou. Se consumirem muita memória, informar quais são.
5. Se algo falhar, registrar o comando e o erro. Não declarar como testado o que não foi.

## Fase 0: preparar o ambiente
```bash
free -h; nproc; df -h; findmnt
ps aux --sort=-%mem | head -15
```
Identifique o ponto de montagem do disco grande e coloque nele as ferramentas, a compilação e os temporários, para não encher a raiz:
```bash
export DISCO=/CAMINHO/DO/DISCO/GRANDE   # ajustar antes de executar
export RUSTUP_HOME="$DISCO/rustup"
export CARGO_HOME="$DISCO/cargo"
export CARGO_TARGET_DIR="$DISCO/target"
export TMPDIR="$DISCO/tmp"
export CARGO_BUILD_JOBS=2
export PATH="$CARGO_HOME/bin:$PATH"
mkdir -p "$TMPDIR"
```
- Se o Rust já estiver instalado, verifique onde está antes de mudar essas variáveis.
- Com falta de memória na compilação, use `CARGO_BUILD_JOBS=1`.
- Rode uma tarefa pesada por vez: não compilar enquanto processa vídeo.

## Fase 1: prova de conceito
1. Ler `teste-03/RUST_AVALIACAO.md` e `PLANO_DESENVOLVIMENTO.md`.
2. Testar o crate `mediapipe` 0.1.0, fixando a versão. Se falhar, avaliar `ort` e `tract`.
3. Processar os 7 vídeos e comparar com o Python v1.2: pontos detectados (478), diferença entre eles, quadros por segundo e pico de memória (`/usr/bin/time -v`).
4. Conferir as licenças das dependências, em especial `virtualcam`.
5. **Parar e apresentar o resultado.** Antes do teste, combinar qual diferença é aceitável.

## Fase 2: migração
Migrar uma parte por vez. Para cada uma: escrever, compilar, testar, comparar com o Python e registrar.

> Mudança proposta na ordem original: compilar e testar **a cada parte**, em vez de só no final. Os erros aparecem cedo e há menos retrabalho. Confirmar com o responsável.

Ordem sugerida: detecção, processamento, gravação (FFmpeg), webcam (`nokhwa`), interface (`egui`), câmera virtual.

Webcam, interface e câmera virtual podem não ser testáveis em um servidor sem câmera e sem tela. Nesse caso, marcar como **não testado** e indicar onde testar.

## Fase 3: verificação
- Fechar os 18 buracos e as 8 diferenças de paridade, cada um com seu teste.
- Medir o desempenho nos 7 vídeos.
- `cargo test`, `cargo clippy` e `cargo build --release` sem erros.

## Fase 4: limpeza (somente com aprovação)
1. Criar uma tag no GitHub com o estado completo e confirmar que foi enviada.
2. Listar o que será removido.
3. Remover só depois do "sim" do responsável.

## Recursos a pedir ao administrador
- Mais RAM (por exemplo, 16 GB) ou liberação de swap.
- Uma máquina com câmera e tela para os testes finais.

## Formato de cada relatório
- Feito
- Testado, com números
- Não testado e motivo
- Problemas
- Decisão necessária
