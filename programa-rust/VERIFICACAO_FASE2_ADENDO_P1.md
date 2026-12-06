# VERIFICAÇÃO DA FASE 2 — ADENDO P1 (VRF-2): RE-VERIFICAÇÃO DOS ACHADOS DEPENDENTES DA P1

- **Data:** 2026-12-05 ~19:10
- **Ordem:** Silvio (16:28/16:41) — transfusão primeiro, verificação depois,
  compilar/testar SÓ NO FINAL. **Nenhum comando `cargo` foi corrido nesta
  revisão** (`build`/`check`/`test`/`fmt` — proibido); nenhum `.rs` nem o
  `Cargo.toml` foi editado. Só leitura; só este adendo foi escrito.
- **Âmbito:** re-verificar, um a um, os achados do `VERIFICACAO_FASE2.md`
  que dependiam da P1 (P0-2, P1-3, B3, B4, B9, B10, B12) + consistência
  entre módulos no código novo + riscos de compilação no código novo.
  Python v1.2 só lido. `teste-02/`, `poc/` e licenças não foram tocados.
  O relatório removido da P1 anterior não foi recuperado nem tocado.
- **Fontes:** `VERIFICACAO_FASE2.md`, `STATUS_FASE2.md`, `CONTRATO.md`,
  `src/contato.rs` (601 linhas), `src/correcao.rs` (2551 linhas),
  `src/overlay.rs` (1198 linhas), `src/main.rs` (1593 linhas),
  `src/config.rs` (324 linhas), `Cargo.toml`, Python v1.2
  (`teste-02/programa/contato_visual.py`), e o código-fonte em cache em
  `~/.cargo/registry/src/` (ort 2.0.0-rc.15, ndarray 0.17.2).
- **Método:** leitura integral de `contato.rs` + leitura dirigida de
  `correcao.rs` (`Corretor`, `corrigir`, `girar_olho`,
  `girar_geometrico`, `desenhar_overlay_olho`, `calibrar`,
  `levantar_reflexo`, morfologia, ONNX) e dos trechos alterados de
  `overlay.rs`/`main.rs`/`config.rs`; `grep` para `todo!()`, chamadas
  entre módulos e alocações; conferência dos nomes de API do `ort`
  contra o código-fonte em cache.

## 0. Veredicto em uma frase

**A P1 está implementada (zero `todo!()`, P0-2 resolvido); P1-3, B3, B9,
B10 e B12 estão resolvidos no código; B4 continua PARCIAL (a reutilização
de buffers é real, mas restam alocações por quadro no caminho quente);
e há 1 erro de compilação CERTO por leitura no código novo
(`RngSimples::nova()`, `correcao.rs:1437`) — sem ele o crate não compila.**

---

## 1. Tabela de vereditos

| Achado | Veredito | Evidência principal |
|---|---|---|
| P0-2 — P1 era esqueleto (21 `todo!()`) | ✅ **RESOLVIDO** | §2 — zero `todo!()` em `contato.rs`/`correcao.rs`/`overlay.rs`; assinaturas implementadas; `novo`/`nova` sem pânico |
| P1-3 — centragem com fonte única | ✅ **RESOLVIDO** | §3 — `deslocamento_centrado` (`contato.rs:434`); overlay só soma e limita (`overlay.rs:418-421`) |
| B3 — contagem salta 5,11 s | ✅ **RESOLVIDO** | §4 — `dt` cortado a [0; 0,1] em `atualizar` (`contato.rs:507`) e no loop (`main.rs:1143-1152`) |
| B4 — zero alocações no caminho quente | ⚠️ **PARCIAL** | §5 — buffers reutilizados, 1 cópia de quadro por quadro; mas há alocações por quadro (§5.1–§5.5) |
| B9 — "centralize o rosto" com histerese | ✅ **RESOLVIDO** | §6 — entra > limite, sai < 0,8×limite (`correcao.rs:1840-1845`) |
| B10 — "rosto pequeno" só sem correção | ✅ **RESOLVIDO** | §7 — `bruto && !corrigiu_neste_quadro` (`correcao.rs:2163`) |
| B12 — contagem + fade + calibração + config | ✅ **RESOLVIDO** | §8 — ordem `atualizar` → `definir_contato` → `corrigir`, `fade_ativo()`, calibração ligada, `centro_iris_cal` persistido |

---

## 2. P0-2 — a P1 está implementada ✅ RESOLVIDO

- **`todo!()`: zero.** `grep -rn 'todo!' src/` devolve só o comentário
  de `main.rs:76` ("entregue ~18:58, zero `todo!()`"). Contagens:
  `contato.rs` 0, `correcao.rs` 0, `overlay.rs` 0, `main.rs` 0 em código,
  `config.rs` 0. Antes eram 21 (14 + 7). Linhas: `contato.rs` 190 → 601,
  `correcao.rs` 107 → 2551.
- **Assinaturas do contrato implementadas**, com o desvio registado:
  - `leitura_olhar(p, abertos_antes) -> Option<LeituraOlhar>`
    (`contato.rs:355`) — perdeu o `cfg`, ganhou `abertos_antes:
    [bool; 2]`, devolve `Option`; exatamente o desvio do STATUS (P1).
  - `MaquinaContato::nova(&Config)` (`contato.rs:485`),
    `atualizar(&Config, f64, bool) -> bool` (`:506`),
    `em_contagem()` (`:545`), `contagem_texto()` (`:550`),
    `ciclar_estado()` (`:558`), `desligar_forcado()` (`:577`).
  - `Corretor::novo(&Config) -> Result<Self, Box<dyn Error>>`
    (`correcao.rs:1365`), `reiniciar()` (`:1483`),
    `comecar_calibracao()` (`:1537`), `apagar_calibracao()` (`:1545`),
    `atualizar_config(&Config)` (`:1559`), `definir_contato(bool)`
    (`:1613`), `olhos_abertos() -> [bool; 2]` (`:1629`),
    `fade_ativo()` (`:1636`), `corrigindo()` (`:1641`),
    `rosto_fora_centro()` (`:1646`), `rosto_pequeno()` (`:1651`),
    `tomar_calibrado()` (`:1690`), `centro_iris_cal()` (`:1702`),
    `corrigir(&Quadro, Option<&[Ponto]>, f64) -> Quadro` (`:1781`).
  - Funções livres do contrato: `angulos_cabeca`, `rolagem_cabeca`,
    `abertura_olho_dele` (+ variante 3D), `classificar_olho_aberto`,
    `largura_olho`, `diametro_iris`, `distancia_centro`,
    `deslocamento_centrado`, `caindo`/`caindo_suave`/`subindo`/
    `suavizar_subida`, `OneEuro::filtrar` — todas com corpo.
