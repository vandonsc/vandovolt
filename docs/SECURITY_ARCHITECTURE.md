# Arquitetura de Segurança — VandoVolt

---

## 1. Pilares Arquiteturais

1. **Superfície de Ataque Mínima:** Apenas duas dependências diretas (`hidapi 2.6.7` com backend nativo Windows e `windows-sys 0.59.0`), sem runtime web (zero Electron/WebView2), sem rede, sem scripts dinâmicos em tempo de execução e sem serviços de sistema.
2. **Privilégio Mínimo (`Least Privilege`):**
   - Manifesto Win32 incorporado em `VandoVolt.exe` via `build.rs` declarando `requestedExecutionLevel level="asInvoker" uiAccess="false"`.
   - Dados e executável instalados no perfil do usuário (`%LOCALAPPDATA%\VandoVolt`), sem escrita em `Program Files` ou `HKLM`.
3. **Carregamento Seguro de DLLs:**
   - `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` executado antes de qualquer outra API Win32 em `main()`.
   - Carregamentos dinâmicos em `src/protocols/xinput.rs` (`xinput1_4.dll` / `xinput1_3.dll`) e `src/protocols/bt_battery.rs` (`cfgmgr32.dll`) utilizam exclusivamente `LoadLibraryExW` com `LOAD_LIBRARY_SEARCH_SYSTEM32`.
4. **Isolamento de Fronteira `unsafe`:**
   - Todo o parsing de protocolos (`model.rs`, `hyperx_cloud_iii.rs`, `nzxt_lift_elite.rs`, `dualsense.rs`, `dualshock4.rs`, `nintendo_switch.rs`, `logitech_hidpp.rs`) e o gerenciador de dispositivos (`devices.rs`) são **100% Rust seguro** (zero `unsafe`).
   - Os blocos `unsafe` restringem-se exclusivamente às bordas FFI Win32 (`main.rs`, `icon.rs`, `panel.rs`, `config.rs`, `xinput.rs`, `bt_battery.rs`), com validação de ponteiros nulos, comprimentos de buffers, overflow aritmético (`checked_mul`) e liberação determinística de handles.
5. **Concorrência Livre de Deadlocks:**
   - Nenhuma aquisição aninhada entre mutexes distintos (`DEVICES`, `SETTINGS`, `PREFS`, `DATA`, `GDIPLUS_TOKEN`): `PREFS` é clonado e liberado antes de adquirir `DEVICES`.
   - Toda E/S de hardware (HID, XInput, PnP Bluetooth) ocorre na thread curta `vandovolt-poll` sem segurar nenhum mutex.
   - Recuperação de *lock poisoning* centralizada via `lock()` em `main.rs` e `unwrap_or_else(|p| p.into_inner())` em `panel.rs`.
   - Isolamento de falhas por protocolo via `catch_unwind`.
6. **Persistência e Migração Segura:**
   - `config.ini` lido com teto rígido de `64 KB` (`Read::take`), validação UTF-8 e limite de `64` preferências por dispositivo.
   - Gravação atômica via arquivo temporário + `fs::rename`.
   - Migração de `PeripheralBattery` -> `VandoVolt` preserva a origem intacta, verifica igualdade byte a byte e só remove `HKCU\...\Run\PeripheralBattery` após confirmar `HKCU\...\Run\VandoVolt`.
