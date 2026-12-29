# Relatório de Auditoria de Segurança — VandoVolt (Etapa 06)

Data da auditoria: 2026-12-28 · Versão auditada: `0.1.0`

---

## 1. Escopo da Auditoria

Foram auditados todos os módulos do repositório (`build.rs`, `src/main.rs`, `src/model.rs`, `src/config.rs`, `src/devices.rs`, `src/icon.rs`, `src/panel.rs`, `src/protocols/*.rs`), scripts (`.cmd`), manifesto/metadados do executável e árvore de dependências (`Cargo.toml` e `Cargo.lock`).

---

## 2. Auditoria de Blocos `unsafe` e Ponteiros/Buffers

| Módulo | Uso de `unsafe` | Resultado da Auditoria e Hardening Aplicado |
| --- | --- | --- |
| `src/model.rs`, `src/devices.rs`, `src/protocols/{hid_io,hyperx_cloud_iii,nzxt_lift_elite,dualsense,dualshock4,nintendo_switch,logitech_hidpp}.rs` | **0 blocos `unsafe`** | 100% Rust seguro. Validações explícitas de tamanho mínimo e faixa (`<= 100`) antes de indexar buffers. |
| `src/icon.rs` | GDI (`CreateDIBSection`, `CreateCompatibleDC`, `from_raw_parts_mut`, `CreateIconIndirect`) | **Endurecido na Etapa 06:** adicionado `output.clamp(16, 256)`, `checked_mul` para `size * size`, verificação de `!screen.is_null()`, `!source_bits.is_null()`, `!dc.is_null()`, `!pen.is_null()`, `!target_bits.is_null()`, `!mask.is_null()`, liberação garantida em todos os retornos antecipados e comentários `// SAFETY:`. |
| `src/panel.rs` | Win32/DWM/GDI/GDI+ (`BeginPaint`, `GdipCreateFromHDC`, `GdipCreatePath`, `GdipCreateSolidFill`) | **Endurecido na Etapa 06:** adicionado fallback `window_dpi() -> 96`, checagens de `client.right/bottom > 0`, `!target.is_null()`, `!memory.is_null()`, `!bitmap.is_null()`, `!path.is_null()` e `!brush.is_null()`. |
| `src/main.rs` | Win32 Shell/Window/Mutex/LibraryLoader | **Endurecido na Etapa 06:** adicionado `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` no início de `main()`; `copy_w` garante terminação NUL em `szTip`/`szInfo`/`szInfoTitle`; `DestroyMenu` libera submenus anexados; `DestroyIcon` libera `HICON` após `Shell_NotifyIconW`. |
| `src/config.rs` | Registry (`RegGetValueW`, `RegCreateKeyExW`, `RegSetValueExW`, `RegDeleteValueW`) | Buffers UTF-16 terminados em NUL com tamanho exato `(value.len() * 2) as u32`; `RegCloseKey` chamado em todos os caminhos; leitura limitada a `64 KB` e escrita atômica. |
| `src/protocols/xinput.rs` | `LoadLibraryExW`, `GetProcAddress`, `transmute`, chamada `XInputGetBatteryInformation` | Carregamento restrito a `System32` (`LOAD_LIBRARY_SEARCH_SYSTEM32`); assinatura `extern "system"` correspondente à documentação oficial Win32; estrutura `#[repr(C)]`. |
| `src/protocols/bt_battery.rs` | `LoadLibraryExW`, `GetProcAddress`, `CM_*` (`cfgmgr32.dll`) | Carregamento restrito a `System32`; limites máximos defensivos (`MAX_ID_LIST_CHARS = 512 KiB`, `MAX_STRING_BYTES = 1024`); validação de `prop_type` e `value <= 100`. |

---

## 3. Revisão de Timeouts, Concorrência e Vazamentos

- **Timeouts:**
  - `hid_io::receive` (HyperX/NZXT): janela máxima de `1500 ms` com fatias de `100 ms` (`read_timeout`).
  - `hid_io::receive_passive` (DualSense/DualShock 4/Switch): janela máxima de `250 ms` com fatias de `40 ms`.
  - `logitech_hidpp::hidpp_query`: janela máxima de `160 ms` com fatias de `40 ms` e saída imediata em erro HID++ (`0xFF`/`0x8F`).
  - `close_legacy_instance`: `SendMessageTimeoutW` com `1000 ms` e `SMTO_ABORTIFHUNG | SMTO_BLOCK`.
- **Concorrência / Deadlocks:**
  - Hierarquia sem aninhamento entre `DEVICES`, `SETTINGS` e `PREFS`; E/S de hardware sempre fora de locks; guarda atômica `BUSY` + fila única `PENDING` impedem explosão de threads.
- **Permissões do Executável:**
  - Manifesto Win32 incorporado via `build.rs` com `level="asInvoker" uiAccess="false"`, eliminando elevação heurística do Windows.

---

## 4. Auditoria de Dependências (`Cargo.lock`)

- **Ferramentas automatizadas:** `cargo audit` e `cargo deny` foram verificados no ambiente e **não estão instalados localmente** (`no such command: audit / deny`). Deverão ser executados no pipeline de CI na Etapa 08 (ou após instalação local).
- **Revisão manual do `Cargo.lock` (11 crates totais):**
  - `hidapi 2.6.7` (`default-features = false, features = ["windows-native"]`, MIT) — versão recente usando diretamente APIs nativas Win32 (`hid.dll`/`setupapi.dll`), sem `libusb`.
  - `windows-sys 0.59.0` (direto) e `windows-sys 0.61.2` (transitivo via `hidapi`) — bindings FFI oficiais da Microsoft (MIT/Apache-2.0).
  - Crates de build padrão do ecossistema Rust: `cc 1.11.2`, `find-msvc-tools 0.1.15`, `shlex 2.0.1`, `pkg-config 0.3.34`, `cfg-if 1.0.5`, `libc 0.2.191`, `windows-targets 0.52.6`, `windows-link 0.2.1`.
  - Nenhuma dependência de rede, criptografia customizada, serialização complexa ou runtime web.

---

## 5. Riscos Residuais Reconhecidos

1. `cargo audit` e `cargo deny check` ainda não foram executados localmente por ausência dessas subcomandos instalados no ambiente.
2. O executável ainda não possui assinatura digital Authenticode (esperado para projeto open source em desenvolvimento; checksums SHA-256 serão fornecidos na Etapa 08).
3. A biblioteca C embarcada do `hidapi` (`windows-native`) é compilada via `cc` como código C nativo fora do verificador de borrow do Rust, devendo ser mantida atualizada.
4. O aplicativo nunca deve ser declarado invulnerável; novas integrações de protocolo devem passar pela mesma revisão de fronteiras, timeouts e filtros estritos.
