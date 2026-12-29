# Diagnóstico e Baseline Técnico — VandoVolt (Etapa 01)

Data do diagnóstico: 2026-12-28  
Versão analisada: `0.1.0` (commit `2ec37c7c466c579b27c5657859529fcc8d70b5f8`, branch `development`)

Este documento registra o estado funcional, arquitetural, de segurança e de versionamento do projeto **VandoVolt** antes de qualquer refatoração estrutural ou expansão de suporte a novos periféricos.

---

## 1. Estado do Repositório Git e Ambiente de Compilação

### 1.1. Verificação do Git

- **Diretório local do workspace:** `F:\PROG\peripheral-battery` *(nota: o nome da pasta local no disco ainda utiliza o identificador antigo, embora o repositório Git já pertença ao VandoVolt)*.
- **Remote `origin`:** `https://github.com/vandonsc/vandovolt.git` (fetch e push).
- **Branch ativa:** `development` (sincronizada com `origin/development`).
- **Outras branches locais/remotas:** `main`, `staging`, `origin/main`, `origin/staging`.
- **Tags existentes:** Nenhuma tag criada até o momento.
- **Histórico de commits:**
  - `8d23b66` — `first commit` (versão inicial ainda nomeada `peripheral-battery`, incluindo código-fonte, scripts `.cmd`, scripts PowerShell de design e artefatos de `target/`).
  - `2ec37c7` — `Adiciona script de build para compilação de recursos do Windows` (introduziu `build.rs`, ativos em `assets/branding/`, `.gitignore` e grande parte da transição de identidade para `VandoVolt`).

### 1.2. Alterações Locais e Achado Importante de Higiene do Repositório

Na inspeção inicial (`git status --short --branch`), foram observadas apenas 3 modificações não preparadas:

- `M target/.rustc_info.json`
- `M target/flycheck0/stderr`
- `M target/flycheck0/stdout`

**Causa-raiz identificada:** No commit inicial (`8d23b66`), **717 arquivos gerados dentro de `target/`** foram versionados no Git (incluindo `target/release/peripheral-battery.exe`, `target/release/peripheral_battery.pdb`, `.rlib`, `.rmeta` e caches do `flycheck`). Embora `/target/` tenha sido adicionado ao `.gitignore` no commit `2ec37c7`, o Git continua rastreando arquivos que já constavam no índice.

> **Recomendação para etapa autorizada (Etapa 02 ou Etapa 08):** Remover `target/` exclusivamente do índice do Git (`git rm -r --cached target`) preservando os arquivos locais no disco, para que `.gitignore` passe a surtir efeito completo e binários antigos não sejam distribuídos no histórico ativo da branch.

### 1.3. Ambiente e Toolchain Verificados

