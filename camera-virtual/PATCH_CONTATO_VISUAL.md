# PATCH — Contato Visual Virtual Camera sobre o UnityCapture

- **Base:** https://github.com/schellingb/UnityCapture, commit `3ed54c325e0ad71afcf4f246c07e5e17b3d7f2d2` (HEAD em 2026-12-05)
- **Arquivo:** `Source/UnityCaptureFilter.cpp` (o único que muda; `shared.inl`, `streams.cpp`/`streams.h` e o plugin Unity não mudam)
- **Regra:** só CLSID + nome amigável. **Não mudar os nomes da memória compartilhada** (`UnityCapture_Mutx0/Want0/Sent0/Data0` em `shared.inl`) — eles são o protocolo que o backend `unitycapture` do pyvirtualcam abre pelo nome (ver `README.md` §3).

## Mudança 1 — nome amigável (linha ~36)

```cpp
// ANTES (original):
#define CaptureSourceName L"Unity Video Capture"

// DEPOIS (nosso):
#define CaptureSourceName L"Contato Visual Virtual Camera"
```

A página de propriedades passa a se chamar `Contato Visual Virtual Camera Configuration` automaticamente (o código concatena `CaptureSourceName L" Configuration"`).

## Mudança 2 — CLSIDs (linhas ~39–47)

```cpp
// ANTES (original):
//Use separate GUIDs for 64bit and 32bit so both can be installed at the same time
#ifdef _WIN64
DEFINE_GUID(CLSID_UnityCaptureService,    0x5c2cd55c, 0x92ad, 0x4999, 0x86, 0x66, 0x91, 0x2b, 0xd3, 0xe7, 0x00, 0x10);
DEFINE_GUID(CLSID_UnityCaptureProperties, 0x5c2cd55c, 0x92ad, 0x4999, 0x86, 0x66, 0x91, 0x2b, 0xd3, 0xe7, 0x00, 0x11);
#else
DEFINE_GUID(CLSID_UnityCaptureService,    0x5c2cd55c, 0x92ad, 0x4999, 0x86, 0x66, 0x91, 0x2b, 0xd3, 0xe7, 0x00, 0x20);
DEFINE_GUID(CLSID_UnityCaptureProperties, 0x5c2cd55c, 0x92ad, 0x4999, 0x86, 0x66, 0x91, 0x2b, 0xd3, 0xe7, 0x00, 0x21);
#endif

// DEPOIS (nosso — GUIDs gerados por uuid4 em 2026-12-05, so nossos):
//Use separate GUIDs for 64bit and 32bit so both can be installed at the same time
//Contato Visual: CLSIDs proprios (gerados em 2026-12-05) — nao reutilizar
//os do UnityCapture nem os do OBS, para o Windows nao confundir os filtros.
#ifdef _WIN64
DEFINE_GUID(CLSID_UnityCaptureService,    0x41538128, 0xee05, 0x4b37, 0x92, 0xfe, 0x03, 0x9c, 0x22, 0x28, 0x37, 0xee);
DEFINE_GUID(CLSID_UnityCaptureProperties, 0x7d748ea2, 0xfd0b, 0x4af9, 0x84, 0xc3, 0xe0, 0x46, 0x55, 0xf0, 0xba, 0x4b);
#else
DEFINE_GUID(CLSID_UnityCaptureService,    0x820ef618, 0x58f2, 0x438c, 0xb3, 0xe0, 0xf8, 0x03, 0x31, 0x1e, 0xbc, 0xb8);
DEFINE_GUID(CLSID_UnityCaptureProperties, 0x52dc2dec, 0xae6d, 0x412c, 0xad, 0x14, 0xee, 0x5a, 0xdb, 0x21, 0x18, 0xb5);
#endif
```

Em forma de GUID (como aparece no Registro):

| | Original | Nosso |
|---|---|---|
| Filtro 64 bits | `{5c2cd55c-92ad-4999-8666-912bd3e70010}` | `{41538128-EE05-4B37-92FE-039C222837EE}` |
| Propriedades 64 bits | `{5c2cd55c-92ad-4999-8666-912bd3e70011}` | `{7D748EA2-FD0B-4AF9-84C3-E04655F0BA4B}` |
| Filtro 32 bits | `{5c2cd55c-92ad-4999-8666-912bd3e70020}` | `{820EF618-58F2-438C-B3E0-F803311EBCB8}` |
| Propriedades 32 bits | `{5c2cd55c-92ad-4999-8666-912bd3e70021}` | `{52DC2DEC-AE6D-412C-AD14-EE5ADB2118B5}` |

## O que NÃO muda (e por quê)

- **`shared.inl` (memória compartilhada):** `UnityCapture_Mutx0/Want0/Sent0/Data0` — é o protocolo; o pyvirtualcam abre pelo nome. Trocar quebraria o backend `unitycapture`.
- **Resoluções** (a lista `_media` no fonte, até 4K): as mesmas.
- **Máximo de instâncias** (10, `CaptureDevice1`–`10`): o mesmo.
- **Formato:** RGB 24/32/ARGB, como o original.
- **Cabeçalho de licença MIT** no topo do arquivo: **manter** (a licença exige o aviso em todas as cópias). Ao distribuir a DLL, incluir o texto MIT (ver `README.md` §1).

## Verificação depois de aplicar

1. `git diff --stat` mostra só `Source/UnityCaptureFilter.cpp` alterado.
2. `git diff` mostra só as 2 mudanças acima (nome + 4 GUIDs).
3. Depois de compilar e registrar, o dispositivo aparece como `Contato Visual Virtual Camera` no Zoom/Teams; o CLSID `{41538128-EE05-4B37-92FE-039C222837EE}` aparece em `HKLM\SOFTWARE\Classes\CLSID\` (64 bits).
4. `python validar_camera.py` confirma que o pyvirtualcam abre a câmera pelo nome com backend `unitycapture`.