- **Sem pânico no arranque.** `MaquinaContato::nova` é um construtor
  plano (literal de struct, `contato.rs:485-498`; o `RngSimples::novo`
  trata o erro do relógio com `unwrap_or`). `Corretor::novo`
  (`correcao.rs:1365-1473`) NUNCA devolve `Err` na prática: a falha
  do `ort::init()` e a falta/falha do `warp.onnx`/`meu_modelo.onnx`
  são tratadas com `eprintln!` + sessão `None` (modo warp cai para o
  geométrico, B18). O `main.rs:1488` chama `Corretor::novo(&cfg)?` e
  o `main` devolve `Result<(), Box<dyn Error>>` (`main.rs:1413`) —
  ou seja, no pior caso o programa sai com erro, não entra em pânico.
  (O `?` nunca dispara com o corpo atual; o `Result` é só a assinatura.)
- **Ressalva (não muda o veredito, ver §10 N0-1):** o código está
  escrito mas NÃO compila por causa de `RngSimples::nova()`
  (`correcao.rs:1437`). "Implementado" aqui é "corpos escritos e
  assinaturas certas por leitura"; a compilação é da CMP.

## 3. P1-3 — centragem com fonte única ✅ RESOLVIDO

A divergência texto-vs-código da VRF-1 (§1.5 ressalva 1, P1-3) está
fechada no código — a leitura agora é a do CONTRATO, não a do Python v1.0.

- **Fonte única:** `contato::deslocamento_centrado(rolagem, y_iris,
  altura, cfg)` (`contato.rs:434-461`). Fórmula exata da tarefa (A41):
  - terço por `y_iris`: 8 (cima) / 9 (meio) / 11 (baixo) — `:440-446`;
  - com `deslocamento_centrado = true` (padrão, `config.rs:256`):
    `dx = 3.0 − rolagem × fator`, `dy = −(terço − 3.0) × fator`
    (`:456-458`), com `fator = cfg.overlay_desloc_fator` (0,25 por
    padrão, `config.rs:259`) — isto é `−(xAxisOffset − 3)` e
    `−(yAxisOffset − 3)`, como o CONTRATO e o cabeçalho de
    `config.rs:14-15`;
  - com `false`: volta o cru do Python v1.2 (`dx = −rolagem × fator`,
    `dy = −terço × fator`, `:459-460`);
  - **straightFace → (0, 0):** `if cfg.regra_cabeca_reta &&
    rolagem.abs() < CABECA_RETA_LIMITE (10.0)` devolve `(0.0, 0.0)`
    (`:436-438`) — antes de qualquer ramo, por isso zera também o cru.
- **Preenchimento pelo Corretor:** `desenhar_overlay_olho`
  (`correcao.rs:2392-2420`) constrói o `ContextoOverlay` com os 6
  campos (`rolagem`, `giro_caixa`, `pupila_escala`,
  `centro_iris_cal`, `aviso_luz_baixa`, `desloc_centrado`) e chama
  `deslocamento_centrado(self.rolagem, p[iris_idx].y, quadro.altura,
  &self.cfg)` (`:2409-2413`). É o ÚNICO sítio que constrói um
  `ContextoOverlay` no crate (o `Default` de `overlay.rs:163-176`
  só existe; ninguém o usa).
- **O overlay só soma e limita:** `overlay.rs:402-422` — o deslocamento
  do olhar `(alvo − centro) × força × 1,5` é limitado ao teto
  (`limitar_vetor`, `:409`); depois, `if cfg.deslocamento_iris`,
  `desloc = limitar_vetor(desloc + ctx.desloc_centrado, maximo)`
  (`:418-421`). Nenhuma conta de rolagem/terço/fator existe no
  `overlay.rs` fora de comentários (`grep rolagem|desloc|fator` só
  devolve o campo `ctx.desloc_centrado` e o `limitar_vetor`).
  Nenhum outro módulo calcula deslocamento centrado em duplicado
  (`grep deslocamento_centrado` fora de `contato.rs`/`correcao.rs`/
  `config.rs` só devolve comentários do `overlay.rs`).
- **Ressalvas (documentadas, não são defeitos):**
  1. A fórmula nova DIVERGE do Python v1.2 — de propósito, por ordem
     do CONTRATO. O Python faz `dx = −rolagem × fator`,
     `dy = −(terço − 9) × fator` quando centrado
     (`contato_visual.py:1808-1813`). A Fase 3 tem de medir as duas
     leituras (terço−9 vs offset−3) como a VRF-1 já pedia; o DIFERENTE
     nº 2 passa a "implementado como o contrato", por medir.
  2. `desenhar_overlay_olho` recalcula `deslocamento_centrado` por
     olho com os mesmos inputs (determinístico, mesmo resultado nos
     dois olhos) — recomputo, não duplicação de fonte.
  3. A escala Unity→px exata continua sem estar na inspeção (o próprio
     `contato.rs:429-430` o diz); a Fase 3 mede.

## 4. B3 — contagem já não salta ✅ RESOLVIDO