- **Rustc:** `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- **Cargo:** `cargo 1.100.0 (3acc79c0c 2026-11-05)`
- **Target padrão:** `x86_64-pc-windows-msvc`
- **Linker MSVC:** Visual Studio 2019 Build Tools (`MSVC 14.29.30133`)
- **Windows SDK (`rc.exe` e libs):** Windows Kits 10 (`10.0.26100.0`)
- **Ferramentas opcionais de auditoria:** `cargo-audit` e `cargo-deny` **não estão instaladas** no ambiente atual.

---

## 2. Estado Atual da Identidade `VandoVolt` (Insumo para a Etapa 02)

A inspeção revelou que o commit `2ec37c7` **já executou grande parte da renomeação para VandoVolt**, incluindo:

- `Cargo.toml` e `Cargo.lock`: pacote `vandovolt`, binário `VandoVolt` (`VandoVolt.exe`), descrição oficial, licença `MIT` e URL do repositório.
- `build.rs` e `assets/branding/`: compilação de `vandovolt.ico` (16 a 256 px, conceito V + raio) e bloco `VERSIONINFO` (`ProductName = VandoVolt`, `OriginalFilename = VandoVolt.exe`).
- `src/main.rs`: mutex `Local\VandoVolt`, classe `VandoVoltMessageWindow`, título de janela `"VandoVolt"`, cabeçalho do menu `"VandoVolt"` e título de alerta `"VandoVolt — Bateria baixa"`.
- `src/panel.rs`: classe `VandoVoltHoverPanel` e título `"VandoVolt - Battery status"`.
- `src/config.rs`, `instalar.cmd` e `desinstalar.cmd`: uso de `%LOCALAPPDATA%\VandoVolt\config.ini`, chave `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\VandoVolt` e rotinas de migração a partir de `PeripheralBattery`.

### Lacunas e Pontos de Atenção Restantes para a Etapa 02

1. **Coexistência com instância legada em execução:** A versão antiga utilizava o mutex `Local\PeripheralBatteryRust`, a classe `PeripheralBatteryMessageWindow` e o executável `%LOCALAPPDATA%\PeripheralBattery\peripheral-battery.exe`. Se o usuário iniciar `VandoVolt.exe` ou executar `instalar.cmd` enquanto `peripheral-battery.exe` estiver aberto, **ambos os processos rodarão simultaneamente**, duplicando ícones e disputando acesso HID.
2. **Atualização/desinstalação com processo aberto:** `instalar.cmd` tenta sobrescrever `%LOCALAPPDATA%\VandoVolt\VandoVolt.exe` sem verificar ou encerrar gentilmente uma instância em execução (o que falha por bloqueio de arquivo no Windows) e não remove o `peripheral-battery.exe` legado em execução.
3. **Migração automática do Registro em execuções avulsas (`src/config.rs`):** `migrate_startup_entry()` chama `Config::apply_startup(true)` sempre que o valor legado `PeripheralBattery` existe no `Run`, gravando `env::current_exe()` como destino. Se o usuário testar `VandoVolt.exe` a partir de `target\release\` ou `Downloads\` antes de instalar em `%LOCALAPPDATA%\VandoVolt`, a inicialização automática passará a apontar para o diretório temporário.
4. **Verificação de cópia na migração (`src/config.rs:61`):** A expressão `fs::read(&legacy).ok() == fs::read(&temporary).ok()` avaliaria `None == None` (`true`) caso ambas as leituras falhassem simultaneamente; deve comparar explicitamente `(Ok(a), Ok(b)) => a == b`.
5. **Campo `startup=` redundante em `config.ini` (`src/config.rs:111,119`):** O valor `startup=` é lido do arquivo e imediatamente sobrescrito por `startup_exists()` (consulta ao Registro).
6. **Artefatos legados rastreados no Git:** `target/release/peripheral-battery.exe`, `target/release/peripheral_battery.pdb` e `target/release/peripheral-battery.d` seguem rastreados no índice Git.
7. **Script `compilar.cmd`:** Executa `cargo test` e `cargo build --release` sem a flag `--locked`.

---

## 3. Estrutura e Arquitetura Atual do Código

O aplicativo possui **1.952 linhas de código Rust** (incluindo `build.rs` e testes), organizadas de forma enxuta em 5 módulos principais + script de build:

| Arquivo | Linhas | Responsabilidade |
| --- | ---: | --- |
| `build.rs` | 97 | Localiza `rc.exe` no Windows SDK, gera `vandovolt.rc`, compila `vandovolt.res` (ícone + `VERSIONINFO`) e vincula ao binário `VandoVolt`. |
| `src/main.rs` | 520 | Ponto de entrada (`windows_subsystem = "windows"`), Per-Monitor DPI V2, mutex de instância única, loop Win32, gerenciamento de `Shell_NotifyIconW` (`NOTIFYICON_VERSION_4`), menu de contexto, alertas de bateria baixa e coordenação de timers/threads. |
| `src/devices.rs` | 134 | Enumeração e comunicação USB HID (`hidapi` com backend `windows-native`) para os 2 periféricos suportados + 2 testes unitários de parsing de frames. |
| `src/config.rs` | 196 | Persistência em `%LOCALAPPDATA%\VandoVolt\config.ini`, migração de `PeripheralBattery` e controle de inicialização em `HKCU\...\Run`. |
| `src/icon.rs` | 396 | Renderização GDI offscreen com supersampling 4× (`SUPERSAMPLE = 4`), reconstrução de canal alpha, downsampling para `HICON` e desenho dos 3 estilos (`IconPercent`, `Percent`, `Gauge`). |
| `src/panel.rs` | 609 | Painel flutuante estilo Windows 11 (*Fluent Native*) usando janela `WS_POPUP` (`WS_EX_TOOLWINDOW \| WS_EX_NOACTIVATE`), bordas arredondadas DWM, double-buffering GDI e renderização vetorial GDI+ com suporte a temas claro/escuro e DPI por janela. |

### Fluxo Operacional Atual

1. `main()` ativa `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2` e adquire o mutex `Local\VandoVolt`.
2. Carrega `Config::load()`, registra a mensagem `TaskbarCreated`, cria uma janela invisível (`VandoVoltMessageWindow`) e pré-cria a janela oculta do painel (`VandoVoltHoverPanel`) inicializando o GDI+.
3. Registra 2 ícones fixos no System Tray (`uID = 1` para Headset, `uID = 2` para Mouse), agenda `SetTimer(hwnd, 1, interval_ms, None)` (padrão: 5 min = `300_000 ms`) e dispara um `poll(hwnd)` imediato.
4. `poll(hwnd)` usa `BUSY: AtomicBool` para impedir consultas concorrentes e cria uma thread curta (`thread::spawn`) que chama `devices::read()`. Se o estado `[Option<Level>; 2]` mudar, posta `UPDATE` (`WM_APP + 1`) para a janela principal.
5. Ao receber `NIN_POPUPOPEN` quando `hover_panel` está ativo, agenda o Timer 2 (`500 ms`); ao disparar, posiciona o painel via `Shell_NotifyIconGetRect` sem realizar consulta HID. Se `Shell_NotifyIconGetRect` falhar, ativa `TOOLTIP_FALLBACK` (`NIF_SHOWTIP`) automaticamente.

---

## 4. Revisão de Dependências

### Dependências Diretas (`Cargo.toml`)

1. **`hidapi = "2.6.7"`** (`default-features = false`, `features = ["windows-native"]`)
   - Compila o backend nativo de Windows em C (`windows_native`) via `cc`, comunicando-se com `hid.dll` / `setupapi.dll` / `cfgmgr32.dll` sem depender de `libusb`.
2. **`windows-sys = "0.59"`**
   - Bindings FFI puros (zero custo de abstração em tempo de execução) para `Foundation`, `Graphics_Dwm`, `Graphics_Gdi`, `Graphics_GdiPlus`, `UI_HiDpi`, `UI_WindowsAndMessaging`, `UI_Shell`, `System_LibraryLoader`, `System_Registry`, `System_Threading` e `Security`.

### Observações sobre a Árvore Transitiva (`Cargo.lock`)

- Árvore extremamente enxuta (apenas 11 pacotes no `Cargo.lock` além das bibliotecas de importação `windows_*`).
- **Duplicação menor de versão:** O projeto depende diretamente de `windows-sys 0.59.0`, enquanto `hidapi 2.6.7` depende de `windows-sys 0.61.2`. Como `windows-sys` consiste majoritariamente em constantes e declarações `extern` vinculadas às DLLs do sistema, o impacto no binário final é mínimo, mas a unificação para `windows-sys 0.61` poderá ser avaliada futuramente.
- **Feature não utilizada em `Cargo.toml`:** `"Win32_Security"` está habilitada nas features de `windows-sys`, embora nenhum símbolo de `Win32::Security` seja importado atualmente no código.

---

## 5. Revisão dos Protocolos HID Implementados (`src/devices.rs`)

Ambos os protocolos realizam apenas consultas de telemetria de bateria, com drenagem prévia de até 8 pacotes pendentes (`read_timeout(&mut b, 0)`) e janela máxima de recepção de `1500 ms` (leituras com timeout de `100 ms`).

### 5.1. HyperX Cloud III Wireless (Slot 0 — Headset)

- **Filtro de interface HID:**
  - `Vendor ID`: `0x03F0` (HP / HyperX)
  - `Product ID`: `0x05B7` ou `0x0C9D`
  - `Usage Page`: `0xFF13` (Vendor-defined)
  - `Usage`: `0x0001`
- **Consulta de nível de bateria:**
  - Envia buffer de 62 bytes `[0x66, 0x89, 0x00, ...]` via `write()`, com fallback para `send_feature_report()` caso `write()` retorne erro.
  - Validação da resposta (`parse_headset`): exige `len >= 5`, `b[0] == 0x66`, `b[1] == 0x89` ou `0x0D`, `(b[2] != 0 || b[3] != 0)` (descarta resposta vazia/offline quando o headset está desligado e apenas o dongle USB responde zeros) e `b[4] <= 100`. Retorna `percent = b[4]`.
- **Consulta de estado de carregamento:**
  - Envia buffer de 62 bytes `[0x66, 0x8A, 0x00, ...]`.
  - Validação da resposta: exige `len >= 3`, `b[0] == 0x66`, `b[1] == 0x8A` ou `0x0C` e `b[2] <= 2`. Considera `charging = (b[2] == 1)`. Em caso de ausência de resposta válida nessa segunda consulta, assume `false`.

### 5.2. NZXT Lift Elite Wireless (Slot 1 — Mouse)

- **Filtro de interface HID:**
  - `Vendor ID`: `0x1E71` (NZXT)
  - `Product ID`: `0x2101` ou `0x2129`
  - `Usage Page`: `0xFFCA` (Vendor-defined)
  - `Usage`: `0x0001`
- **Consulta de bateria e carregamento:**
  - Envia relatório de saída de 64 bytes iniciado por `[0x4E, 0x02, 0x81, 0x00, 0xB0]`.
  - Validação da resposta (`parse_mouse`): exige `len >= 27`, cabeçalho `[0x4E, 0x02, 0x97]`, lê `u16::from_le_bytes([b[17], b[18]])`, valida `<= 100` e extrai `charging = (b[22] & 1) != 0`.

### 5.3. Regra de Deduplicação Atual

Caso múltiplas interfaces compatíveis do mesmo slot respondam no loop de `api.device_list()`, `result[slot]` é preenchido pela primeira leitura válida e só é sobrescrito por outra leitura do mesmo slot se a nova indicar `v.charging == true` (priorizando ex.: conexão com fio carregando sobre o receptor wireless).

---

## 6. Limitações Arquiteturais Identificadas

1. **Acoplamento rígido a 2 slots estáticos:**
   - Estruturas fixas `[Option<Level>; 2]`, `DEVICE_IDS: [u32; 2] = [1, 2]`, `ALERTED: [bool; 2]`, além de arrays de nomes duplicados em `src/main.rs` (`DEVICE_NAMES`) e `src/panel.rs` (`NAMES`).
   - Ramificações binárias `if device == 0 { /* headset */ } else { /* mouse */ }` espalhadas por `src/devices.rs`, `src/icon.rs`, `src/panel.rs` e `src/main.rs`.
2. **Ícones permanentes para dispositivos inexistentes:**
   - O aplicativo sempre cria os 2 ícones no System Tray na inicialização, exibindo cinza/`indisponível` mesmo para usuários que nunca possuíram um desses dois modelos.
3. **Ausência de modelo semântico de periférico e bateria:**
   - `Level` representa apenas `{ percent: u8, charging: bool }`, sem distinção entre porcentagem exata vs faixa aproximada (ex.: XInput `LOW`/`MEDIUM`/`FULL`), sem categoria de periférico (`Mouse`, `Headset`, `Keyboard`, `Gamepad`, etc.), sem tipo de transporte (`USB`, `Dongle 2.4 GHz`, `Bluetooth`, `XInput`) e sem identificador único estável.
4. **Perda imediata da última leitura válida e timestamp global único:**
   - `LAST_UPDATE` é um único `Option<Instant>` global atualizado ao fim de todo `poll()`, inclusive quando um dispositivo está desconectado ou em suspensão (fazendo o painel exibir *"Desconectado"* com *"Atualizado agora"*). Não há cache por dispositivo da última leitura válida com seu respectivo horário.
5. **Ausência de detecção de eventos de conexão/desconexão (`WM_DEVICECHANGE`):**
   - Novos dispositivos conectados só são percebidos no próximo ciclo do timer (até 30 min dependendo da configuração) ou mediante clique esquerdo / *"Atualizar agora"*.
6. **Divergência pontual entre `README.md` e `src/icon.rs`:**
   - `README.md` descreve o estilo *"Ícone + porcentagem"* como composição vertical (símbolo em cima, número embaixo), mas `draw_badged_device()` em `src/icon.rs` desenha um badge retangular arredondado escuro (`0x00282828`) no canto inferior direito sobreposto ao ícone.
7. **Reconstrução de alpha por cor não-preta em `src/icon.rs`:**
   - `if *pixel & 0x00ff_ffff != 0 { *pixel |= 0xff00_0000; }` converte qualquer pixel diferente de `0x000000` em totalmente opaco antes do downsampling 4×. Isso impede o uso de preenchimentos pretos puros (`#000000`, razão pela qual o badge usa `#282828`) e pré-mistura o antialiasing de fontes GDI contra fundo preto.
