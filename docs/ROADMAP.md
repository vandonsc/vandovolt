# Roadmap Oficial — VandoVolt

Este arquivo registra o progresso real das nove etapas oficiais de evolução do **VandoVolt**.

Legenda de status:
- **Pendente** — Etapa ainda não iniciada.
- **Em andamento** — Etapa atualmente autorizada e em execução.
- **Concluída** — Todos os requisitos essenciais da etapa foram atendidos e documentados.
- **Bloqueada** — Etapa impedida por dependência externa, hardware ou decisão pendente.

---

## Visão Geral das Etapas

| Etapa | Nome | Status |
| :---: | --- | :---: |
| 01 | Diagnóstico e preservação da versão atual | **Concluída** |
| 02 | Renomeação completa para VandoVolt | **Concluída** |
| 03 | Arquitetura dinâmica e extensível | **Concluída** |
| 04 | Suporte amplo a controles | **Concluída** |
| 05 | Compatibilidade com outros periféricos | **Concluída** |
| 06 | Auditoria e hardening de segurança | **Concluída** |
| 07 | Desempenho e confiabilidade | **Concluída** |
| 08 | Preparação para publicação no GitHub | **Concluída** |
| 09 | Auditoria final independente | **Concluída** |

---

## Detalhamento e Pendências por Etapa

### ETAPA 01 — Diagnóstico e preservação da versão atual
- **Status:** Concluída
- **Entregas realizadas:**
  - Verificação não destrutiva de branch (`development`), remote (`https://github.com/vandonsc/vandovolt.git`), histórico e modificações locais.
  - Inspeção integral de `Cargo.toml`, `Cargo.lock`, `build.rs`, `src/*.rs`, scripts `.cmd` e scripts PowerShell em `design/`.
  - Execução de `cargo fmt --check`, `cargo check --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` e `cargo build --release --locked` com 100% de aprovação (sem sujar `target/` do workspace).
  - Criação de `AGENTS.md`, `docs/BASELINE.md` e `docs/ROADMAP.md`.
  - Recomendação documentada de ponto de recuperação via tag Git (`v0.1.0-baseline` em `2ec37c7`).
- **Observações / Pendências registradas para acompanhamento:**
  - Tag de recuperação `v0.1.0-baseline` registrada no commit `2ec37c7`.
  - `cargo-audit` e `cargo-deny` não estão instalados localmente (deverão ser instalados ou verificados até a Etapa 06).

---

