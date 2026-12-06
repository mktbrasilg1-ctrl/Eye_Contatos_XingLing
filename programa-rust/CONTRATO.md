# CONTRATO DA TRANSFUSÃO — Fase 2 (Python v1.2 → Rust)

Coordenador: agente da Fase 2 (2026-12-05 ~17:39). O programa vive aqui,
`teste-03/contato-visual/` (crate `contato_visual`, binário `contato-visual`).
NÃO mexer em `poc/` (evidência da Fase 1) nem em `teste-02/` (Python
congelado, SOMENTE LEITURA).

## Ordem de trabalho (Silvio, 16:28 e 16:41 — NÃO muda)

1. TRANSFUSÃO completa primeiro — todas as partes, todas as situações.
2. VERIFICAÇÃO depois — buracos, dificuldades, feito/não feito, até 100%.
3. COMPILAR/TESTAR SÓ NO FINAL. **NÃO rodar `cargo build`, `cargo check`,
   `cargo test` nem `cargo fmt` enquanto se escreve os módulos.** Escrever
   o código com cuidado, seguindo os padrões provados da `poc/`. A
   compilação é a última etapa — quem a fizer corrige os erros lá.
4. LIMPEZA SÓ DEPOIS DE 100% E COM APROVAÇÃO (tag no GitHub primeiro,
   lista do que será removido, remover só depois do "sim" dele).

## Regras absolutas (todas as frentes)

- Sem pagamento nunca; NADA copiado dele (código/DLLs/imagens/textos/
  assets — código nosso); tecnologias abertas sob suas licenças; sem
  burlar nenhuma verificação de licença/GPU; nada pago, nenhuma conta,
  nenhuma licença em nome dele.
- NÃO apagar, mover ou sobrescrever o Python, outras tecnologias ou mapas
  de referência sem aprovação explícita. NADA para o GitHub.
- Sem criar swap/zram nem contornar o bloqueio. Não encerrar processos
  que você não iniciou (informe os pesados). Registar comando+erro quando
  algo falhar. NUNCA declarar como testado o que não foi.
- Uma compilação pesada por vez (na etapa final); builds com
  `CARGO_BUILD_JOBS=1`, no disco grande (`/home/hatch`), NUNCA em `/tmp`
  nem na raiz. Portão de RAM ≥ 500 MB para builds pesados.
- Webcam/interface/câmera virtual podem não ser testáveis aqui (sem
  câmera/tela/Windows) — marcar como NÃO TESTADO com onde testar (PC do
  Tony, E8).

## Tipos partilhados (o contrato — NÃO mudar sem avisar o coordenador)

`src/tipos.rs`: `Ponto` (x,y,z em PIXELS), `Quadro` (RGB24),
`Rosto = Option<Vec<Ponto>>`, `Modo` (Warp/Geometrico/Overlay/Desligado),
`EstadoContato` (Semi/Nao/Completo), `Lente`, `Resolucao`,
`Fonte` (Webcam(u32)/Arquivo(String)), `Medidas`.
Os `Ponto` da deteção estão SEMPRE em pixels do quadro de TRABALHO: a
deteção corre no quadro NATIVO e os pontos são escalados para o trabalho
(`escalar_pontos`, `tipos.rs` — fix da queda de deteção, Fase 3: a 640×480
o v07 caía para 28%; na nativa volta a 100%).
`src/config.rs`: `Config` com os padrões (ver abaixo) + `carregar`/`salvar`
(`config.json`, compatível com o do Python: chaves que faltam usam o padrão).

## Os 8 DIFERENTE nascem IGUAIS (valores exatos dele — ver `config.rs`)

1. Olho aberto: métrica DELE (`Quaternion.Angle − 80`, 190/133/159, fecha >
   90°, reabre < 85°) — `contato.rs`. (Na v1.0 NÃO foi adotada; nasce igual
   por ordem; a Fase 3 mede.)
2. Centragem: `(xAxisOffset − 3)` / `(yAxisOffset − 3)` —
   `deslocamento_centrado = true`.