8. **Textos de interface acoplados em português brasileiro:**
   - Todas as strings de menu, tooltips, notificações e painel estão embutidas diretamente em `main.rs` e `panel.rs` (com exceção do título invisível da janela `"VandoVolt - Battery status"`), exigindo catálogo leve de textos na Etapa 08 para suportar `pt-BR` e `en`.

---

## 7. Riscos de Segurança e Confiabilidade Identificados

1. **Escopo amplo de `unsafe` sem documentação de invariantes:**
   - Em `main.rs`, `icon.rs` e `panel.rs`, funções inteiras são declaradas `unsafe fn` (ou contêm um único bloco `unsafe` englobando `main()`), misturando lógica pura em Rust com chamadas FFI Win32.
2. **Retornos de alocação GDI / GDI+ não verificados antes do uso:**
   - `icon.rs`: `CreateCompatibleDC`, `CreatePen`, `CreateBitmap`, `CreateSolidBrush`, `CreateRoundRectRgn` e `CreateFontW` não verificam retorno nulo antes de `SelectObject` / `CreateIconIndirect`. Além disso, `std::slice::from_raw_parts_mut(source_bits as *mut u32, ...)` pressupõe que `source_bits` foi preenchido com ponteiro não nulo e alinhado por `CreateDIBSection` e que `size * size` nunca sofre overflow.
   - `panel.rs`: `CreateCompatibleDC`, `CreateCompatibleBitmap`, `GdipCreatePath` (`rounded_path`) e `GdipCreateSolidFill` (`solid`) não verificam falhas/ponteiros nulos antes do uso.