- **O `dt` tem teto de 0,1 s nos DOIS sítios que alimentam a contagem:**
  - `MaquinaContato::atualizar`: `let dt = dt.clamp(0.0, 0.1)`
    (`contato.rs:507`), antes de qualquer uso;
  - o loop: `dt` calculado com `.clamp(0.0, DT_TETO_S)` com
    `DT_TETO_S = 0.1` (`main.rs:113`, `:1143-1152`; primeiro quadro
    `1/30`).
- **A contagem usa o `dt` cortado:** `contagem_restante =
  (contagem_restante − dt).max(0.0)` (`contato.rs:518-520`). Começa no
  primeiro rosto com os dois olhos abertos (`:511-514`) e o corte no
  zero chama `maquina.desligar_forcado()` (`main.rs:997-1000`). O salto
  de 5,11 s do Python (que acumulava `tempo_total += max(dt, 0.0)` sem
  teto — `contato_visual.py:1256`, `:1271-1272`) não pode acontecer
  aqui: mesmo que o loop pare 5 s, a contagem avança no máximo 0,1 s
  por quadro.
- **Ressalva (P2, fora do B3 mas no mesmo `dt`):** o `dt` INTERNO do
  `corrigir` (`correcao.rs:1829-1833`, `tempo − t0`, sem clamp — igual
  ao Python, `contato_visual.py:1247`) alimenta os filtros OneEuro, o
  fade, a pupila e a rampa de 150 ms. Depois de uma pausa longa, um
  `dt` grande é consumido de uma vez: o fade acumula `dt` em passos
  de 0,1 s (`overlay.rs:232-244`) e a rampa usa `passo = dt / 0,15`
  (`correcao.rs:2095`) — a força/fade podem saltar num quadro mesmo
  com a contagem certa. O OneEuro protege-se sozinho (`filtrar`
  devolve `x` direto se `dt` fora de (0, 1), `correcao.rs:211-215`).
  A CMP/Fase 3 deve confirmar se isto se vê nos vídeos; se sim, o
  teto pertence também ao `dt` do `corrigir`.

## 5. B4 — zero alocações no caminho quente ⚠️ PARCIAL

A reutilização de buffers é REAL e extensa — mas a afirmação "zero
alocações por quadro" NÃO se confirma por leitura.

### 5.0 O que está reutilizado (confere com a afirmação da P1)

- **Mapas:** `mapas: [Option<MapaFluxo>; 2]` + `buf_mapa`
  (`correcao.rs:1243-1248`); o mapa novo vai para `buf_mapa` e troca
  com o guardado por `std::mem::swap` (`:2272-2276`); `MapaFluxo::novo`
  só corre na 1.ª inferência de cada olho (`:2271-2273`).
- **Entradas do modelo:** `entrada_warp: Array4`, `giro_warp: Array2`,
  `buf_movido: Array4` (`:1337-1341`), preenchidos in-place por
  `recortar_entrada` (`:472-510`, `tmp.resize` sobre o `buf_recorte`
  reutilizado) e `deformar` (`:526-545`); as inferências usam
  `Tensor::from_array_view` sem cópia (`:772-849`).
- **Fonte:** `fonte: Quadro` reutilizado; só realoca quando o tamanho
  muda (`:2006-2012`, `copy_from_slice` no resto); o `mem::replace`
  com `Quadro::novo(0, 0)` (`:2061`) aloca 0 bytes
  (`tipos.rs:33-38`, `vec![0u8; 0]`).
- **Camadas de reflexo e morfologia:** `destaque_camada`,
  `buf_foto`, `buf_morf`, `buf_morf_inter`, `buf_linha_a/b`
  (`:1346-1370`); `levantar_reflexo` só faz `clear()` + `resize()`
  sobre eles (`:1072-1160`); `converter_residuo` idem
  (`:2331-2345`).
- **Única cópia de quadro por quadro:** `let mut saida =
  quadro.clone()` (`:2049`) no caminho normal; nos retornos
  antecipados é o próprio `return quadro.clone()` (`:1817` sem rosto,
  `:1917` sem leitura, `:1933` a calibrar) — um clone por quadro em
  todos os caminhos, nunca dois. O `ultimo_p` só aloca no 1.º quadro
  (`pontos.to_vec()`, `:1794`); depois é `clear()` +
  `extend_from_slice` (`:1790-1793`).

### 5.1 Alocação por quadro no caminho quente (correcao.rs)

1. **`mapa_modelo = ...clone()`** (`:2282`, em `girar_olho`): no
   caminho de REUSO do mapa, quando a rede pessoal existe, clona o
   `MapaFluxo` inteiro (3×64×96 f32 ≈ 72 KB) **por olho por quadro**,
   só para o desespelhar antes do `deformar`. O mapa guardado podia
   ser desespelhado in-place num buffer reutilizado (ou o `deformar`
   podia receber um flag de espelho). É a maior alocação por quadro
   do módulo.
2. **`deslizar_extremo` — `VecDeque::new()` + `push_back`**
   (`:548-580`): uma deque nova por chamada; é chamada por
   `extremo_linhas`/`extremo_colunas` para CADA linha×canal e
   coluna×canal (3 canais), 4 passagens por `abrir_morfologico`
   (erode linhas+colunas, dilate linhas+colunas), por olho por quadro
   quando `proteger_reflexo` está ligado (padrão `true`,
   `config.rs:213`). São centenas de alocações pequenas por quadro
   (cada deque cresce até `2×raio+1` entradas). `VecDeque::new()` é
   preguiçoso (só aloca no 1.º `push`), mas o `push` aloca sempre.
3. **`cor_pele` — 3 `Vec` por bochecha + 2** (`:691-740`): `rs`/`gs`/
   `bs` (até 49 f32 cada) × 2 bochechas, `amostras: Vec<[f32; 3]>`,
   e `vs: Vec<f32>` por canal — chamado por `olho_coberto`
   (`:2491`) **por olho por quadro** quando `cfg.oclusao` está ligado
   (padrão `true`, `config.rs:214`). `mediana` ordena uma cópia por
   valor (`:656-668`) — os vetores são criados aqui, por quadro.