### ETAPA 02 — Renomeação completa para VandoVolt
- **Status:** Concluída
- **Entregas realizadas:**
  - Auditoria e consolidação completa da identidade `VandoVolt` em `Cargo.toml`, `Cargo.lock`, `build.rs` (`VandoVolt.exe`, `FileDescription = "VandoVolt"` para exibição correta no Gerenciador de Tarefas, Inicialização e Notificações do Windows 11, e `Comments` com a descrição oficial), `src/main.rs`, `src/panel.rs`, `src/config.rs`, scripts `.cmd` e `README.md`.
  - Prevenção de instâncias duplicadas durante migração: `VandoVolt.exe` (assim como `instalar.cmd` e `desinstalar.cmd`) encerra graciosamente via `WM_CLOSE` eventual instância ativa do legado `PeripheralBatteryMessageWindow` antes de registrar ícones ou consultar dispositivos HID.
  - Hardening da migração e persistência em `src/config.rs`: leitura limitada a 64 KB com validação UTF-8, verificação estrita byte a byte (`Some(written) if written == legacy_bytes`), gravação atômica de `config.ini`, eliminação de entradas duplicadas em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` e proteção contra sobrescrita do caminho instalado ao executar builds de `target\`.
  - Adicionados 4 novos testes unitários em `src/config.rs` (totalizando 6 testes automatizados aprovados) e flag `--locked` em `compilar.cmd`.
  - Validada a identidade visual em `assets/branding/` (`vandovolt-mark.png` 32-bpp ARGB transparente com letra V + raio de energia e `vandovolt.ico` em 16, 24, 32, 48, 64, 128 e 256 px), mantendo `src/devices.rs` e `src/icon.rs` 100% intactos.
  - Removidos do índice Git (`git rm -r --cached target`) os 717 artefatos legados de compilação em `target/` (incluindo `target/release/peripheral-battery.exe`), preservando os arquivos locais no disco e tornando `/target/` efetivo no `.gitignore`.

---

### ETAPA 03 — Arquitetura dinâmica e extensível
- **Status:** Concluída
- **Entregas realizadas:**
  - Modelo de domínio em `src/model.rs`: `DeviceId` estável e validado, `DeviceInfo` (nome, fabricante, modelo), `Category` e `Connection` como enums, `Battery` (`Exact` / `Approximate` / `Unknown`) e `ChargeState` (`Charging` / `Discharging` / `Full` / `Unknown`).
  - Protocolos separados em `src/protocols/` (`hyperx_cloud_iii.rs`, `nzxt_lift_elite.rs`, `hid_io.rs`) com registro `Descriptor`. Bytes enviados, filtros de interface e validações foram preservados integralmente.
  - `src/devices.rs` virou gerenciador genérico: descoberta sem envio de relatórios (`detect`), varredura com deduplicação por `DeviceId` (regra original preservada) e isolamento de falhas por dispositivo (`catch_unwind`).
  - Vários dispositivos simultâneos, com criação e remoção dinâmica de ícones. Os IDs `1` e `2` foram preservados para HyperX e NZXT, e novos dispositivos recebem IDs estáveis por hash. Um ícone da marca aparece quando não há ícones de dispositivo.
  - Detecção de conexão e desconexão via `WM_DEVICECHANGE` e retomada via `WM_POWERBROADCAST`, com debounce de 1,5 s e sem polling adicional.
  - Última leitura válida guardada por dispositivo e exibida no painel com indicação de idade.
  - Submenu *Dispositivos* com estado, fabricante/modelo, categoria/conexão e preferências individuais (mostrar ícone e alertas) persistidas em `config.ini` com validação e limite de 64 entradas.
  - Endurecimento: locks envenenados recuperados, reagendamento de varreduras concorrentes, falha de criação de thread tratada e `&` escapado nos menus.
  - Testes automatizados passaram de 6 para 15. Arquitetura documentada em `docs/ARCHITECTURE.md`.
- **Observações / Pendências registradas para acompanhamento:**
  - Validação funcional em hardware real (HyperX e NZXT) e inspeção visual da bandeja dependem do proprietário.
  - Duas unidades idênticas do mesmo modelo continuam agrupadas, pois o identificador vem do modelo (comportamento original).
  - Leituras aproximadas ainda usam o estado neutro no ícone compacto; a representação visual definitiva fica para a Etapa 04, com o primeiro protocolo aproximado real.

---

### ETAPA 04 — Suporte amplo a controles
- **Status:** Concluída
- **Entregas realizadas:**
  - Investigação técnica documentada em `docs/CONTROLLERS.md` cobrindo `XInputGetBatteryInformation`, `GameInput`, `Windows.Gaming.Input`, `Bluetooth Battery Service`, USB HID passivo e os fabricantes priorizados (Xbox, 8BitDo, DualSense, DualShock 4, Nintendo, GameSir, Flydigi, EasySMX, Logitech).
  - Provedor `src/protocols/xinput.rs` (somente leitura via `xinput1_4.dll` / `xinput1_3.dll` carregados exclusivamente de `System32` com `LOAD_LIBRARY_SEARCH_SYSTEM32`), cobrindo controles sem fio em modo XInput com níveis aproximados honestos.
  - Leitores HID estritamente passivos (zero relatórios de saída/feature) em `src/protocols/dualsense.rs`, `src/protocols/dualshock4.rs` e `src/protocols/nintendo_switch.rs`, sem interferir em jogos, botões, LEDs, gatilhos ou vibração.
  - Diferenciação explícita entre porcentagens exatas e níveis aproximados (`TrayLevel` em `src/model.rs`, siglas `CR`/`BX`/`MD`/`AL`/`CH` na bandeja e rótulo explícito no painel/tooltip) sem inventar porcentagens.
  - Novo ícone vetorial de gamepad (`Glyph::Gamepad`) nos 3 estilos da bandeja (`src/icon.rs`, 4× supersampled) e no painel flutuante (`src/panel.rs`, GDI+ antialias).
  - Protocolos validados (`hyperx_cloud_iii.rs` e `nzxt_lift_elite.rs`) mantidos 100% intactos; testes unitários ampliados de 15 para 20.
- **Observações / Pendências registradas para acompanhamento:**
  - Os protocolos de controles implementados foram validados via testes unitários de parsing e compilação limpa; a validação em hardware real depende de testes manuais com controles físicos.
  - O suporte a Bluetooth Battery Service (`cfgmgr32.dll` / `DEVPKEY_Bluetooth_Battery`) e sua deduplicação frente ao XInput ficaram planejados para a Etapa 05.

---

### ETAPA 05 — Compatibilidade com outros periféricos
- **Status:** Concluída
- **Entregas realizadas:**
  - Implementado **Bluetooth Battery Service** nativo (`src/protocols/bt_battery.rs`) via `cfgmgr32.dll` (`LOAD_LIBRARY_SEARCH_SYSTEM32`) lendo `DEVPKEY_Bluetooth_Battery` somente em dispositivos Bluetooth presentes que efetivamente reportam bateria `0..=100`, com deduplicação por endereço MAC Bluetooth e inferência de categoria.
  - Implementado protocolo público **Logitech HID++ 2.0** (`src/protocols/logitech_hidpp.rs`) para `VID 0x046D`, `UsagePage 0xFF00`, `Usage 0x0002`, consultando estritamente as features somente-leitura `0x1004` (*Unified Battery*) e `0x1000` (*Battery Status*) com suporte a receptores Unifying/Bolt/Lightspeed e dispositivos diretos.
  - Adicionado ícone vetorial de teclado (`Glyph::Keyboard`) nos 3 estilos da bandeja (`src/icon.rs`) e no painel flutuante (`src/panel.rs`).
  - Criada matriz oficial e honesta de compatibilidade em `docs/COMPATIBILITY.md` cobrindo Logitech, Razer, Corsair, SteelSeries, HyperX, NZXT, ASUS, Keychron, Glorious, JBL, Redragon, Microsoft e controles, separando **Testado**, **Implementado**, **Parcial** e **Não suportado**, sem enviar comandos proprietários desconhecidos.
  - Protocolos validados (`hyperx_cloud_iii.rs` e `nzxt_lift_elite.rs`) preservados intactos; testes unitários ampliados de 20 para 25.
- **Observações / Pendências registradas para acompanhamento:**
  - Bluetooth Battery Service e Logitech HID++ 2.0 foram validados via testes unitários e compilação limpa; validação em hardware real depende de testes com dispositivos físicos desses fabricantes.
  - Dongles proprietários 2.4 GHz sem especificação aberta verificada permanecem marcados como **Não suportado** por segurança.

---

### ETAPA 06 — Auditoria e hardening de segurança
- **Status:** Concluída
- **Entregas realizadas:**
  - Auditoria completa de todos os blocos `unsafe`, ponteiros, buffers, entradas HID/Bluetooth/INI, timeouts, concorrência/deadlocks, carregamento de DLLs, permissões, inicialização automática e dependências (`Cargo.lock`).
  - Hardening aplicado:
    - `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` no início de `main()` (complementando `LOAD_LIBRARY_SEARCH_SYSTEM32` em `xinput.rs` e `bt_battery.rs`).
    - Manifesto Win32 incorporado via `build.rs` com `requestedExecutionLevel level="asInvoker" uiAccess="false"` e PerMonitorV2.
    - Validação de dimensões (`16..=256`), `checked_mul`, checagens de nulidade de handles/ponteiros GDI/GDI+ e liberação determinística em todos os retornos antecipados em `src/icon.rs` e `src/panel.rs` (com fallback `window_dpi() -> 96` e comentários `// SAFETY:`).
  - Adicionados testes de segurança contra relatórios malformados/truncados/adversariais (`src/protocols/mod.rs`) e IDs com path traversal / caracteres de controle (`src/config.rs`), elevando a suíte para 27 testes automatizados.
  - Criados `SECURITY.md`, `docs/THREAT_MODEL.md`, `docs/SECURITY_ARCHITECTURE.md` e `docs/SECURITY_AUDIT.md`.
