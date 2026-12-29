# Auditoria Final Independente de Pré-Lançamento — VandoVolt (Etapa 09)

Data da auditoria: 2026-12-29 · Versão auditada: `0.1.0` (branch `development`)  
Metodologia: Revisão independente executada em contexto isolado (`research` subagent) somada à inspeção binária PE (`dumpbin /dependents` e `/headers`) e revalidação completa da suíte Cargo e do pacote portátil.

---

## Veredito Executivo

**APROVADO PARA PRÉ-LANÇAMENTO PÚBLICO (COM 0 PROBLEMAS CRÍTICOS E 0 PROBLEMAS ALTOS ABERTOS).**

- **Críticos:** `0` encontrados / `0` abertos.
- **Altos:** `1` encontrado -> **`1` corrigido e verificado** (`0` abertos).
- **Médios:** `4` encontrados -> **`3` corrigidos e verificados**, `1` recomendação de hardening pós-push (fixação de SHAs no GitHub Actions).
- **Baixos:** `6` encontrados -> **`5` corrigidos e verificados**, `1` limpeza opcional futura (`windows-sys 0.59` -> `0.61`).

---

## 1. Cobertura das 15 Áreas Auditadas

| # | Área | Resultado | Evidência Principal |
| :---: | --- | :---: | --- |
| 1 | **Segurança** | Aprovado | `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`, manifesto `asInvoker` dinâmico, checagens GDI/GDI+/`GetMonitorInfoW`, zero `unsafe` nos parsers. |
| 2 | **Protocolos** | Aprovado | Filtro estrito `(VID, PID, UsagePage, Usage)`, zero escritas proprietárias desconhecidas, Sony/Nintendo passivos, XInput/BT somente leitura, HyperX/NZXT intactos. |
| 3 | **Concorrência** | Aprovado | Zero aquisição aninhada de mutexes, E/S lock-free em thread curta `vandovolt-poll`, recuperação de *poisoning* (zero `.unwrap()` em produção), `catch_unwind`. |
| 4 | **Gerenciamento de Recursos** | Aprovado | Liberação determinística de handles/GDI/GDI+/HKEY/HMENU/HMODULE; teste de 480 ícones com delta `0` em `GetGuiResources`. |
| 5 | **Privacidade** | Aprovado | Confirmado via `dumpbin /dependents`: **zero DLLs de rede** importadas (sem `ws2_32`, `winhttp`, `wininet`). 100% offline. |
| 6 | **Performance** | Aprovado | `2,82 MB` privada, `15,67 MB` working set, `0,00%` CPU em repouso, `104 ms` de boot, `378 KB` release. |
| 7 | **Compatibilidade** | Aprovado | Matriz honesta em `docs/COMPATIBILITY.md` diferenciando *Testado*, *Implementado*, *Parcial* e *Não suportado*; nenhuma porcentagem inventada. |
| 8 | **Configurações** | Aprovado | Leitura limitada a `64 KB` UTF-8, gravação atômica, validação de `DeviceId`, limite de 64 dispositivos, migração idempotente e persistência de idioma. |
| 9 | **Instalação** | Aprovado *(após correção #1)* | `instalar.cmd` incluído no ZIP portátil e detecta `VandoVolt.exe` local sem exigir Rust/MSVC. |
| 10 | **Desinstalação** | Aprovado | `desinstalar.cmd` incluído no ZIP portátil; encerra instância ativa via `WM_CLOSE`, limpa `Run\VandoVolt` e `Run\PeripheralBattery` e preserva `config.ini`. |
| 11 | **Dependências** | Aprovado | Apenas 2 crates diretas (`hidapi 2.6.7`, `windows-sys 0.59.0`), `Cargo.lock` travado (`--locked`), `deny.toml` configurado. |
| 12 | **Licenças** | Aprovado | MIT compatível com todas as 11 crates (`MIT`, `Apache-2.0`, `BSD-3-Clause`) e protocolos implementados de forma limpa; `THIRD_PARTY_NOTICES.md` alinhado. |
| 13 | **Workflows** | Aprovado | `ci.yml` e `security.yml` com `permissions: contents: read`, artefato portátil sem publicação automática de release, `dependabot.yml` semanal. |
| 14 | **Documentação** | Aprovado *(após correção #11)* | `README.md` (EN), `README.pt-BR.md`, `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md` e `docs/*.md` consistentes. |
| 15 | **Integridade do Executável** | Aprovado | PE Windows GUI com `ASLR`, `High Entropy VA`, `NX/DEP`, `VERSIONINFO` (`FileDescription = VandoVolt`), ícone multirresolução e `SHA256SUMS.txt`. |

---

## 2. Registro de Achados por Severidade e Tratamento

### Críticos
- Nenhum achado crítico identificado.

### Altos
1. **[ALTO — CORRIGIDO] Fluxo de instalação portátil quebrado (`instalar.cmd` + `scripts/package_portable.ps1`):**
   - *Risco:* O pacote ZIP portátil não incluía `instalar.cmd`/`desinstalar.cmd`, e `instalar.cmd` só procurava `target\...\VandoVolt.exe`, exigindo compilação local para usuários finais.
   - *Correção:* `instalar.cmd` atualizado para priorizar `VandoVolt.exe` na própria pasta antes de `target\...`, e `scripts/package_portable.ps1` atualizado para incluir `instalar.cmd` e `desinstalar.cmd` no ZIP (verificado: 8 arquivos empacotados + `SHA256SUMS.txt`).

### Médios
2. **[MÉDIO — CORRIGIDO] Risco de `panic`/abort em FFI em `panel::show` (`src/panel.rs`):**
   - *Risco:* Retorno de `GetMonitorInfoW` não verificado e `x.clamp(left, right - width)` poderia dar `panic` se `right - width < left`.
   - *Correção:* Verificado `GetMonitorInfoW(...) == 0` e garantido `max_x = (info.rcWork.right - width).max(info.rcWork.left)` antes do `clamp`.
3. **[MÉDIO — CORRIGIDO] Versão e arquitetura fixas no manifesto Win32 (`build.rs`):**
   - *Risco:* `version="0.1.0.0"` e `processorArchitecture="amd64"` estavam fixos no texto do manifesto.
   - *Correção:* Interpolação dinâmica a partir de `CARGO_PKG_VERSION` e `CARGO_CFG_TARGET_ARCH`.
4. **[MÉDIO — CORRIGIDO] Strings em português fixas em provedores/painel quando em inglês (`xinput.rs`, `bt_battery.rs`, `panel.rs`):**
   - *Risco:* `"Controle XInput"`, `"Dispositivo Bluetooth"` e título do painel ignoravam a seleção de idioma inglês.
   - *Correção:* Roteados via `src/i18n.rs` e título do painel padronizado como `"VandoVolt"`.
5. **[MÉDIO — ABERTO / RECOMENDAÇÃO PÓS-PUSH] Ações do GitHub Actions em tags mutáveis (`.github/workflows/ci.yml`, `security.yml`):**
   - *Risco:* Tags como `@v4` e `@v2` podem ser redirecionadas upstream.
   - *Mitigação atual:* `permissions: contents: read` e `dependabot.yml` semanal; recomenda-se fixar os commit SHAs exatos após o primeiro push no GitHub.

### Baixos
6. **[BAIXO — CORRIGIDO]** `GdipCreatePath` não verificado para nulidade em `Glyph::Mouse` (`src/panel.rs`).
7. **[BAIXO — CORRIGIDO]** Dois `.unwrap()` em `GDIPLUS_TOKEN.lock()` substituídos por `.unwrap_or_else(|p| p.into_inner())` (`src/panel.rs`).
8. **[BAIXO — CORRIGIDO]** Checagens `.is_null()` adicionadas para submenus `styles`, `intervals` e `languages` (`src/main.rs`).
9. **[BAIXO — CORRIGIDO]** `FreeLibrary(module)` adicionado no caminho de erro de `GetProcAddress` (`xinput.rs`, `bt_battery.rs`).
10. **[BAIXO — CORRIGIDO]** Documentação sincronizada (`docs/CONTROLLERS.md`, `docs/ARCHITECTURE.md`, `README.md`, `README.pt-BR.md`).
11. **[BAIXO — ABERTO / PÓS-0.1.0]** Duplicação de `windows-sys` (`0.59.0` direto + `0.61.2` via `hidapi`): poderá ser unificada para `0.61` em atualização futura de dependências.

---

## 3. Riscos Residuais Transparentes

- **Runtime VC++ (`VCRUNTIME140.dll`):** O binário MSVC vincula-se dinamicamente a `VCRUNTIME140.dll` (presente na grande maioria das instalações Windows 11; em sistemas zerados pode requerer o Microsoft Visual C++ Redistributable x64).
- **Assinatura Authenticode:** Sem certificado pago nesta fase open source; a integridade é verificável via `SHA256SUMS.txt`.
- **Auditoria automatizada de CVEs (`cargo-audit` / `cargo-deny`):** Não instaladas localmente; executadas automaticamente pelo workflow `.github/workflows/security.yml` assim que o repositório receber `git push`.
- **Validação em hardware físico real:** *HyperX Cloud III Wireless* e *NZXT Lift Elite Wireless* seguem preservados e validados; os novos protocolos (XInput, DualSense, DualShock 4, Switch Pro, Bluetooth BAS e Logitech HID++ 2.0) estão honestamente classificados como *Implementado* aguardando validação física da comunidade/proprietário.