3. **Uso generalizado de `.lock().unwrap()` em `Mutex` globais:**
   - Existem 8 `Mutex` estáticos (`LEVELS`, `SETTINGS`, `ALERTED`, `TASKBAR_CREATED`, `HOVER_DEVICE`, `LAST_UPDATE`, `DATA`, `GDIPLUS_TOKEN`). Se a thread de polling sofrer um `panic` segurando qualquer lock, o `Mutex` ficará envenenado (*poisoned*) e provocará `panic` em cascata na thread da janela principal.
4. **Leitura irrestrita e gravação não atômica de `config.ini` (`src/config.rs`):**
   - `fs::read_to_string(path)` lê o arquivo inteiro sem verificar tamanho máximo prévio (`metadata().len()`), permitindo consumo excessivo de memória caso o arquivo local seja corrompido ou substituído por arquivo grande.
   - `Config::save()` usa `fs::write(path, text)` diretamente no destino em vez de gravação atômica via arquivo temporário + rename.
5. **Bloqueio potencial em threads de consulta HID e ciclo de vida no encerramento:**
   - Cada chamada `hyper_query` ou `mouse` pode aguardar até `1500 ms` por interface compatível (no caso do HyperX são duas queries sequenciais: até `3000 ms`). A thread criada em `poll()` é *detached*; no `WM_DESTROY`, o processo encerra sem sincronizar eventual thread de leitura ainda em voo (aceitável para leituras somente-telemetria, mas deve ser considerado ao expandir protocolos na Etapa 03–06).