- **Observações / Pendências registradas para acompanhamento:**
  - `cargo-audit` e `cargo-deny` não estão instalados localmente (`exit 101`); a auditoria automatizada de CVEs/licenças será integrada ao GitHub Actions na Etapa 08 e deverá ser validada na Etapa 09.

---

### ETAPA 07 — Desempenho e confiabilidade
- **Status:** Concluída
- **Entregas realizadas:**
  - Medições reais do `VandoVolt.exe` release no Windows 11 registradas em `docs/PERFORMANCE.md`: binário de `371 KB` (`379.904 bytes`), inicialização em `104 ms`, `2,82 MB` de memória privada, `15,67 MB` de working set, `0,00 ms` (`0,00%`) de CPU em repouso, `9` threads, `237` handles, `7` objetos GDI, `8` objetos USER e encerramento limpo via `WM_CLOSE` (`exitCode = 0`).
  - Adicionado teste automatizado de estresse GDI/USER em `src/icon.rs` (480 ícones em 5 glifos × 3 estilos × 4 estados × 4 DPIs comprovando delta `0` via `GetGuiResources`).
  - Adicionado teste de múltiplos dispositivos simultâneos (12 dispositivos), suspensão e desconexão em `src/main.rs` (total de 29 testes aprovados).
  - Endurecida a resiliência em `src/main.rs`: suporte a `PBT_APMRESUMESUSPEND` junto a `PBT_APMRESUMEAUTOMATIC` e ocultação do painel flutuante em `WM_SETTINGCHANGE | WM_DPICHANGED | WM_DISPLAYCHANGE`.
