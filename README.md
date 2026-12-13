# Benevol Optimizer

Otimizador de Windows para jogos, com a mesma cara do Benevol launcher.
Feito em **Tauri 2** (Rust + WebView2): executável de poucos MB e bem menos RAM que um app Electron.

![Painel](docs/painel.jpg)

| | |
| --- | --- |
| ![Ajustes](docs/ajustes.jpg) | ![Modo Jogo](docs/modo-jogo.jpg) |
| ![Memória](docs/memoria.jpg) | ![Rede](docs/rede.jpg) |
| ![Limpeza](docs/limpeza.jpg) | |

## O que ele faz

| Aba | Funções |
| --- | --- |
| **Painel** | CPU, GPU, RAM ao vivo (com cache em espera), discos, timer, tempo ligado. Placar de ajustes recomendados e botão **Otimizar tudo**. |
| **Ajustes** | 27 ajustes de registro em 5 categorias (jogos, entrada, rede, sistema, privacidade). Cada um mostra se está ligado de verdade, lendo o registro. |
| **Jogos** | Lê a biblioteca do Benevol (`%APPDATA%\Benevol\config.json`) com as capas. Por jogo: CPU em prioridade alta, sempre na GPU dedicada e tela cheia exclusiva. |
| **Ferramentas** | Timer de 0,5 ms / 1 ms, limpeza da RAM em espera (manual e automática), plano de energia **Benevol Performance**, limpeza de temporários e caches de shader, iniciar com o Windows na bandeja. |
| **Apps** | Instala apps pelo `winget` (DirectX, Visual C++, Steam, Discord…) e ajusta o Discord. |

### Desfazer
Antes da primeira mudança de cada ajuste, o valor antigo vai para
`%LOCALAPPDATA%\BenevolOptimizer\rollback.json`. Desligar o ajuste restaura esse valor.
Se o ajuste já estava ligado por outro programa, desligar volta ao padrão do Windows.
Também tem o botão de ponto de restauração no Painel.

## Trocar nome e marca

| O quê | Onde |
| --- | --- |
| Nome do app e da janela | `src-tauri/tauri.conf.json` (`productName`, `title`, `identifier`) e `package.json` |
| Letra do emblema | `ui/index.html`, `<span class="emblem">B</span>` |
| Cores | `ui/styles.css`, bloco `:root` (`--green` é a cor de destaque) |
| Ícone | troque `src-tauri/icons/source.png` e rode `npx tauri icon src-tauri/icons/source.png -o src-tauri/icons` |
| Nome do plano de energia | `PLAN_NAME` em `src-tauri/src/tools.rs` |
| Nome na tarefa de início | `TASK` em `src-tauri/src/tools.rs` |
| Lista de ajustes | `src-tauri/tweaks.json` (número = DWORD, texto = REG_SZ, `null` = apagar o valor) |
| Lista de apps | `APPS` em `ui/app.js` (ids do winget) |

## Compilar

```powershell
cd BenevolOptimizer
npm install
npm run build        # gera src-tauri\target\release\benevol-optimizer.exe
npm run installer    # gera o instalador .exe (NSIS) em src-tauri\target\release\bundle\nsis
```

O app pede administrador ao abrir (precisa para mexer no registro do sistema, energia e RAM).
Para um build de teste que abre sem pedir: `$env:BENEVOL_NO_ADMIN=1; npm run build`.

Para ver só a interface no navegador, com dados falsos: sirva a pasta `ui` (por exemplo
`python -m http.server -d ui`). O `ui/mock.js` só age quando o app não está rodando dentro do Tauri.

## Estrutura

```
ui/                 interface (HTML, CSS, JS puro, sem framework)
src-tauri/
  tweaks.json       lista de ajustes (embutida no exe)
  manifest.xml      pede administrador
  src/main.rs       comandos, bandeja, janela
  src/tweaks.rs     aplicar/desfazer com rollback
  src/reg.rs        registro do Windows
  src/system.rs     informações do PC (registro + API, sem WMI)
  src/tools.rs      timer, RAM, energia, limpeza, ponto de restauração, início com o Windows
  src/games.rs      ajustes por jogo
  src/apps.rs       winget e Discord
```

## Novidades da 1.1

- **Ajustes:** 71 ajustes em 10 categorias, com níveis **Padrão**, **Máximo** e **Personalizado**. Há também "Extras avançados" (nunca entram nos níveis), uma lista "Não se aplicam a este PC" com o motivo de cada um, filtro Ligados/Desligados e "Desfazer categoria". Ajustes podem rodar comandos (`bcdedit`, `powercfg`, `MMAgent`), além de mexer no registro, sempre com volta.
- **Painel:** CPU, memória, ping e timer ao vivo com gráfico, ações rápidas e histórico das otimizações (`history.json`).
- **Modo Jogo:** percebe quando um jogo da lista abre. Durante a partida pode aplicar prioridade alta, o plano Benevol Performance, timer de 0,5 ms, liberar RAM, reduzir a memória dos outros programas e pôr os launchers em prioridade baixa. Tudo volta quando o jogo fecha.
- **Memória:** medidor, gráfico de 2 minutos, "Liberar" e "Liberar mais", liberação automática e os programas que mais usam RAM.
- **Rede:** o caminho da conexão com o ping de cada ponto, teste de 8 servidores DNS, troca de DNS com volta ("Voltar ao DNS de antes" e automático) e limpeza do cache de DNS e ARP.
- **Limpeza:** 12 itens (miniaturas, Prefetch, Lixeira, DNS, caches de launchers e navegadores…) e limpeza automática por intervalo. Também gerencia os programas que abrem com o Windows (igual ao Gerenciador de Tarefas) e remove apps de fábrica.
- **Ferramentas:** teste de precisão do Sleep e histórico completo.
- **Apps:** ajustes de Chrome, Brave e Edge (só aparecem se o navegador estiver instalado).
