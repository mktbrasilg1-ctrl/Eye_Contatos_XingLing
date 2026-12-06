# Como ligar a janela de controle (histórico — aplicado na v0.6)

**APLICADO em 2026-12-05** (depois da medição da v0.6): os 4 passos
estão no `contato_visual.py` (`aplicar_ui` antes de `main()`, criação
da janela, aplicação por quadro, ligar/desligar a prévia). Verificado:
`py_compile` OK, `--help` sai 0. O pipeline de correção não foi
tocado — os números da v0.6 (`testes/resultados_teste06.json`) continuam
valendo. Falta só a medição fim a fim do ms/quadro com a janela
aberta (passo 3 da verificação abaixo). Conhecido: com a janela
aberta, a tecla G (liga/desliga) é sobrescrita a cada quadro pelo
estado da janela — o botão da janela é o controle que vale.

A janela já existe e já foi testada sozinha:
`programa/janela_controle.py` (tkinter, só stdlib, 8/8 testes sob
X virtual — ver `/tmp/teste_janela.py`).

Falta só ligar ela no `main()` de `contato_visual.py`. Não aplicar
enquanto outro agente estiver editando esse arquivo — quem estiver
com o arquivo aplica este patch como último passo e verifica com
`py_compile` + `contato_visual.py --help`.

## Passo 1 — nova função, antes de `def main():`

```python
def aplicar_ui(janela, cfg, corretor, ms_medio):
    """Aplica o que a janela de controle pediu (uma vez por quadro).

    Devolve (ligado, mostrar_previa, sair). So le um dicionario com
    trava: custo de microssegundos, nao pesa no tempo por quadro.
    Salva o config no maximo 1x por segundo (slider arrastado).
    """
    desejo = janela.ler()
    mudou = False
    if desejo["modo"] in MODOS and desejo["modo"] != corretor.modo:
        corretor.modo = desejo["modo"]
        cfg["modo"] = desejo["modo"]
        mudou = True
    for chave in ("forca", "brilho_iris", "brilho_pupila", "brilho_esclera",
                  "brilho_auto", "temporizar_contato", "temporizar_aleatorio",
                  "tempo_contato", "tempo_pausa", "proteger_reflexo",
                  "oclusao", "resolucao"):
        if cfg.get(chave) != desejo[chave]:
            cfg[chave] = desejo[chave]
            mudou = True
    perfil = desejo.get("perfil")
    if perfil and perfil in PERFIS and perfil != nome_perfil(cfg):
        (cfg["vertical_total"], cfg["vertical_zero"],
         cfg["lado_total"], cfg["lado_zero"]) = PERFIS[perfil]
        (cfg["cabeca_cima_total"], cfg["cabeca_cima_zero"],
         cfg["cabeca_lado_total"], cfg["cabeca_lado_zero"]) = \
            PERFIS_CABECA[perfil]
        mudou = True
    if janela.consumir("calibrar"):
        corretor.comecar_calibracao()
    if janela.consumir("apagar"):
        cfg["calibrado"] = None
        cfg.pop("centro_iris_cal", None)
        corretor.centro_iris_cal = None
        mudou = True
    if mudou:
        agora = time.monotonic()
        if agora - aplicar_ui.ultimo_save >= 1.0:
            salvar_config(cfg)
            aplicar_ui.ultimo_save = agora
        else:
            aplicar_ui.pendente = True
    elif getattr(aplicar_ui, "pendente", False):
        agora = time.monotonic()
        if agora - aplicar_ui.ultimo_save >= 1.0:
            salvar_config(cfg)
            aplicar_ui.ultimo_save = agora
            aplicar_ui.pendente = False
    janela.escrever_status(
        ms_medio, corretor.estado,
        getattr(corretor, "estado_contato", ""),
        getattr(corretor, "trocas_contato", 0),
        bool(cfg.get("calibrado")), corretor.modo)
    return desejo["ligado"], desejo["mostrar_previa"], janela.consumir("sair")


aplicar_ui.ultimo_save = 0.0
aplicar_ui.pendente = False
```

## Passo 2 — criar a janela em `main()`, depois de abrir a câmera virtual

Âncora (texto exato do arquivo):
```python
        virtual = None if args.sem_virtual else abrir_virtual(w, h)

        janela = "Contato Visual 0.6"
        cv2.namedWindow(janela, cv2.WINDOW_AUTOSIZE)
```
Trocar por:
```python
        virtual = None if args.sem_virtual else abrir_virtual(w, h)

        janela = "Contato Visual 0.6"
        cv2.namedWindow(janela, cv2.WINDOW_AUTOSIZE)
        previa_visivel = True
        janela_controle = None
        try:
            from janela_controle import JanelaControle
            janela_controle = JanelaControle(cfg, list(PERFIS), MODOS)
            janela_controle.start()
        except Exception as erro:
            LOG.warning("janela de controle nao abriu (%s); seguindo so com teclado",
                        erro)
            print("Aviso: a janela de controle nao abriu; use as teclas.")
```

## Passo 3 — aplicar a cada quadro, no começo do loop

Âncora (texto exato):
```python
                falhas = 0
                quadro_n += 1
                inicio = time.monotonic()
```
Trocar por:
```python
                falhas = 0
                quadro_n += 1
                inicio = time.monotonic()
                mostrar_previa = True
                if janela_controle is not None:
                    ligado, mostrar_previa, sair = aplicar_ui(
                        janela_controle, cfg, corretor, ms_medio)
                    if sair:
                        break
```

## Passo 4 — ligar/desligar a prévia

Âncora:
```python
                cv2.imshow(janela, previa)
```
Trocar por:
```python
                if mostrar_previa:
                    if not previa_visivel:
                        cv2.namedWindow(janela, cv2.WINDOW_AUTOSIZE)
                        previa_visivel = True
                    cv2.imshow(janela, previa)
                elif previa_visivel:
                    cv2.destroyWindow(janela)
                    previa_visivel = False
```

Âncora:
```python
                if cv2.getWindowProperty(janela, cv2.WND_PROP_VISIBLE) < 1:
                    break
```
Trocar por:
```python
                if (previa_visivel
                        and cv2.getWindowProperty(janela, cv2.WND_PROP_VISIBLE) < 1):
                    break
```

## Verificação

1. `python3 -m py_compile contato_visual.py janela_controle.py`
2. `python3 contato_visual.py --help` (tem que sair 0)
3. Sob X virtual, com câmera de vídeo de teste, abrir o programa
   com a janela e clicar em cada botão/slider — o `ms/quadro`
   tem que continuar abaixo de 33 ms (a janela roda em thread
   própria e o loop só lê um dicionário por quadro).
