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
| 03 | Arquitetura dinâmica e extensível | **Pendente** |
| 04 | Suporte amplo a controles | **Pendente** |
| 05 | Compatibilidade com outros periféricos | **Pendente** |
| 06 | Auditoria e hardening de segurança | **Pendente** |
| 07 | Desempenho e confiabilidade | **Pendente** |
| 08 | Preparação para publicação no GitHub | **Pendente** |
| 09 | Auditoria final independente | **Pendente** |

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
- **Status:** Pendente
- **Escopo planejado:**
  - Remover acoplamento estático de 2 slots (`[Option<Level>; 2]`, arrays fixos e `device == 0/1`).
  - Introduzir modelo rico de dispositivos (IDs estáveis, fabricante/modelo/nome comercial, `enum` de categorias, tipo de conexão, nível exato vs aproximado vs desconhecido, estado de carregamento e última leitura válida por dispositivo).
  - Modularizar protocolos (`src/protocols/...`) preservando 100% do comportamento de *HyperX Cloud III Wireless* e *NZXT Lift Elite Wireless*.
  - Suportar múltiplos dispositivos simultâneos, deduplicação de interfaces, conexão/desconexão dinâmica, ícones dinâmicos no System Tray, preferências individuais, submenu *Dispositivos* e isolamento de falhas por dispositivo.

---

### ETAPA 04 — Suporte amplo a controles
- **Status:** Pendente
- **Escopo planejado:**
  - Investigar e implementar protocolos reais e documentados (`XInputGetBatteryInformation`, `GameInput` / `Windows.Gaming.Input` quando apropriado, Bluetooth Battery Service, USB HID documentado para Xbox, DualSense, DualShock 4, Nintendo Switch Pro/Joy-Con, 8BitDo, etc.).
  - Diferenciar porcentagens exatas de níveis aproximados sem inventar valores e sem interferir em inputs, vibração ou jogos.
  - Adicionar geometria vetorial de ícone de gamepad seguindo o design do aplicativo e documentar matriz real de protocolos implementados vs testados.

---

### ETAPA 05 — Compatibilidade com outros periféricos
- **Status:** Pendente
- **Escopo planejado:**
  - Implementar Bluetooth Battery Service (GATT `0x180F` / `0x2A19` / propriedades PnP/DevProp equivalentes no Windows) quando disponível.
  - Investigar e implementar protocolos documentados/open source (respeitando licenças e atribuições em `THIRD_PARTY_NOTICES.md`) para fabricantes prioritários (Logitech HID++, Razer, Corsair, SteelSeries, HyperX, NZXT, ASUS, Keychron, Glorious, etc.), sem jamais enviar comandos proprietários desconhecidos.
  - Manter matriz rigorosa de compatibilidade (*implementado*, *testado*, *parcial*, *não suportado*).

---

### ETAPA 06 — Auditoria e hardening de segurança
- **Status:** Pendente
- **Escopo planejado:**
  - Auditar e minimizar todos os blocos `unsafe`, validar todos os retornos/ponteiros Win32/GDI/GDI+, entradas HID/Bluetooth, limites de `config.ini`, timeouts, concorrência (eliminação de panics por lock poisoning e deadlocks), vazamentos de handles/GDI, carregamento de DLLs, permissões e inicialização automática.
  - Executar `cargo audit` e `cargo deny check`.
  - Criar `SECURITY.md`, `docs/THREAT_MODEL.md`, `docs/SECURITY_ARCHITECTURE.md` e `docs/SECURITY_AUDIT.md`.

---

### ETAPA 07 — Desempenho e confiabilidade
- **Status:** Pendente
- **Escopo planejado:**
  - Medir memória privada, working set, CPU em repouso e durante polling, threads, handles, objetos GDI, tempo de boot, tamanho do binário e impacto do painel aberto/fechado.
  - Testar cenários de reconexão, suspensão de dispositivos, reinício do `explorer.exe`, retomada do Windows, troca de tema claro/escuro, mudança de DPI, múltiplos dispositivos e falhas de I/O.
  - Documentar medições reais em `docs/PERFORMANCE.md`.

---

### ETAPA 08 — Preparação para publicação no GitHub
- **Status:** Pendente
- **Escopo planejado:**
  - Revisar compatibilidade de licenças antes de consolidar `LICENSE` (MIT) e `THIRD_PARTY_NOTICES.md`.
  - Implementar internacionalização enxuta (`pt-BR` e `en`) sem duplicar lógica de UI.
  - Criar/revisar `README.md` (EN), `README.pt-BR.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `.gitignore`, guia de novos protocolos, matriz de compatibilidade, templates de Issues/PRs, workflows de GitHub Actions, Dependabot e empacotamento portátil com checksums SHA-256 (sem publicar release automaticamente).

---

### ETAPA 09 — Auditoria final independente
- **Status:** Pendente
- **Escopo planejado:**
  - Revisão crítica ponta a ponta (preferencialmente em nova sessão independente) cobrindo segurança, protocolos, concorrência, recursos, privacidade, performance, compatibilidade, instalação/desinstalação, licenças, CI/CD, documentação e integridade do executável.
  - Classificar achados por severidade em `docs/PRE_RELEASE_AUDIT.md` e bloquear lançamento caso reste qualquer item Crítico ou Alto não tratado.
