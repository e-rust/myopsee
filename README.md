# Myopsee

Um VMS livre em Rust para substituir o ICSee e o Yoosee: grava câmeras RTSP e
DVRIP, detecta eventos, controla PTZ e assiste no Windows e no Android.

*Enxerga melhor que os apps que ele substitui.*

```
shared/   vms-core: a biblioteca comum ao servidor e ao app
server/   vmsserver: grava as câmeras, publica em RTSP, serve a API do app
client/   o app (Windows e Android), feito na IDE do Aylis
```

## Pacotes

```
build-dist.bat
```

Gera `dist\windows-servidor\` com o `vmsserver.exe`, as DLLs do FFmpeg, o ONNX
Runtime, o runtime do VC++ que essas DLLs usam, o modelo `yolo26s.onnx` e um
`LEIA-ME.txt`. As DLLs e o modelo vêm de `server\runtime\`. O executável leva o
runtime do C embutido (`.cargo\config.toml`) e não precisa do Visual C++
Redistributable.

O app é publicado pela IDE do Aylis (veja **App**).

## O que é compartilhado (`shared/`)

Tudo o que o servidor e o app fazem igual mora uma vez só:

- formato `.vms` (header, blocos, índice, rodapé, sidecar `.vms.idx`), leitor e gravador;
- RTSP cliente, RTP, SDP, depacketizadores (H.264, H.265, MJPEG, AAC, G.711…);
- DVRIP (Sofia): sessão de mídia, sessão só de comando, PTZ, fala (OPTalk);
- ONVIF (PTZ por SOAP com WS-Security);
- sessão de câmera e supervisor com reconexão e escolha de caminho (LAN/tailnet);
- anel do ao vivo em memória e o fragmento de `/api/live`;
- atendimento de `/api/ptz` e `/api/fala` (DVRIP pela sessão viva, senão ONVIF);
- servidor/cliente HTTP mínimo, leitura do cadastro de câmeras em JSON;
- o FFmpeg (decodificação e miniaturas).

## vmsserver

```
cargo run --release -p vmsserver [caminho\vmsserver.json]
```

- O banco (`vmsserver.db`, SQLite) fica **ao lado do executável**. Na primeira
  subida o `vmsserver.json` é importado uma vez; depois vale o banco, editado
  pelo app (Câmeras do servidor, Parâmetros, Detecção de movimento).
- Uma porta só (`rtspPort`, 8554): RTSP para players (`rtsp://host:8554/live/<câmera>`)
  e HTTP para a API do app (`http://host:8554/api/...`). Não há interface web.
- Autenticação: instalação nova só aceita o próprio computador até definir a
  senha pelo app rodando nele (Parâmetros → Senha do servidor; PBKDF2-SHA256).
  Depois o app entra com Basic em cada pedido.
- Caminhos relativos (`storageDir`, `analytics.modelPath`) resolvem a partir do
  executável, não do diretório de trabalho (serviço do Windows roda em System32).
- Webcam do computador do servidor (só no Windows): cadastre a câmera com o
  endereço `webcam://<nome>` (`/api/webcams` lista os nomes; `webcam://0` é a
  primeira). Opcionais: `?w=1280&h=720&fps=15&kbps=1500&mic=<microfone>`. O
  Media Foundation captura e o codificador H.264 do Windows comprime
  (`server/src/webcam.rs`); daí em diante é uma câmera como as outras. Se o
  Media Foundation não abre a webcam (drivers antigos), vai pelo DirectShow;
  `api=ds` força esse caminho. O som
  vem do microfone com o nome da webcam (senão o primeiro; `mic=-` desliga) e
  vai em G.711 A-law a 8 kHz, o que o app toca.
- Miniaturas (`/api/thumb`) e análise de movimento precisam das DLLs do FFmpeg
  (`avcodec-61.dll`, `avutil-59.dll`, `swscale-8.dll`) ao lado do exe; sem elas
  o servidor sobe igual, sem esses recursos.
- Detecção de objetos (YOLO em ONNX): `analytics.modelPath` aponta o `.onnx`
  (YOLO26 end-to-end, YOLOv8/11 ou YOLOv5) e `analytics.onnxDll` o
  `onnxruntime.dll` (com o runtime do VC++ na mesma pasta). Sem um dos dois a
  análise segue só com movimento. `analytics.classes` filtra os rótulos.
- Zonas ignoradas pelo movimento, por câmera (árvore ao vento, lâmpada com
  insetos): marcadas no app (Detecção de movimento → Marcar zonas ignoradas),
  guardadas em `analytics.zones.<câmera>` e servidas por `/api/motion/zones`.

## App

Abra `client\Myopsee.aylisproj` na IDE do Aylis. Os forms ficam em
`client\forms`, o código dos eventos em `client\rust` e o núcleo (cadastro,
servidores, ao vivo e o roteador que fala com o vmsserver) em `client\core`.
Executar e Publicar (Windows ou Android) saem da IDE; os pacotes vão para
`client\dist`.

- Cadastro em `Documentos\cameras.json` e `Documentos\servers.json`;
  `MYOPSEE_DATA_DIR` troca a pasta.
- Ao vivo das câmeras cadastradas no app ou pelo vmsserver; gravações com a
  linha do tempo (arrasto, pinça e a faixa de miniaturas) e velocidades de 1x a
  16x; eventos; PTZ e fala.
- "Sempre à frente" só existe no Windows.

## Testes

```
cargo test --workspace
```

Os testes incluem câmeras falsas de verdade (RTSP e DVRIP em sockets locais),
o servidor RTSP tocado pelo cliente do próprio projeto, e a API inteira.

Fora da suíte padrão, a detecção com o modelo de verdade:

```
set VMS_TEST_BIN=pasta com onnxruntime.dll, o .onnx e as DLLs do FFmpeg
set VMS_TEST_IMG=uma foto .jpg com pessoas
cargo test --release -p vmsserver -- --ignored modelo_de_verdade
```

## Licença

MIT (veja `LICENSE`).