- **Observações / Pendências registradas para acompanhamento:**
  - Medição de consumo com o painel flutuante aberto via hover e testes interativos (reinício do `explorer.exe`, suspensão física do Windows e alternância ao vivo de tema/DPI) permanecem documentados como validação manual recomendada ao proprietário.

---

### ETAPA 08 — Preparação para publicação no GitHub
- **Status:** Concluída
- **Entregas realizadas:**
  - Internacionalização enxuta (`src/i18n.rs`) suportando **Português (Brasil)** e **Inglês** com detecção automática (`GetUserDefaultUILanguage`), persistência em `config.ini` (`language=auto|pt-BR|en`) e seletor no menu da bandeja, sem duplicar lógica de UI.
  - Verificação legal de compatibilidade de todos os 11 pacotes em `Cargo.lock` (MIT / Apache-2.0 / BSD-3-Clause) e criação de `LICENSE` (MIT) e `THIRD_PARTY_NOTICES.md`.
  - Documentação pública completa: `README.md` (EN), `README.pt-BR.md` (PT-BR), `CONTRIBUTING.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `docs/ADDING_PROTOCOLS.md`, atualização de `.gitignore` e revisão de `SECURITY.md`.
  - Infraestrutura GitHub: `.github/workflows/ci.yml` (compilação, lints, testes e artefato portátil ZIP + `SHA256SUMS.txt` sem publicação automática de release), `.github/workflows/security.yml` (`cargo-audit` + `cargo-deny`), `.github/dependabot.yml`, `deny.toml` e templates de Issues/PR.
  - Empacotamento portátil (`scripts/package_portable.ps1`) validado localmente gerando `VandoVolt-0.1.0-win64-portable.zip` + `SHA256SUMS.txt` (usuário final não precisa instalar Rust ou Build Tools).
- **Observações / Pendências registradas para acompanhamento:**
  - Nenhuma release ou `git push` foi publicado automaticamente.
  - Workflows de CI/Security serão exercitados no GitHub quando o proprietário autorizar o push.

---

### ETAPA 09 — Auditoria final independente
- **Status:** Concluída
- **Entregas realizadas:**
  - Auditoria crítica independente executada em contexto isolado cobrindo todas as 15 áreas obrigatórias, complementada por inspeção PE (`dumpbin /dependents` e `/headers` comprovando zero DLLs de rede, ASLR/HEASLR/DEP e subsistema Windows GUI).
  - Classificação completa de achados por severidade em `docs/PRE_RELEASE_AUDIT.md`.
  - Correção e revalidação de **100% dos achados Altos** (`instalar.cmd` + inclusão de `instalar.cmd`/`desinstalar.cmd` no ZIP portátil) e dos achados Médios/Baixos aplicáveis (`GetMonitorInfoW`/`clamp`, manifesto dinâmico em `build.rs`, i18n em `xinput.rs`/`bt_battery.rs`, `GdipCreatePath`, remoção dos últimos `.unwrap()` em `GDIPLUS_TOKEN`, `CreatePopupMenu` null-guards, `FreeLibrary` em erro e sincronização documental).
  - Veredito final: **0 problemas Críticos e 0 problemas Altos abertos**; projeto pronto para revisão final do proprietário e eventual publicação controlada.
- **Observações / Pendências registradas para acompanhamento:**
  - Recomenda-se fixar SHAs nas actions de `.github/workflows/` após o primeiro push e validar `cargo-audit`/`cargo-deny` na primeira execução do workflow `Security Audit` no GitHub.
  - Nenhum `git push`, `git merge` ou publicação de release foi executado automaticamente.
