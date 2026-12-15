\# Horizon Ultimine



A native vein mining mod for Horizon, written in Rust and inspired by FTB Ultimine.



\*\*Version:\*\* 1.0.0  

\*\*Game version:\*\* 26.3  

\*\*Developer:\*\* MibG1  

\*\*License:\*\* MIT



\## Features



\- Six mining modes.

\- White block selection outlines.

\- Real-time block counter.

\- Configurable mining limit from 1 to 512 blocks.

\- Customizable keybindings.

\- Persistent configuration.

\- Optimized mining with up to 32 blocks per tick.

\- Centralized item and XP drops.

\- Bare-hand mining support.

\- Hunger and tool durability consumption.

\- Vanilla drop and enchantment mechanics.



\## Mining Modes



| Mode | Description |

|---|---|

| Shapeless | Connected blocks of the same type. |

| Small Tunnel | Straight 1×1 tunnel. |

| Small Square | Single-layer 3×3 area. |

| Large Square | 3×3 tunnel with configurable depth limit. |

| Escape Tunnel | Upward diagonal mining. |

| Mining Tunnel | Downward diagonal mining. |



\## Controls



| Key | Action |

|---|---|

| Grave Accent (`) | Activate Ultimine |

| Shift + Ultimine + Mouse Scroll | Switch mining modes |

| F8 | Open settings |



Keybindings can be customized in the game controls.



\## Compatibility



\- Horizon API 0.2

\- Game version 26.3

\- Native Rust mod

\- Horizon revision: `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`

\- Mixins revision: `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`

\- Tested on Windows 11.



\## Installation — Windows



1\. Install or update Horizon Launcher.

2\. Create a Horizon instance.

3\. Download the source code from GitHub and extract it.

4\. Open PowerShell inside the extracted folder.

5\. Run:



```powershell

\& "$env:LOCALAPPDATA\\Programs\\Horizon Launcher\\horizon-launcher.exe" native-build . --instance "Horizon" --trust-native-code

```



Replace `Horizon` with your instance name.



6\. Wait for the compilation to finish.

7\. Launch the compiled version through Horizon Launcher.



If the launcher starts the unmodified game, run:



```powershell

\& "$env:LOCALAPPDATA\\Programs\\Horizon Launcher\\horizon-launcher.exe" play --instance "Horizon" --version "BUILD\_ID"

```



Replace `BUILD\_ID` with the native build identifier printed after compilation.



\### Downloads



https://github.com/MibG1/horizon-ultimine/releases



\### Important Notes



\- Native mods run outside a sandbox. Only install native code from trusted sources.

\- The launcher uses its own Rust toolchain.

\- The source-based installation has been successfully tested in a separate Horizon instance using cached SDK tools.

\- Direct installation of the `.hmod` package has not yet been verified.

\- Compatibility with future Horizon updates is not guaranteed.



\---



\## Português — Brasil



Horizon Ultimine é um mod nativo de mineração em massa para Horizon, desenvolvido em Rust e inspirado no FTB Ultimine.



\### Funcionalidades



\- Seis modos de mineração.

\- Contorno branco e contador de blocos.

\- Limite configurável de 1 a 512 blocos.

\- Teclas personalizáveis.

\- Configurações salvas automaticamente.

\- Mineração otimizada em lotes de até 32 blocos por tick.

\- Drops e experiência concentrados.

\- Mineração com a mão vazia.

\- Consumo de fome e durabilidade.

\- Respeito às regras originais de drops e encantamentos.



\### Controles



\- Crase: ativar Ultimine.

\- Shift + Ultimine + Scroll: trocar modo.

\- F8: abrir configurações.



\### Instalação — Windows



1\. Instale ou atualize o Horizon Launcher.

2\. Crie uma instância do Horizon.

3\. Baixe o código-fonte pelo GitHub e extraia o arquivo.

4\. Abra o PowerShell dentro da pasta extraída.

5\. Execute:



```powershell

\& "$env:LOCALAPPDATA\\Programs\\Horizon Launcher\\horizon-launcher.exe" native-build . --instance "Horizon" --trust-native-code

```



Substitua `Horizon` pelo nome da sua instância.



6\. Aguarde a compilação.

7\. Inicie a versão compilada pelo Horizon Launcher.



Caso o Launcher abra o jogo sem o mod, execute:



```powershell

\& "$env:LOCALAPPDATA\\Programs\\Horizon Launcher\\horizon-launcher.exe" play --instance "Horizon" --version "BUILD\_ID"

```



Substitua `BUILD\_ID` pelo identificador da versão nativa informado após a compilação.



\### Downloads



https://github.com/MibG1/horizon-ultimine/releases



\### Observações importantes



\- Mods nativos executam código sem isolamento. Instale apenas mods de fontes confiáveis.

\- O Launcher utiliza sua própria ferramenta de compilação Rust.

\- A instalação pelo código-fonte foi testada com sucesso em uma instância separada, utilizando ferramentas do SDK em cache.

\- A instalação direta pelo arquivo `.hmod` ainda não foi validada.

\- A compatibilidade com futuras atualizações do Horizon não é garantida.



\---



\## Credits



\- MibG1 — Developer.

\- Horizon Team — Modding API and platform.

\- FTB Ultimine — Original gameplay inspiration.



This is an independent project and is not officially affiliated with FTB.



\## License



This project is licensed under the MIT License. See the LICENSE file for details.

