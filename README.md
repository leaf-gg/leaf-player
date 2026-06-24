# leaf's Music Player

<p align="center">
  <img width="407" height="650" alt="leaf-player" src="https://github.com/user-attachments/assets/46f86027-ff13-4044-bce9-38b8699716e0" />
</p>

A simple desktop music player built with Rust, [Slint](https://slint.dev) for the UI, and [rodio](https://github.com/RustAudio/rodio) for audio playback.

---

## EN / Purpose

This project was my first contact with Slint. The goal was to explore:

- How Slint structures declarative UI (`.slint` files)
- Integration between Rust and Slint via callbacks and property bindings
- Reading files from the filesystem (directories, metadata, album art)
- Audio manipulation with rodio (play, pause, seek, volume, queue)
- Building a complete desktop application with windowing, events, and timers

### Features

- Audio playback (MP3, FLAC, WAV, OGG)
- Play / Pause
- Next / Previous
- Seek (drag the progress bar)
- Volume control
- Shuffle and Repeat modes
- Album art (auto-looks for `cover.jpg`, `folder.png`, etc. in the song's directory)
- Progress timer

### How to build and run

```bash
git clone https://github.com/your-user/leaf-music-player
cd leaf-music-player
cargo run --release
```

#### Dependencies

- Rust (edition 2024)
- Slint 1.6 (FemtoVG backend, included automatically)
- rodio 0.17 (audio playback via ALSA/CPAL)
- rfd 0.14 (directory picker dialog)

On Linux, you may need ALSA development libraries:

```bash
# Debian/Ubuntu
sudo apt install libasound2-dev

# Fedora
sudo dnf install alsa-lib-devel
```

### How to use

1. Open the player
2. Click the folder button to select a directory with music files
3. Playback starts automatically with the first track
4. Use the bottom controls: navigate, pause, adjust volume, and seek
5. Shuffle and Repeat change the queue behavior

---

## PT-BR / Propósito

Este projeto foi meu primeiro contato com o Slint. O intuito foi explorar:

- Como o Slint estrutura a UI declarativa (arquivos `.slint`)
- Integração entre Rust e Slint via callbacks e bindings de propriedades
- Leitura de arquivos do sistema (diretórios, metadados, capas de álbum)
- Manipulação de áudio com rodio (play, pause, seek, volume, fila)
- Construção de uma aplicação desktop completa com janela, eventos e timer

### Funcionalidades

- Reprodução de áudio (MP3, FLAC, WAV, OGG)
- Play / Pause
- Próxima / Anterior
- Seek (arrastar a barra de progresso)
- Controle de volume
- Modos Shuffle e Repeat
- Capa do álbum (busca automática por `cover.jpg`, `folder.png`, etc. no diretório da música)
- Timer de progresso

### Como compilar e executar

```bash
git clone https://github.com/seu-usuario/leaf-music-player
cd leaf-music-player
cargo run --release
```

#### Dependências

- Rust (edition 2024)
- Slint 1.6 (backend FemtoVG, incluso automaticamente)
- rodio 0.17 (reprodução de áudio via ALSA/CPAL)
- rfd 0.14 (diálogo de seleção de diretório)

No Linux, pode ser necessário instalar as bibliotecas de desenvolvimento do ALSA:

```bash
# Debian/Ubuntu
sudo apt install libasound2-dev

# Fedora
sudo dnf install alsa-lib-devel
```

### Como usar

1. Abra o player
2. Clique no botão da pasta para selecionar um diretório com músicas
3. A reprodução começa automaticamente com a primeira música
4. Use os controles na parte inferior: navegar, pausar, ajustar volume e buscar posição
5. Shuffle e Repeat alteram o comportamento da fila

---

## Project structure / Estrutura do projeto

```
├── Cargo.toml
├── build.rs          # Slint compilation via slint-build / Compilação do .slint
├── ui/
│   └── app.slint     # UI definition (Slint) / Definição da UI
└── src/
    └── main.rs       # Rust logic (audio, state, timer, callbacks)
```

## License / Licença

MIT

## Casiopea?

PT-BR:

“A arte do CASIOPEA mostra que a vida não precisa desacelerar para fazer sentido. Entre trabalho, amor, tarefas e responsabilidades, existe um ritmo próprio — às vezes caótico, às vezes harmônico — que transforma o cotidiano em algo vivo. Assim como no jazz fusion deles, a beleza não está na perfeição, mas na forma como cada momento se encaixa, mesmo em meio à pressa do dia a dia.”

EN:

“The art of CASIOPEA suggests that life doesn’t need to slow down to make sense. Between work, love, responsibilities, and daily tasks, there is its own rhythm — sometimes chaotic, sometimes harmonious — that turns everyday life into something alive. Just like in their jazz fusion, beauty is not in perfection, but in how each moment fits together, even in the rush of everyday life.”
