# Horizon Ultimine

## 1.1.0 — WebAssembly (2026-12-24)

### English

- Ported the Rust mod to WebAssembly. The game runs the packaged code in a sandbox without a native build on the player's machine.
- Preserved all six mining modes, the selection outline, block counter, configurable keys, F8 settings and the 512-block maximum.
- Kept the same mod ID. Use only one edition per instance. Manual WASM installs go in `horizon-mods/`.
- Tested the 1.1.0 WASM package in single-player on game 26.4.1, including all six modes and a 512-block selection.

### Português

- O mod em Rust passou a usar WebAssembly. O jogo executa o pacote em ambiente isolado e dispensa a compilação nativa no computador do jogador.
- Mantidos os seis modos, o contorno, o contador, as teclas configuráveis, o menu F8 e o limite de 512 blocos.
- O ID permanece o mesmo. Use uma edição por instância. Na instalação manual, coloque o pacote WASM em `horizon-mods/`.
- O teste do pacote WASM 1.1.0 no modo solo do jogo 26.4.1 incluiu os seis modos e uma seleção de 512 blocos.

## [1.0.0](https://github.com/MibG1/horizon-ultimine/releases/tag/v1.0.0) — 2026-12-15

First native release for game 26.3. Includes batch mining, bare-hand and tool support, hunger and durability costs, Fortune, Silk Touch and centralized drops.

Primeira versão nativa para o jogo 26.3. Inclui mineração em lotes, suporte à mão vazia e a ferramentas, consumo de fome e durabilidade, Fortuna, Toque Suave e coleta centralizada.