4. **`pontos_hold = ult.clone()`** (`:1805`): clona os 478 pontos —
   SÓ quando o detector perde o rosto (caminho de hold de 0,25 s),
   não em cada quadro. Aceitável, registado.
5. **`format!` em `estado_texto`** (`:1730`, `:1739`): aloca `String`
   por chamada — mas NÃO é caminho quente (só quando a UI pede o
   texto). Não conta.

### 5.2 Alocações por quadro no overlay (inalteradas desde a VRF-1)

`desenhar_overlay` continua a alocar ~10 `Vec` **por olho por quadro**
(números atuais, ficheiro com 1198 linhas): `:473-474` (2 vecs
`w_c×h_c`), `:493-495` (3 vecs), `:521` (`recorte.clone()`),
`:601` (`.collect()`), `:606`, `:934-935`, `:972`, `:998`, `:1042`,
`:1172` (`ler_recorte_f32` devolve `Vec<f32>` novo, chamado em
`:435`). A VRF-1 já listava isto como P2-4; a P1 não o tocou (o
`desenhar_overlay_olho` só preenche o `ctx`).

### 5.3 O resto do caminho quente (fora da P1, para a CMP medir)

`main.rs` clona o quadro no passthrough (`:1227`, 1×/quadro quando
não corrige) e `compor_previa`/`redimensionar_rgb` alocam a prévia por
quadro — fora da correção, mas contam para o p90 (VRF-1 P2-4).