3. Lentes: RGB exatos (#B46323, #B0B88F, #B1C2D2, #9CACAF) E mecanismo dele
   (cor clara POR CIMA da íris) — `overlay.rs`.
4. Resoluções: Low 2 MP / Medium 3 MP / High 4 MP (1920×1080, 2048×1536,
   2560×1600); padrão 640×480 (escolha nossa para o Xeon).
5. Gravação 1920×990 @30 POR PADRÃO (`gravacao_1920 = true`).
6–8. Embalagem dos modelos: FICA O BUNDLE (`face_landmarker.task`) — o
   crate `mediapipe` só aceita o bundle; separar exigiria reimplementar o
   grafo (rota tract, NÃO provada). Documentado com o motivo.
Bônus: `expandEyes` ADITIVO (+0,25/+0,40 esclera, +2,0 delineador/máscara,
íris sem mudar) — o `expandir_fator` 1,15 NÃO existe aqui.

## Módulos e frentes (escopo fechado — nada fora disto)

| Frente | Arquivos | Lê (além deste contrato) |
|---|---|---|
| D — detecção + vídeo | `src/deteccao.rs` | `poc/src/main.rs` (padrão provado), Python `Rosto`/`achar` (576–629), `abrir_fonte`/`ler_fonte` |
| P1 — contato + correção | `src/contato.rs`, `src/correcao.rs` | Python 431–454, 528–574, 631–728, 871–949, 1072–1222, 1223–2040; auditoria A41/A43/A45; BURACOS B3/B9/B10 |
| P2 — overlay | `src/overlay.rs` | Python 1077, 1184–1222, 1645–1979; auditoria §5.1/§5.2, A12/A37/A39/A60/A62; BURACO B11 |
| R — gravação | `src/gravacao.rs` | Python 2182–2451; A61/A64; BURACO B4 (orçamento) |
| W — webcam | `src/webcam.rs` | Python 2049–2154; RUST_AVALIACAO.md §2; BURACO B14 |
| U — interface | `src/ui.rs` | `janela_controle.py` (inteiro, seções 393–870); LAYOUT_AICONTACT.md; BURACOS B1/B2/B4/B6/B7/B8/B12/B16 |
| V — câmera virtual | `src/camera_virtual.rs` + `teste-03/CAMERA_VIRTUAL_LICENCA.md` | Python 2069–2109; PESQUISA_CAMERA_VIRTUAL.md; RUST_AVALIACAO.md §3; BURACOS B13/B15 |
| M — main/loop | `src/main.rs` (DEPOIS dos módulos) | Python `main` (2533+), `aplicar_ui` (2453), `compor_previa` (2155); BURACOS B1/B2/B3/B5/B6/B12/B18 |
| VRF — verificação | revisão de código, SEM compilar | todos os módulos + este contrato + BURACOS_V12.md |
| CMP — compilar/testar | SÓ NO FINAL | tudo; `cargo test`, `clippy`, `build --release`, 7 vídeos |

## Buracos B1–B18 — quem resolve cada um

- B1 (duas-janelas trava): some por desenho — janela única, sem modo
  duas-janelas (U); detector numa thread só (D).
- B2 (teclas revertidas pela janela): UMA fonte de verdade — `DesejoUi`
  lido 1x/quadro (U + M).
- B3 (contagem salta 5,11 s): `dt` com teto de 0,1 s (P1).
- B4 (p90 com janela > 33 ms): prévia barata, sem realocar (U); sem
  alocação por quadro no caminho quente (P1); medir na Fase 3 (CMP).
- B5 (troca de fonte falha tenta a cada quadro + rótulo mente): nova
  tentativa só a pedido, com espera; rótulo = fonte REAL (M + W).
- B6 (Câmera 1 em modo arquivo reinicia o vídeo): botões desabilitados
  em modo arquivo (U + M).
- B7 (rótulos da tela dividida cobertos): posições sem sobreposição (U).
- B8 (menu de perfil em branco): mostra o perfil ativo na abertura (U).
- B9 (aviso "centralize" em ~100% dos quadros): condição com histerese,
  só quando o rosto está de facto fora do centro (P1).
- B10 ("rosto pequeno" em 100% do v05 com warp a 100%): não disparar
  quando a correção funciona (P1).
- B11 (aviso de pouca luz em vídeo normal): verificar a regra DELE
  (média < 0,5 dispara a 0,40 — se for o comportamento dele, fechar
  documentando; se a medição diverge, corrigir) (P2).
- B12 (tecla E cicla durante a contagem): E bloqueada durante a contagem,
  como o botão (U + P1).
- B13 (mensagem da câmera virtual engana): mensagem = estado REAL (V).
- B14–B17 (só com webcam/Windows ao vivo): NÃO TESTADO aqui; só E8 (W, V, U).
- B18 (tecla M sem retorno sem modelo): avisar com clareza e cair para o
  geométrico (M + P1).

## O que cada frente entrega

O arquivo (ou os arquivos) da frente, completo, com o corpo das funções
escrito a partir do Python (não `todo!()` nas funções principais — os
`todo!()` do esqueleto são só marcadores para substituir). Cada frente
termina com um relatório no formato: Feito / Testado, com números /
Não testado e motivo / Problemas / Decisão necessária. **Testado aqui é
SÓ LEITURA do código (sem compilar, por ordem)** — escrever o que foi
conferido lendo, e o que só a compilação final vai provar.