6. **Resolução de `rc.exe` em `build.rs`:**
   - Caso o Windows SDK não seja encontrado em `%ProgramFiles(x86)%\Windows Kits\10\bin`, `resource_compiler()` faz fallback para `PathBuf::from("rc.exe")` via `PATH`. Aceitável para ambiente de desenvolvimento controlado, devendo falhar com mensagem clara em pipelines de CI.

> **Nota positiva de segurança no baseline:** O parsing HID atual em `src/devices.rs` utiliza fatias seguras (`&b[..n]`), verifica comprimentos mínimos antes de indexar (`b.len() < 27`, `b.len() < 5`, `b.len() >= 3`), limita valores de porcentagem a `<= 100`, não utiliza `unsafe` em `devices.rs`, opera 100% offline sem sockets de rede e não solicita privilégios administrativos.

---

## 8. Verificações Técnicas Executadas na Etapa 01

As verificações foram executadas utilizando um diretório `CARGO_TARGET_DIR` isolado de verificação para não alterar nenhum dos 717 arquivos de `target/` atualmente rastreados no índice Git do workspace.

| Verificação | Comando | Resultado | Detalhes |
| --- | --- | --- | --- |
| Formatação | `cargo fmt --check` | **PASSOU (exit 0)** | Nenhuma divergência de formatação. |
| Checagem estática | `cargo check --locked` | **PASSOU (exit 0)** | Compilação limpa com `Cargo.lock` travado. |
| Lints (Clippy) | `cargo clippy --locked --all-targets -- -D warnings` | **PASSOU (exit 0)** | Zero warnings em todos os targets e testes. |
| Testes unitários | `cargo test --locked` | **PASSOU (exit 0)** | 2/2 testes aprovados (`devices::tests::headset_frames`, `devices::tests::mouse_frames`). |
| Build Release | `cargo build --release --locked` | **PASSOU (exit 0)** | Gerado `VandoVolt.exe` com recursos Win32 (`vandovolt.res`), LTO e strip ativos. |
| Auditoria de CVEs | `cargo audit` | **NÃO EXECUTADO** | Ferramenta `cargo-audit` não instalada no sistema (`exit 101`). |
| Políticas de crates | `cargo deny check` | **NÃO EXECUTADO** | Ferramenta `cargo-deny` não instalada no sistema (`exit 101`). |

