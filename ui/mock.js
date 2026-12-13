/* Só para ver a interface num navegador comum: dentro do app o Tauri já define __TAURI__. */
if (!window.__TAURI__) {
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const tw = [["win32-priority","cpu","Prioridade para a janela em primeiro plano","on",1,0,0,"seguro",0],["mmcss-games","cpu","Prioridade de jogos (MMCSS)","off",1,0,0,"seguro",0],["system-responsiveness","cpu","Menos CPU reservada para segundo plano","off",1,0,0,"seguro",0],["power-throttling-off","cpu","Sem limitação de energia em segundo plano","on",1,0,0,"seguro",0],["dynamic-tick-off","cpu","Desligar o tick dinâmico","on",0,1,0,"seguro",1],["memory-compression-off","cpu","Desligar a compressão de memória","off",0,1,0,"seguro",1],["hags","gpu","Agendamento de GPU por hardware","on",1,0,0,"seguro",1],["windowed-opt","gpu","Otimização para jogos em janela","off",1,0,0,"seguro",0],["game-dvr-off","gpu","Desligar gravação em segundo plano (Game DVR)","off",1,0,0,"seguro",0],["tdr-delay","gpu","Mais tempo antes de reiniciar o driver de vídeo","on",0,1,0,"seguro",1],["fse-off","gpu","Tela cheia exclusiva de verdade","off",0,0,1,"moderado",0],["mpo-off","gpu","Desligar Multiplane Overlay (MPO)","off",0,0,1,"arriscado",1],["mouse-accel-off","entrada","Mira sem aceleração do mouse","off",1,0,0,"seguro",0],["usb-suspend-off","entrada","USB sempre ativo","on",1,0,0,"seguro",0],["sticky-keys-off","entrada","Sem teclas de aderência no meio do jogo","on",1,0,0,"seguro",0],["menu-delay","entrada","Menus sem atraso","on",1,0,0,"seguro",0],["foreground-lock","entrada","Foco imediato na janela nova","off",0,1,0,"seguro",0],["keyboard-repeat","entrada","Repetição de tecla mais rápida","on",0,1,0,"seguro",0],["input-queue","entrada","Fila de entrada menor","off",0,0,1,"moderado",1],["game-mode","visual","Modo de Jogo do Windows","on",1,0,0,"seguro",0],["visual-fx","visual","Efeitos visuais: desempenho","off",0,1,0,"seguro",0],["transparency-off","visual","Sem transparência no Windows","on",0,0,0,"seguro",0],["widgets-off","visual","Sem Widgets","off",1,0,0,"seguro",0],["background-apps-off","visual","Apps da loja sem rodar em segundo plano","off",1,0,0,"seguro",0],["network-throttling-off","rede","Sem limite de rede durante mídia","on",1,0,0,"seguro",0],["nagle-off","rede","Pacotes enviados na hora (sem Nagle)","on",1,0,0,"seguro",0],["nic-power-off","rede","Placa de rede sem economia de energia","off",0,1,0,"seguro",1],["delivery-optimization-off","rede","Não enviar atualizações para outros PCs","on",1,0,0,"seguro",0],["nic-irq-off","rede","Sem moderação de interrupções na placa de rede","off",0,0,1,"moderado",1],["prefetch-off","armazenamento","Sem Prefetch em SSD","on",0,1,0,"seguro",0],["ntfs-last-access-off","armazenamento","Não gravar data de último acesso","off",0,1,0,"seguro",1],["hibernation-off","armazenamento","Desligar hibernação","on",0,1,0,"seguro",0],["long-paths","armazenamento","Caminhos longos","off",0,0,0,"seguro",0],["search-index-off","armazenamento","Desligar indexação da pesquisa","off",0,0,1,"moderado",0],["sysmain-off","armazenamento","Desligar SysMain (Superfetch)","off",0,0,1,"moderado",0],["fast-startup-off","sistema","Desligar inicialização rápida","on",1,0,0,"seguro",0],["global-timer","sistema","Timer preciso mesmo minimizado","off",1,0,0,"seguro",1],["wait-to-kill","sistema","Desligar o PC mais rápido","on",0,1,0,"seguro",0],["no-driver-updates","sistema","Windows Update não troca drivers","off",0,1,0,"seguro",0],["no-auto-reboot","sistema","Sem reinício automático por atualização","on",0,1,0,"seguro",0],["error-reporting-off","sistema","Sem relatório de erros","on",0,1,0,"seguro",0],["maps-broker-off","sistema","Sem serviço de mapas offline","off",0,1,0,"seguro",0],["fax-off","sistema","Sem serviço de fax","on",0,1,0,"seguro",0],["insider-off","sistema","Sem serviço do Windows Insider","on",0,1,0,"seguro",0],["spooler-off","sistema","Desligar o spooler de impressão","off",0,0,1,"moderado",0],["xbox-services-off","sistema","Desligar serviços do Xbox","na",0,0,1,"arriscado",0],["telemetry-off","privacidade","Telemetria no mínimo","on",1,0,0,"seguro",0],["ads-id-off","privacidade","Sem ID de publicidade","on",1,0,0,"seguro",0],["copilot-off","privacidade","Sem Copilot","on",1,0,0,"seguro",0],["recall-off","privacidade","Sem Recall","off",0,1,0,"seguro",0],["web-search-off","privacidade","Pesquisa do Iniciar só no PC","off",1,0,0,"seguro",0],["suggestions-off","privacidade","Sem dicas, sugestões e apps instalados sozinhos","on",1,0,0,"seguro",0],["lockscreen-ads-off","privacidade","Tela de bloqueio sem anúncios","off",0,1,0,"seguro",0],["activity-history-off","privacidade","Sem histórico de atividades","on",0,1,0,"seguro",0],["typing-data-off","privacidade","Sem coleta de digitação e escrita","on",0,1,0,"seguro",0],["tailored-off","privacidade","Sem experiências personalizadas","off",0,1,0,"seguro",0],["location-off","privacidade","Desligar localização","off",0,0,0,"seguro",0],["nvidia-telemetry-off","privacidade","Sem telemetria da NVIDIA","na",0,1,0,"seguro",0],["end-task","experiencia","\"Finalizar tarefa\" na barra de tarefas","on",0,1,0,"seguro",0],["aero-shake-off","experiencia","Sem Aero Shake","on",0,1,0,"seguro",0],["snap-flyout-off","experiencia","Sem sugestões de Snap Layout","on",0,0,0,"seguro",0],["taskbar-left","experiencia","Barra de tarefas à esquerda","on",0,0,0,"seguro",0],["taskbar-chat-off","experiencia","Sem botão de Chat/Teams","on",0,1,0,"seguro",0],["search-icon","experiencia","Pesquisa da barra só como ícone","on",0,0,0,"seguro",0],["explorer-this-pc","experiencia","Explorador abre em \"Este PC\"","on",0,0,0,"seguro",0],["file-extensions","experiencia","Mostrar extensões de arquivo","on",0,1,0,"seguro",0],["hidden-files","experiencia","Mostrar arquivos ocultos","off",0,0,0,"seguro",0],["clock-seconds","experiencia","Segundos no relógio","on",0,0,0,"seguro",0],["chrome-tune","apps","Chrome: sem rodar fechado e sem métricas","off",0,0,0,"seguro",0],["brave-tune","apps","Brave: sem rodar fechado e sem métricas","on",0,0,0,"seguro",0],["edge-tune","apps","Edge: sem pré-carregar com o Windows","on",0,0,0,"seguro",0]].map(([id, cat, title, state, rec, max, adv, risk, reboot]) => ({ id, cat, title, desc: "Descrição do ajuste para a pré-visualização.", state, rec: !!rec, max: !!max, adv: !!adv, reboot: !!reboot, risk, app: null, why: state === "na" ? "O serviço não existe nesta versão do Windows." : "", backup: state === "on" }));
  let timer = 0;
  const api = {
    sys_info: { cpu: "AMD Ryzen 7 9800X3D 8-Core Processor", threads: 16, gpus: [{ name: "NVIDIA GeForce RTX 5060", driver: "32.0.16.1088" }, { name: "AMD Radeon(TM) Graphics", driver: "32.0.21030.2001" }], board: "MSI PRO B840M-B", os: "Windows 11 Pro", build: "25H2 · build 26300.1", ram_total: 16 * 1024 ** 3, admin: true, disks: [{ letter: "C:", total: 238e9, free: 75e9 }, { letter: "D:", total: 223e9, free: 14e9 }] },
    sys_live: () => ({ ram_total: 16 * 1024 ** 3, ram_avail: 7.2 * 1024 ** 3, ram_load: 55, standby: 4.1 * 1024 ** 3, uptime_s: 52000, timer_ms: timer ? timer / 10000 : 15.625 }),
    tweaks_list: () => tw,
    tweak_set: ({ id, on }) => { const t = tw.find((x) => x.id === id); t.state = on ? "on" : "off"; t.backup = on; return { ...t }; },
    tweaks_batch: ({ ids, on }) => { ids.forEach((id) => { const t = tw.find((x) => x.id === id); t.state = on ? "on" : "off"; t.backup = on; }); return {}; },
    timer_info: () => ({ min_ms: 0.5, max_ms: 15.625, current_ms: timer ? timer / 10000 : 15.625, requested: timer }),
    timer_set: ({ value }) => { timer = value; return api.timer_info(); },
    ram_purge: 3.2 * 1024 ** 3,
    settings_get: { timer: 0, auto_purge: false, purge_below_mb: 1024, extra_games: [] },
    auto_purge_set: ({ on, belowMb }) => ({ timer, auto_purge: on, purge_below_mb: belowMb, extra_games: [] }),
    autostart_get: false, autostart_set: ({ on }) => on,
    power_plans: [{ guid: "1", name: "Benevol Performance", active: true }, { guid: "381b4222-f694-41f0-9685-ff5bb260df2e", name: "Equilibrado", active: false }],
    power_create: () => api.power_plans, power_set: () => api.power_plans,
    clean_scan: [
      { id: "temp", group: "sistema", title: "Arquivos temporários", desc: "Sua pasta TEMP e a do Windows.", bytes: 1.4e9, warn: false },
      { id: "thumbs", group: "sistema", title: "Miniaturas e ícones", desc: "O Explorador recria.", bytes: 90e6, warn: false },
      { id: "recycle", group: "sistema", title: "Lixeira", desc: "Não tem volta.", bytes: 4e8, warn: false },
      { id: "dns", group: "sistema", title: "Cache de DNS", desc: "Esquece os endereços guardados.", bytes: 0, warn: false },
      { id: "shader-nvidia", group: "jogos", title: "Cache de shaders da NVIDIA", desc: "Pode ficar enorme.", bytes: 21e9, warn: true },
      { id: "launchers", group: "jogos", title: "Cache de launchers e apps", desc: "Steam, Epic, Discord.", bytes: 444e6, warn: false },
      { id: "browsers", group: "navegadores", title: "Cache dos navegadores", desc: "Chrome, Edge, Brave.", bytes: 610e6, warn: false },
    ],
    clean_run: 2.2e9,
    restore_point: "Ponto de restauração criado.",
    games_list: [
      { title: "Jogo de exemplo", exe: "C:\\Jogos\\Exemplo\\Exemplo.exe", from_launcher: true, cover: null, supported: true, cpu_high: true, gpu_high: true, fso_off: false },
      { title: "Roblox Player", exe: "C:\\Users\\x\\Desktop\\Roblox Player.lnk", from_launcher: true, cover: null, supported: false, cpu_high: false, gpu_high: false, fso_off: false },
      { title: "DRAGON BALL FighterZ", exe: "C:\\jogos\\DBFZ.exe", from_launcher: true, cover: null, supported: true, cpu_high: false, gpu_high: false, fso_off: false },
    ],
    game_set: null,
    apps_installed: "Steam Valve.Steam\nDiscord Discord.Discord\n7-Zip 7zip.7zip\nGoogle Chrome Google.Chrome",
    app_install: "Instalado.",
    discord_get: { found: true, running: false, hw_accel: true, open_on_startup: true, skip_updates: false },
    discord_set: ({ key, on }) => ({ ...api.discord_get, [key]: on }),
    app_close: false,
    cpu_now: () => 8 + Math.random() * 20,
    ping_now: () => Math.round(9 + Math.random() * 6),
    history: [
      { t: Date.now() / 1000 - 120, kind: "memoria", text: "Memória liberada", bytes: 1.3e9 },
      { t: Date.now() / 1000 - 3600, kind: "limpeza", text: "Limpeza de 6 itens", bytes: 2.1e9 },
      { t: Date.now() / 1000 - 7200, kind: "jogo", text: "Modo Jogo desligado: Jogo de exemplo (54 min)", bytes: 0 },
      { t: Date.now() / 1000 - 90000, kind: "ajuste", text: "Nível Padrão aplicado (24)", bytes: 0 },
    ],
    ram_top: [["chrome", 9, 2.1e9], ["Discord", 5, 6.4e8], ["steamwebhelper", 7, 5.2e8], ["explorer", 1, 2.1e8], ["MsMpEng", 1, 1.8e8], ["benevol-optimizer", 1, 3e7]].map(([name, count, bytes]) => ({ name, count, bytes })),
    auto_clean_set: ({ minutes }) => ({ ...api.settings_get, auto_clean_min: minutes }),
    gamemode_get: { config: { enabled: true, priority: true, plan: true, timer: true, purge: true, trim: false, lower_bg: false }, playing: null, last: { game: "Jogo de exemplo", start: 0, secs: 3240, actions: ["Prioridade alta para o jogo", "Plano Benevol Performance", "RAM em espera liberada"], freed: 1.6e9 } },
    gamemode_set: ({ config }) => ({ ...api.gamemode_get, config }),
    net_route: { conn: { idx: 12, alias: "Ethernet", desc: "Realtek PCIe 2.5GbE Family Controller", ip: "192.168.0.10", gw: "192.168.0.1", dns: ["1.1.1.1", "8.8.8.8"], speed: "1 Gbps", manual: true }, gw_ms: 1, dns_ms: 9, net_ms: 10 },
    dns_bench: [["cloudflare", "Cloudflare", 9, true], ["google", "Google", 14], ["controld", "Control D", 17], ["quad9", "Quad9", 22], ["opendns", "OpenDNS", 31], ["adguard", "AdGuard", 48], ["level3", "Level3", 120], ["cleanbrowsing", "CleanBrowsing", null]].map(([id, name, ms, current]) => ({ id, name, note: "Servidor público.", servers: ["1.1.1.1", "1.0.0.1"], ms, lost: 0, current: !!current })),
    dns_set: () => api.net_route, dns_has_prior: false, net_flush: null,
    startup_list: [["Discord", "Usuário", true], ["Steam", "Usuário", true], ["Benevol", "Usuário", true], ["OneDrive", "Usuário", false], ["RtkAudUService", "Todos os usuários", true]].map(([name, scope, enabled], i) => ({ id: String(i), name, scope, enabled, command: `"C:\\Program Files\\${name}\\${name}.exe" --minimized` })),
    startup_set: () => api.startup_list,
    appx_list: [["king.com.*", "Candy Crush e jogos da King", false], ["Microsoft.BingWeather", "Clima", true], ["Clipchamp.Clipchamp", "Clipchamp", true], ["Microsoft.XboxGamingOverlay", "Xbox Game Bar", true, true]].map(([pkg, name, installed, warn]) => ({ pkg, name, desc: "App de fábrica.", installed, warn: !!warn })),
    appx_remove: () => api.appx_list,
    sleep_test: { avg_ms: 1.05, max_ms: 1.4 },
  };
  window.__TAURI__ = {
    core: { invoke: async (cmd, args) => { await wait(120); const v = api[cmd]; return typeof v === "function" ? v(args || {}) : v; } },
    window: { getCurrentWindow: () => ({ minimize() {}, close() {} }) },
  };
}