**Veredito B4: PARCIAL.** A infraestrutura de reutilização existe e é
usada; o B4 só fecha quando §5.1 (1–3) e §5.2 forem eliminados ou a
Fase 3 medir o p90 ≤ 33 ms com eles. A afirmação da P1 ("zero
alocações") está incorreta por leitura.

## 6. B9 — "centralize o rosto" com histerese ✅ RESOLVIDO

- **Histerese exata:** `correcao.rs:1840-1845` —
  ```rust
  let limite_centro = self.cfg.centro_limite_px * (quadro.largura as f64 / 640.0);
  if self.dist_centro > limite_centro && !self.rosto_fora_centro {
      self.vezes_fora_centro += 1;
      self.rosto_fora_centro = true;
  } else if self.dist_centro < limite_centro * CENTRO_SAIDA_FRACAO { // 0.8, :100
      self.rosto_fora_centro = false;
  }
  ```
  Entra acima do limite, só sai abaixo de **0,8×limite**; entre os
  dois fica como estava (sem tremeluzir). `dist_centro` é o landmark
  195 ao centro (`distancia_centro`, `contato.rs:380-388`), limite
  60 px a 640 (`config.rs:246`), escalado pela largura — igual ao
  Python no limite, diferente na histerese (o Python fazia
  `rosto_fora_centro = dist > limite`, seco,
  `contato_visual.py:1307-1313` — era o B9).
- O aviso só aparece no estado quando `cfg.mensagem_centro` está
  ligado (`correcao.rs:1751-1752`); o getter é `:1646-1648`.
- **Ressalva:** nos retornos antecipados (sem rosto `:1817`, sem
  leitura `:1917`, a calibrar `:1933`) o flag NÃO é atualizado — fica
  com o valor do último quadro completo (documentado no doc do
  `corrigir`, `:1774-1780`). Na prática: se o rosto sair do centro e
  o detector o perder, o aviso fica ligado até ao próximo quadro com
  rosto. Comportamento aceitável e documentado, não é o B9.

## 7. B10 — "rosto pequeno" só quando a correção falha ✅ RESOLVIDO

- **Fórmula exata da tarefa:** `self.rosto_pequeno =
  rosto_pequeno_bruto && !self.corrigiu_neste_quadro`
  (`correcao.rs:2163`, no fim do `corrigir`, depois do loop dos olhos).
  - `rosto_pequeno_bruto`: largura média dos olhos <
    `olho_min_px × (largura / 640)` (`:1826-1827`; `olho_min_px` =
    18,0 por padrão) — o mesmo limiar do Python.
  - `corrigiu_neste_quadro` é posto a `true` em `:2117` (plano B),
    `:2131` (overlay em perfil) e `:2155` (warp/geométrico/overlay
    aplicados); é reposto a `false` no início de cada quadro completo
    (`:1834`).
- **Comportamento nos retornos antecipados** (a pergunta da tarefa):
  - **Sem rosto** (`:1817`): retorna ANTES de `:1834` e de `:2163` —
    `rosto_pequeno` fica com o valor do quadro anterior (não é
    reposto nem recalculado). Idem `corrigiu_neste_quadro` (fica
    `true` se o quadro anterior corrigiu — `corrigindo()` devolve um
    valor velho por um quadro).
  - **Sem leitura** (`:1917`, `leitura_olhar` devolve `None`): igual —
    o flag fica como estava. (O Python atualizava `rosto_pequeno` no
    início, antes desta saída — `contato_visual.py:1243` — por isso o
    Rust diverge aqui de propósito: o doc do `corrigir` diz que "o
    valor só é escrito no fim de um quadro completo".)
  - **A calibrar** (`:1933`): igual — fica como estava.
  - **Modo Desligado** (`:2055`): `rosto_pequeno = rosto_pequeno_bruto`
    — que é a mesma fórmula, porque aí `corrigiu_neste_quadro` é
    sempre `false`. Consistente.
- Getter `:1651-1652`; texto no estado `:1735-1737`. O v05 (olho de
  12 px, warp a 100%) já não dispara o aviso quando a correção aplica
  — que era o B10.

## 8. B12 — contagem + fade + calibração + config ✅ RESOLVIDO

Verificado ponto a ponto no `main.rs` (loop) + `correcao.rs`:

| Ponto | Estado | Evidência |
|---|---|---|
| `definir_contato` depois de `maquina.atualizar` | ✅ | `main.rs:1204` `atualizar` → `:1207` `definir_contato(contato_ligado)`, em cada quadro, incondicional |
| `corrigir_agora` com `\|\| fade_ativo()` | ✅ | `main.rs:1223-1224`: `(ligado && contato_ligado) \|\| calibrando \|\| self.corretor.fade_ativo()`; `fade_ativo()` = algum `fade.alfa > 0` (`correcao.rs:1636-1638`) |
| Calibração ligada | ✅ | `comecar_calibracao` pedido em `main.rs:819` (método `:1537`); `apagar_calibracao` em `:824-831` — limpa `cfg.calibrado` + `cfg.centro_iris_cal` nos DOIS lados + `corretor.apagar_calibracao()` (`:1545-1554`, limpa centro, curso e pendente e o `calibrado` do instantâneo); `tomar_calibrado` consumido uma vez em `:1234` (`:1690-1692`, `.take()`); `calibrar()` recolhe amostras 0,7–2,5 s, mínimo 10 (`:2423-2489`) |
| `olhos_abertos` real (não o proxy) | ✅ | `main.rs:1203`: `self.corretor.olhos_abertos().iter().all(|&b| b)`; método `:1629-1631` devolve `self.olho_aberto`, medido em cada `corrigir` pela métrica DELE (`:1919`, via `leitura_olhar`); antes do 1.º rosto é `[false, false]`, por isso a contagem não começa antes da 1.ª medição real. O proxy `pontos.is_some()` desapareceu do loop |
| `atualizar_config` chamado quando `mudou` | ✅ | `main.rs:878` dentro de `if mudou { ... }`; método `:1559-1608` copia ~40 campos campo a campo, sem alocar; exclusões deliberadas e documentadas: `calibrado` e `centro_iris_cal` NÃO vêm daqui (o Corretor é o dono deles) e os campos de outros módulos (fonte/câmera/gravação/virtual/contagem) não são copiados |
| Persistência do `centro_iris_cal` | ✅ | Restauro no `novo`: `centro_iris_cal: cfg.centro_iris_cal` (`:1423`); **o getter NÃO limpa o campo**: `pub fn centro_iris_cal(&self) -> Option<[f64; 2]> { self.centro_iris_cal }` (`:1702-1703`), cópia por valor, sem `.take()` — o doc (`:1695-1701`) explica que `girar_geometrico` (`:2362`, via `alvo_iris`) e o overlay (`:2407`, no `ctx`) o leem a cada quadro; um `.take()` apagava o centro calibrado no 1.º quadro. **A guarda "só grava quando difere" existe**: `main.rs:1245-1250` — `if self.cfg.centro_iris_cal != Some(centro) { ...; save_pendente = true; }`; gravação com throttle de 1 s (`salvar_se_preciso`, `main.rs:1109-1115` → `cfg.salvar()`, `config.rs:288-292`, serde do struct inteiro — `centro_iris_cal` é campo do `Config`, `:65`, por isso persiste no `config.json`; `carregar` lê-o de volta, `:274-283`) |
| Tecla E / botão bloqueados na contagem | ✅ | `ui.rs:535` `em_contagem()` (verdadeiro com `contagem_restante > 0` e sem corte), alimentado por `main.rs:1351` `app.atualizar_contagem(...)` a partir da MÁQUINA (`:1345-1350`); E bloqueada em `ui.rs:695`, botão desabilitado em `:964`; o corte chama `maquina.desligar_forcado()` (`main.rs:997-1000`) |
| Contorno no loop, não no `corrigir` | ✅ | `main.rs:1254-1259` desenha `overlay::desenhar_contorno` depois de corrigir; o `corrigir` não o desenha (impedimento M5 mantido) |

- **Ressalva (diferença pequena vs Python, registar):** a contagem
  começa quando os DOIS olhos estão abertos (`main.rs:1203`,
  `.all()`). O Python começava no primeiro rosto (`tempo_total`
  desde o primeiro rosto). Se o primeiro rosto vier de olhos
  fechados/piscando, a contagem Rust começa uns quadros depois. Não é
  defeito — é consequência de usar a medida real — mas a Fase 3 deve
  notar se o início da contagem difere nos vídeos.
- **Ressalva (fiel ao Python, registar):** `reiniciar()` limpa
  `centro_iris_cal` no Corretor mas não o `cfg` (`correcao.rs:1491`,
  chamado na troca de fonte, `main.rs:946`) — exatamente como o
  Python (`contato_visual.py:957` limpa `self.centro_iris_cal`, não o
  `cfg`). Depois de trocar de fonte, o alvo geométrico/overlay volta
  ao `camera_acima` até nova calibração, embora o valor continue
  guardado no `config.json` e seja restaurado no arranque seguinte.

## 9. Consistência entre módulos (código novo)

### 9.1 Cada chamada do `main.rs` ao `Corretor` / `MaquinaContato` existe

| Chamada em `main.rs` | Alvo | Bate? |
|---|---|---|
| `Corretor::novo(&cfg)?` | `correcao.rs:1365` `novo(cfg: &Config) -> Result<Self, Box<dyn Error>>` | ✅ |
| `corretor.corrigir(&Quadro, Option<&[Ponto]>, f64) -> Quadro` | `correcao.rs:1781` | ✅ (`:1225-1227`, `self.pontos.as_deref()`) |
| `corretor.olhos_abertos() -> [bool; 2]` | `correcao.rs:1629` | ✅ (`:1203`) |
| `corretor.definir_contato(bool)` | `correcao.rs:1613` | ✅ (`:1207`) |
| `corretor.fade_ativo() -> bool` | `correcao.rs:1636` | ✅ (`:1224`) |
| `corretor.tomar_calibrado() -> Option<[f64; 2]>` | `correcao.rs:1690` | ✅ (`:1234`) |
| `corretor.centro_iris_cal() -> Option<[f64; 2]>` | `correcao.rs:1702` | ✅ (`:1245`) |
| `corretor.comecar_calibracao()` / `apagar_calibracao()` | `correcao.rs:1537` / `:1545` | ✅ (`:819` / `:831`) |
| `corretor.atualizar_config(&Config)` | `correcao.rs:1559` | ✅ (`:878`) |
| `corretor.reiniciar()` | `correcao.rs:1483` | ✅ (`:946`, na troca de fonte) |
| `MaquinaContato::nova(&cfg)` | `contato.rs:485` | ✅ (`:1489`) |
| `maquina.atualizar(&cfg, dt, bool) -> bool` | `contato.rs:506` | ✅ (`:1204`) |
| `maquina.desligar_forcado()` | `contato.rs:577` | ✅ (`:1000`) |
| Campos `maquina.estado` / `contagem_ativa` / `contagem_restante` | `contato.rs:469-475` | ✅ |
| `corretor.estado_texto()` (status da UI) | `correcao.rs:1709` | ✅ (via `texto_status`; verificado por `grep`) |

Nenhuma chamada com assinatura errada encontrada por leitura no
código novo. `MaquinaContato::em_contagem()` (`contato.rs:545`)
existe mas o `main.rs` lê `contagem_ativa` diretamente — mesmo valor,
sem problema.

### 9.2 `overlay::desenhar_overlay` chamado com o `ContextoOverlay` preenchido

- ÚNICO chamador no crate: `correcao.rs:2416`, dentro de
  `desenhar_overlay_olho` (`:2392-2420`), com os 8 parâmetros da
  assinatura (`overlay.rs:369-378`) e o `ctx` com os 6 campos
  preenchidos a partir do estado do Corretor (`:2403-2415`). A VRF-1
  (P1-4) dizia que `desenhar_overlay` não era chamado por ninguém e
  nenhum `ContextoOverlay` era construído — **ambos resolvidos**.
- `overlay::desenhar_contorno` continua a ser chamado só pelo loop
  (`main.rs:1257`), não pelo `corrigir` — conforme a decisão M5.
- Duplicação conhecida (VRF-1 §1.5 ressalva 3, por resolver): `caixa_olho`
  existe em `overlay.rs:782` e como `caixa_olho_geometria` em
  `correcao.rs:404`; `alvo_iris` existe em `overlay.rs:846` e em
  `correcao.rs:1015` (assinaturas diferentes — a do overlay recebe
  `cfg`, a da correção recebe `centro_iris_cal` + `camera_acima` —
  mas o corpo é o mesmo). Não é erro de compilação; a unificação fica
  para depois da Fase 2, como já estava decidido.

### 9.3 Uso da API do `ort` 2.0.0-rc.15 em `correcao.rs` (vs padrão provado na `poc`)

Conferido contra o código-fonte do `ort` em cache
(`ort-2.0.0-rc.15`) e contra `poc/src/main.rs` (FASE B, que compilou
e passou na Fase 1):

| Uso em `correcao.rs` | Fonte no `ort` 2.0.0-rc.15 | Bate? |
|---|---|---|
| `ort::init().with_name("contato_visual").build()` (`:1369`) | `environment.rs:628` `init() -> EnvironmentBuilder`; `:436` `with_name`; `:514` `build() -> Result<Environment>` | ✅ igual à `poc` (`poc/src/main.rs:324`) |
| `Session::builder(env)` (`:761`) | `session/mod.rs:159` `builder(environment: &Environment) -> Result<SessionBuilder>`; `env: &Environment` | ✅ igual à `poc` (`:325`) |
| `.with_intra_threads(1)?` / `.with_inter_threads(1)?` (`:762-763`) | `session/builder/impl_options.rs:52,66` → `BuilderResult` (`builder/mod.rs:44`, `Result<SessionBuilder, Error<SessionBuilder>>`) | ✅ |
| `.commit_from_file(caminho)?` (`:764`) | `session/builder/impl_commit.rs:47` `commit_from_file<P>(&mut self, ...) -> Result<Session>` | ✅ igual à `poc` (`:325`) |
| `Tensor::from_array_view(entrada)?` (`:783-784`, `:820-822`) | `value/impl_tensor/create.rs:223` `from_array_view(input: impl TensorArrayData<T>) -> Result<TensorRef>`; `&Array<T,D>` implementa `TensorArrayData` (`:420`) | ✅ — a `poc` usava `from_array` (owned, `:336-337`); aqui é a vista sem cópia, mesma família de trait |
| `sessao.run(ort::inputs!["img" => img, ...])` (`:785`, `:828`) | `session/run.rs:48` `run(&mut self, impl Into<SessionInputs>)`; macro `inputs!` (`session/input.rs:144`); `TensorRef<'v,T> = ValueRef<'v, TensorValueType<T>>` (`value/impl_tensor/mod.rs:76`); `From<ValueRef>` para `SessionInputValue` (`session/input.rs:29`); `From<Vec<(K,V)>>` para `SessionInputs` (`:62`) | ✅ igual à `poc` (`:338`, `:342`) |
| `saidas["flow"].try_extract_tensor::<f32>()` (`:786`, `:796`, `:830`) | `value/impl_tensor/extract.rs:121` `try_extract_tensor<T>() -> Result<(&Shape, &[T])>`; `Shape::num_elements()` (`value/impl_tensor/shape.rs:26`) | ✅ igual à `poc` (`:344`) |
| `ort = { version = "=2.0.0-rc.15", features = ["load-dynamic", "ndarray", "std", "api-31"] }` | `Cargo.toml:30`; `ndarray = "=0.17"` (`:31`, em cache 0.17.2) | ✅ o padrão `load-dynamic` mantém-se (o download padrão continua bloqueado) |

**Nomes de API do `mediapipe` / `nokhwa` / `egui` / `virtualcam`: a
P1 não toca em nenhum** — `contato.rs`/`correcao.rs` só usam
`crate::config`/`tipos`/`overlay`, `ndarray`, `ort` e `std`. Não há
nada novo dessas APIs para conferir aqui.

## 10. Riscos de compilação no código novo (ordenados por risco)

**N0 — bloqueiam a compilação (o mais certo primeiro):**

| # | Problema | Ficheiro:linha | Ação para a CMP |
|---|---|---|---|
| N0-1 | **`RngSimples::nova()` não existe — erro CERTO (E0599).** `contato.rs` define só `novo()` (`:138`) e `nova_com_semente` (`:152`). É o único `::nova()` sobre `RngSimples` no crate. | `correcao.rs:1437` (`rng: RngSimples::nova(),` no `Corretor::novo`) | Trocar por `RngSimples::novo()`. Sem isto o crate não compila — é o 1.º erro a corrigir no build. |
| N0-2 | Conversões `?` de erros do `ort` para `Box<dyn Error>` (`criar_sessao`, `inferir_warp`, `inferir_redesenho`, `Corretor::novo` via `main.rs:1488`): `ort::Error` implementa `std::error::Error`, por isso `From` para `Box<dyn Error>` deve aplicar-se — mas só o build prova. | `correcao.rs:755-849`, `main.rs:1488` | Se o build falhar aqui, mapear o erro (`\|e| e.to_string().into()` ou `Box::new(e)`). Risco baixo. |

**N1 — prováveis de compilar, a confirmar no build (só a compilação prova):**

| # | Problema | Ficheiro:linha | Ação para a CMP |
|---|---|---|---|
| N1-1 | Lifetimes dos `TensorRef` do `from_array_view` sobre `&self.entrada_warp` / `&self.giro_warp` dentro de `inferir_warp`/`inferir_redesenho` — os tensores vivem só durante o `run`. A assinatura (`run(&mut self, impl Into<SessionInputs<'i,'v,N>>`) aceita-os, e o padrão é o da `poc` (com `from_array`, owned). | `correcao.rs:772-849` | Se o borrow checker recusar, voltar a `Tensor::from_array` (com cópia) nesses dois sítios. Risco baixo. |
| N1-2 | `std::mem::swap(&mut self.buf_mapa, self.mapas[i].as_mut().unwrap())` — dois empréstimos mutáveis de campos disjuntos do mesmo `self` na mesma chamada. Permitido pelo borrow checker, mas é o sítio mais "apertado" do ficheiro. | `correcao.rs:2276` | Se o build recusar, separar em duas linhas (`let mut tmp = ...`). Risco baixo. |
| N1-3 | `let mapa = self.mapas[i].as_ref().unwrap()` seguido de `aplicar_mapa(saida, fonte, ...)` — o `unwrap` é seguro por lógica (o mapa é `Some` no reuso, ou é criado na inferência; a falha da inferência retorna `false` antes) — mas é um `unwrap` no caminho quente. | `correcao.rs:2279` | Confirmar que não há caminho que chegue aqui com `None` (rever o `if reutilizar ... else` acima). Risco de pânico em execução, não de compilação. |
| N1-4 | `deque.front().expect("janela de morfologia vazia")` em `deslizar_extremo` — por lógica a deque nunca está vazia (o `while adicionado < direita` empurra sempre ≥ 1), mas é um `expect` dentro de 4 passagens por olho por quadro. | `correcao.rs:580` | Risco de pânico em execução, não de compilação. Se disparar, é bug de lógica na janela. |
| N1-5 | `main.rs:1488` `Corretor::novo(&cfg)?` — o `?` propaga para o `main` (`Result<(), Box<dyn Error>>`, `:1413`); como o `novo` nunca devolve `Err` hoje, o `?` nunca dispara. | `main.rs:1488` | Nada a fazer; só registar que o `Result` é defensivo. |

**N2 — lógica / execução (não bloqueiam a compilação):**

| # | Problema | Ficheiro:linha |
|---|---|---|
| N2-1 | `dt` interno do `corrigir` sem teto (ver §4, ressalva) — força/fade/pupila podem saltar num quadro depois de uma pausa longa. | `correcao.rs:1829-1833` |
| N2-2 | `rosto_pequeno` / `corrigindo()` ficam velhos por um quadro nos retornos antecipados (ver §7). | `correcao.rs:1817,1917,1933` |
| N2-3 | Casts `as u32` de `geo.x1/y1` possivelmente negativos em `olho_coberto`/`aplicar_mapa` — o `min` com o tamanho do quadro evita OOB, mas itera linhas fora da caixa nesses casos. | `correcao.rs:905-910`, `2499-2500` |
| N2-4 | `desenhar_overlay_olho` recalcula `deslocamento_centrado` por olho (mesmo resultado) — recomputo, não erro. | `correcao.rs:2409` |
| N2-5 | `atualizar_config` não sincroniza `centro_iris_cal`/`calibrado` a partir do `cfg` (por desenho — o Corretor é o dono); se o `config.json` for editado à mão a meio da sessão, o Corretor não o vê. | `correcao.rs:1559-1608` |

**O que a leitura NÃO encontrou no código novo:** mais nenhum nome de
método inexistente, nenhuma chamada com assinatura errada, nenhum tipo
incompatível visível, nenhum problema de `Send`/`Sync` (o Corretor e a
máquina vivem na thread do loop; nada deles atravessa threads), nenhum
`cfg` por plataforma no código novo.

**Observações laterais (fora do escopo P1, mas úteis à CMP):**
- O P0-1 da VRF-1 está CORRIGIDO: `ui.rs:1206` agora chama
  `ctx.egui_wants_keyboard_input()` (antes `wants_keyboard_input()`,
  inexistente). Não foi esta revisão que o corrigiu; só se regista.
- A cache do cargo agora TEM `eframe-0.38.0`, `epaint-0.38.0`,
  `nokhwa-core-0.1.9`, `ort-2.0.0-rc.15` e `ort-sys-2.0.0-rc.15` —
  os pontos "fora da cache" da VRF-1 (P0-3, P1-1) já não se aplicam
  (provavelmente descarregados pelo build da CMP em curso).

---

## 11. Relatório final (formato pedido)

### Feito
- Re-verificação por leitura dos 7 achados dependentes da P1 (P0-2,
  P1-3, B3, B4, B9, B10, B12), um a um, com veredito e ficheiro:linha.
- Leitura integral de `contato.rs` (601 linhas) + leitura dirigida de
  `correcao.rs` (2551 linhas: `Corretor`, `corrigir`, `girar_olho`,
  `girar_geometrico`, `desenhar_overlay_olho`, `calibrar`,
  `levantar_reflexo`, morfologia, ONNX) e dos trechos alterados de
  `overlay.rs` (1198), `main.rs` (1593) e `config.rs` (324).
- Verificação das chamadas `main.rs` → `Corretor`/`MaquinaContato`
  (14 chamadas, §9.1), da chamada `corrigir → desenhar_overlay` com
  o `ContextoOverlay` preenchido (§9.2) e de 8 usos da API do `ort`
  2.0.0-rc.15 contra o código-fonte em cache e o padrão da `poc`
  (§9.3).
- Inventário das alocações por quadro no caminho quente (§5.1–§5.2).
- Cruzamento com o Python v1.2 nas fórmulas de B3/B9/B10/P1-3 e no
  `reiniciar` (§8, ressalva).

### Testado, com números
- **Não testado — por ordem, compilar/testar só no final (CMP).**
  Nada foi compilado nem executado. Números desta revisão (leitura):
  - Ficheiros lidos: 5 `.rs` + `Cargo.toml` + 3 documentos + Python
    v1.2 (trechos) + fontes do `ort` em cache.
  - Linhas revistas: ~6.767 (contato 601, correcao 2551, overlay
    1198, main 1593, config 324, + Cargo.toml/docs).
  - `todo!()`: **0** em `contato.rs`/`correcao.rs`/`overlay.rs`/
    `main.rs`/`config.rs` (só 1 menção em comentário, `main.rs:76`).
    Antes: 21 na P1.
  - Vereditos: **6 RESOLVIDO** (P0-2, P1-3, B3, B9, B10, B12),
    **1 PARCIAL** (B4), 0 PENDENTE, 0 NÃO VERIFICÁVEL POR LEITURA.
  - Chamadas entre módulos verificadas no código novo: **14 em
    `main.rs` + 1 `corrigir → desenhar_overlay`** — todas com a
    assinatura certa por leitura.
  - Nomes de API do `ort` conferidos na cache: **8 usos — todos
    existem** com as assinaturas usadas (builder, threads,
    commit_from_file, from_array_view, run/inputs!, try_extract_tensor,
    num_elements, init/with_name/build).
  - Alocações por quadro encontradas no caminho quente: **3 grupos em
    `correcao.rs`** (clone do mapa ~72 KB/olho, deque por chamada de
    morfologia, vetores do `cor_pele`) + **~10 por olho no
    `overlay.rs`** (inalteradas desde a VRF-1).
  - B1–B18 (só os dependentes da P1): B3/B9/B10/B12 resolvidos no
    código; B4 parcial. Os outros 13 não mudam nesta revisão.

### Não testado e motivo
- **Compilação** (`cargo build`/`check`/`test`/`fmt`) — proibido nesta
  etapa por ordem do Silvio; é a frente CMP. Por isso o N0-1
  (`RngSimples::nova()`) é "certo por leitura" mas só o build o
  confirma como primeiro erro, e os N0-2/N1 ficam por provar.
- **Execução** (7 vídeos, p90, detecção, contagem real, fade real,
  calibração real) — impossível sem compilar; a Fase 3/CMP mede.
- **Webcam ao vivo / Windows / câmera virtual** (B14–B17) — sem
  equipamento aqui; só o PC do Tony (E8). Nada mudou aqui.

### Problemas
- **1 em N0 (§10):** `RngSimples::nova()` não existe
  (`correcao.rs:1437`) — o crate não compila sem a correção de uma
  linha. É o único erro certo de compilação encontrado no código novo.
- **1 em N0-2 + 5 em N1 (§10):** conversões `?` do `ort`, lifetimes
  dos `TensorRef`, `mem::swap` de campos disjuntos, 2 `unwrap`/
  `expect` no caminho quente — todos "só a compilação/a execução
  prova", risco baixo.
- **5 em N2 (§10):** `dt` interno do `corrigir` sem teto; flags
  velhas nos retornos antecipados; casts `as u32` de geometria
  negativa; recomputo do deslocamento por olho; `atualizar_config`
  sem sincronizar a calibração.
- **B4 PARCIAL (§5):** a reutilização de buffers é real, mas há 3
  grupos de alocações por quadro em `correcao.rs` + ~10 por olho no
  `overlay.rs`. A afirmação "zero alocações" da P1 não se confirma.
- **Laterais:** P0-1 da VRF-1 corrigido (`ui.rs:1206`); `eframe`/
  `epaint`/`nokhwa-core`/`ort` agora na cache local.

### Decisão necessária
1. **N0-1 — corrigir `RngSimples::nova()` → `RngSimples::novo()`**
   (`correcao.rs:1437`). É uma linha, na CMP (esta revisão não edita
   `.rs`). Sem ela, nenhum teste corre.
2. **B4 — aceitar o PARCIAL e medir na Fase 3, ou mandar eliminar as
   alocações de §5.1 (1–3) e §5.2 antes da medição?** Se o p90 passar
   de 33 ms com elas, a eliminação passa a obrigatória; se passar,
   ficam como estão. A decisão é do coordenador/Silvio, com os números
   da CMP.
3. **P1-3 / DIFERENTE nº 2 — fechar como "implementado como o
   contrato"?** O código faz `(offset − 3)` literal; o Python v1.2
   faz `(terço − 9)`. A Fase 3 mede as duas leituras e o coordenador/
   Silvio decide qual é "nascer igual" (pendência herdada da VRF-1,
   agora com o código do lado do contrato).
4. **`dt` interno do `corrigir` sem teto (N2-1)** — pôr o teto de 0,1 s
   também aí, ou deixar como o Python? Se a CMP vir saltos de
   força/fade ao reativar, a resposta é pôr o teto.
