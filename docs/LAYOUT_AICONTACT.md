# Layout do AICONTACT — como é a interface dele (e o que copiamos de organização)

**Fontes:** FAQ público (https://facestream.ai/faq), cena Unity
`Main Scene` (`level0`, lido byte a byte na Rodada A2 —
`~/workspace/icontact/rodadaA2/CENA_LEVEL0_NOTAS.md`) e
`Assembly-CSharp.dll` (Rodadas A1/A2). **Só a organização** (o que
vai onde e por quê) — nenhuma imagem, texto ou ativo dele foi
copiado; os rótulos do nosso são nossos, em português.

## 1. A janela dele, de fora para dentro

Uma única janela. À esquerda, o vídeo ao vivo com os olhos AR.
À direita, o **painel Settings** (configurações). A ordem em que o
usuário passa por ela é o próprio fluxo de uso:

1. **Abrir e seguir os prompts de setup e calibração** (primeira
   vez): ajustar a luz do ambiente e a posição da câmera (nem
   acima das sobrancelhas, nem abaixo do queixo).
2. **Painel Settings, na ordem:**
   - **Fonte:** dois ícones no lado direito do painel — o ícone
     de **webcam** (padrão, selecionado: o efeito trabalha na
     webcam ao vivo) e o ícone de **vídeo** (abre um vídeo
     pré-gravado e aplica o efeito nos olhos da pessoa do vídeo).
   - **Cor do olho:** 4 botões em anel (`irisButtonRings`, 4 GOs
     na cena) — marrom, verde, azul, cinza. Cada botão tem um
     anel que marca o selecionado.
   - **Brilho por camada:** 3 sliders manuais — íris, esclera e
     pupila (`BrightnessSlider`: slider, texto, fundo, trava e
     alça; valores salvos no PlayerPrefs). O usuário ajusta cada
     um olhando a **visão em tela dividida** (split-screen): de um
     lado o olho real, do outro o olho AR, até os dois combinarem.
   - **Aviso de pouca luz:** o `autoBrightness` NÃO ajusta brilho
     — é só um aviso quando a luz média fica abaixo de 0,5 nos
     primeiros 5 segundos (A38, correção C-A4).
   - **Filtro de resolução:** Low 2 MP / Medium 3 MP / High 4 MP.
   - **Alternar tela dividida:** `splitScreenToggle` (desligado
     por padrão, `isSplitScreen = 0`).
   - **Contorno do rosto:** `faceOutlineToggle` + 4 contornos
     (só para depuração/visualização, não é o efeito).
3. **Fora do painel:** mensagem "Face Center Message" quando o
   rosto não está no centro (`faceCenterMessage`, GO 237;
   `distanceBuffer = 15`).
4. **Na chamada:** o usuário abre Zoom/Teams/Meet e escolhe
   **FaceStream Virtual Camera** como câmera (o nome amigável só
   existe no site — no pacote a câmera se chama "UnityCam", A31).
5. **Telas de assinatura** (separadas, não são o uso): PayPal,
   trial grátis, compra no app, painel de erro de validação.

Detalhes da cena que confirmam a organização: `_canvas` (GO 1153)
e `_image` (GO 2137) no `AICONTACTManager` (GO 174); `dilationSpeed
= 0,01`, `fadeSpeed = 0,2`, estado inicial `SemiEyeContact`;
`Graph Config Button` (GO 583) existe na cena mas não tem handler
— resto sem função (A58).

## 2. O que é bonito e intuitivo nele (o que levamos)

- **Um painel só, à direita, na ordem do uso:** fonte → cor do
  olho → brilho por camada → resto. Nada de menu escondido.
- **Cada ajuste tem um controle visível:** cor = 4 botões com
  anel; brilho = 3 sliders com nome e valor; fonte = 2 ícones.
- **A tela dividida serve para calibrar:** o usuário compara o
  real com o AR e ajusta até combinar — o ajuste é visual, não
  numérico.
- **O aviso de pouca luz é só um aviso:** não muda nada sozinho,
  só diz "acenda mais luz".
- **O essencial fica fora do painel:** o vídeo ao vivo ocupa a
  janela; o painel é só ajuste.

## 3. O que o Broadcast faz de parecido (só para referência)

A janela do Broadcast também é uma janela só com prévia ao vivo:
aba da câmera, escolha da webcam e da resolução, lista "Add
Effect" com os efeitos e um interruptor por efeito (Eye Contact
liga/desliga), e a prévia. A mesma ideia — prévia grande,
controles ao lado, um interruptor por coisa — mas o foco aqui é
o iContact, que usa as mesmas tecnologias abertas que nós.

## 4. Como fica o nosso (teste-02)

A janela de controle do teste-02 (`programa/janela_controle.py`,
tkinter — já vem com o Python, nada novo para instalar) segue a
mesma organização dele, com os nossos controles:

| Painel dele | O nosso (teste-02) |
|---|---|
| Fonte (webcam / vídeo) | Não temos vídeo pré-gravado ao vivo; a fonte é a webcam (a prévia mostra o resultado) |
| Cor do olho (4 botões) | Não mudamos a cor do olho — a íris se move com os pixels originais; não há botão de cor |
| Brilho por camada (3 sliders) | Sliders brilho da íris / da pupila / da esclera (0,5–1,5) + aviso de pouca luz |
| Tela dividida (calibrar) | Prévia com o estado e os números (ms, força, modo); calibrar com botão C |
| Interruptor por efeito | Ligar/desligar contato; modo warp / geométrico / overlay / desligado |
| Filtro de resolução | Filtro baixa / média / alta (2 / 3 / 4 MP) |
| Temporização do contato | Contato 5–10 s / pausa 3–5 s, aleatório (ou fixo 4,0 / 1,2 s) |
| — (não tem nele) | Perfil de alcance (nvidia-20-30 etc.), força do contato, proteger reflexo, guarda de oclusão, mostrar/ocultar prévia, sair |

Regra que o layout dele ensina: **o vídeo fica grande e os
controles ficam ao lado, um por linha, cada um com nome e valor
visível**. Nada escondido em menu, nada que exija lembrar tecla.
