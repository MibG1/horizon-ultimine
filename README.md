# Horizon Ultimine

**1.1.0 · WebAssembly · Horizon API 0.2 · MIT · MibG1**

[English](#english) · [Português](#português) · [Releases](https://github.com/MibG1/horizon-ultimine/releases) · [Changelog](CHANGELOG.md)

## English

Hold the Ultimine key (grave accent by default) while mining. The white outline and counter show which blocks you will break. Hold **Shift + Ultimine** and scroll to switch modes. Press **F8** to enter a limit from 1 to 512 blocks. You can rebind the activation key in Controls.

| Mode | Selection |
| --- | --- |
| Shapeless | Connected blocks of the same type |
| Small Tunnel | Straight 1×1 passage |
| Small Square | One 3×3 layer |
| Large Square | Repeated 3×3 layers up to the total block limit |
| Escape Tunnel | Ascending staircase |
| Mining Tunnel | Descending staircase |

The limit counts blocks across the whole selection. For example, 36 blocks allow four complete 3×3 layers in solid terrain. Mining runs in batches of up to 32 blocks per tick. Both bare hands and tools consume hunger. Tools also lose durability. Normal harvest requirements still apply, so breaking stone by hand yields no cobblestone. Drops and XP gather at the starting point.

### Install the WASM package

1. Close the game. Use a separate Horizon instance for testing. The native and WASM editions share the ID `horizon_ultimine`. Keep only one edition active per instance.
2. Place the WASM `.hmod` in the instance's `horizon-mods/` folder beside the game's `options.txt`.
3. In `horizon-mods.txt` beside `options.txt`, add or update the line `mod.horizon_ultimine:true`. Keep other entries intact.
4. Launch the instance and check **Mods** for Horizon Ultimine. Try F8 in a new single-player world.

The game runs the packaged WebAssembly in a sandbox. Players can use the package without installing Rust. To build from source with the Horizon development tools, run the following from the WASM project root.

```powershell
cargo horizon-mod build --wasm
cargo horizon-mod check .\target\horizon-mod\horizon_ultimine.hmod
```

The experimental WASM build (0.1.0) was tested on Windows 11 with game 26.4.1 and launcher 0.2.124. The SDK revision is pinned in Cargo.toml (7ec3f5b). Multiplayer remains unverified. Check server rules and ask permission before playing online. Anti-cheat systems may flag mass mining.

## Português

Segure a tecla do Ultimine (crase por padrão) enquanto minera. O contorno branco mostra a seleção e o contador indica quantos blocos serão quebrados. Segure **Shift + Ultimine** e gire a roda do mouse para trocar de modo. Pressione **F8** para digitar um limite de 1 a 512 blocos. Você pode trocar a tecla de ativação em Controles.

| Modo | Seleção |
| --- | --- |
| Shapeless | Blocos conectados do mesmo tipo |
| Small Tunnel | Túnel reto de 1×1 |
| Small Square | Uma camada de 3×3 |
| Large Square | Camadas de 3×3 até o limite total de blocos |
| Escape Tunnel | Escada para cima |
| Mining Tunnel | Escada para baixo |

O limite vale para a seleção inteira. Por exemplo, 36 blocos permitem quatro camadas completas de 3×3 em terreno sólido. O mod quebra até 32 blocos por tick. Minerar com a mão vazia ou com ferramenta consome fome. As ferramentas também perdem durabilidade. As regras de coleta continuam valendo. Quebrar pedra com a mão, por exemplo, não rende pedregulho. Os itens e a experiência se concentram no ponto inicial.

### Instalação do pacote WASM

1. Feche o jogo. Use uma instância separada para testar. As versões nativa e WASM usam o mesmo ID `horizon_ultimine`. Mantenha apenas uma delas ativa por instância.
2. Coloque o `.hmod` WASM na subpasta `horizon-mods/` da pasta da instância que contém o arquivo `options.txt`.
3. Em `horizon-mods.txt`, ao lado de `options.txt`, adicione ou atualize a linha `mod.horizon_ultimine:true`. Preserve as outras entradas.
4. Abra a instância, confira se Horizon Ultimine aparece em **Mods** e teste o F8 em um mundo novo no modo solo.

O jogo executa o WebAssembly em ambiente isolado. Quem usa o pacote pronto pode jogar sem instalar Rust. Para compilar a partir do código-fonte, execute os dois comandos da seção em inglês na raiz do projeto WASM com as ferramentas de desenvolvimento do Horizon.

A versão experimental WASM (0.1.0) foi testada no Windows 11 com o jogo 26.4.1 e o launcher 0.2.124. O Cargo.toml fixa a revisão do SDK em 7ec3f5b. O multiplayer ainda não foi validado. Confira as regras do servidor e peça autorização antes de jogar online. Sistemas antitrapaça podem sinalizar a mineração em massa.

## Credits / Créditos

Developed by MibG1 using the Horizon API. Independent project inspired by FTB Ultimine, with no official FTB affiliation. [MIT License](LICENSE).