### Metadados Verificados do Executável Release Gerado

- **Arquivo:** `VandoVolt.exe`
- **Tamanho:** `312.832 bytes` (`305,50 KB`)
- **SHA-256 (build de verificação):** `362842A99573E3CF0554C12E16958CF0FE9FE50B7511CA0C64FDBA3841FDD34E`
- **ProductName:** `VandoVolt`
- **FileDescription:** `Wireless Peripheral Battery Monitor`
- **FileVersion / ProductVersion:** `0.1.0`
- **OriginalFilename:** `VandoVolt.exe`

> **Importante:** Os resultados acima comprovam compilação limpa, aprovação em lints estritos e aprovação nos testes unitários de parsing. A validação funcional em hardware real (*HyperX Cloud III Wireless* e *NZXT Lift Elite Wireless*) e a inspeção visual no System Tray do Windows dependem de confirmação manual do proprietário.

---

## 9. Recomendação de Ponto de Recuperação (Preservação)

Para garantir um ponto de retorno seguro e imutável antes do início das alterações da Etapa 02, recomenda-se uma das seguintes opções (a ser executada **somente após autorização**):

1. **Tag anotada no commit funcional atual (`2ec37c7`) — Recomendado:**
   ```powershell
   git tag -a v0.1.0-baseline 2ec37c7 -m "Baseline funcional pre-evolucao VandoVolt (HyperX Cloud III Wireless + NZXT Lift Elite Wireless)"
   ```
   *Vantagem:* Marca exatamente o estado do código antes de qualquer modificação deste roadmap, sem interferir nos arquivos locais nem descartar as 3 alterações do `rust-analyzer` em `target/`.
2. **Commit dedicado da documentação da Etapa 01 + Tag `etapa-01-baseline`:**
   Adicionar apenas `AGENTS.md`, `docs/BASELINE.md` e `docs/ROADMAP.md` (sem incluir `target/`) em um commit de documentação na branch `development` e criar uma tag de referência.
