# Threat Model — VandoVolt

Data: 2026-12-28 · Versão analisada: `0.1.0`

---

## 1. Escopo e Ativos Protegidos

- **Integridade do usuário e dos periféricos:** impedir envio de comandos proprietários destrutivos ou alteração de firmware/configuração de periféricos USB HID e Bluetooth.
- **Estabilidade e disponibilidade da sessão do usuário:** evitar travamentos, consumo abusivo de memória/handles GDI, interferência em jogos ou bloqueio do `explorer.exe`.
- **Integridade da execução do processo:** prevenir sequestro de DLLs (*DLL Search-Order Hijacking*), elevação indevida de privilégios e manipulação maliciosa de `config.ini` ou da chave `HKCU\...\Run`.
- **Privacidade:** garantir operação estritamente offline sem exfiltração de dados.

---

## 2. Fronteiras de Confiança (Trust Boundaries)

1. **Dispositivo USB HID / Bluetooth -> Processo `VandoVolt.exe`:** pacotes HID recebidos (`read_timeout`) e strings/propriedades PnP Bluetooth são tratados como dados externos não confiáveis (um dispositivo USB malicioso ou firmware corrompido pode enviar frames truncados, gigantes ou com bytes fora da faixa).
2. **Sistema de arquivos (`%LOCALAPPDATA%\VandoVolt\config.ini` e legado) -> Processo `VandoVolt.exe`:** outro processo no contexto do usuário ou corrupção de disco pode alterar `config.ini` (ex.: arquivo gigante, caracteres de controle, path traversal em IDs).
3. **Registro do Windows (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`) -> Inicialização do usuário:** caminho do executável e migração da entrada legada `PeripheralBattery`.
4. **Diretório de execução (`Downloads\`, pasta portátil, etc.) -> Loader de DLLs do Windows:** potencial presença de DLLs maliciosas ao lado do executável.

---

## 3. Análise STRIDE e Mitigações

| Categoria | Ameaça Concreta | Severidade | Mitigação Implementada | Risco Residual |
| --- | --- | :---: | --- | --- |
| **Spoofing / Tampering** | Sequestro de DLL (`xinput1_4.dll`, `cfgmgr32.dll`, `gdiplus.dll`, `hid.dll`) ao executar `VandoVolt.exe` de pasta não confiável | Alta | `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` no início de `main()` + `LoadLibraryExW(..., LOAD_LIBRARY_SEARCH_SYSTEM32)` em `xinput.rs` e `bt_battery.rs`. | DLLs de importação estática (`kernel32.dll`, `user32.dll`) são protegidas por KnownDLLs do Windows; `hidapi` usa libs padrão do sistema. |
| **Tampering (Hardware)** | Envio de relatório HID proprietário para interface/dispositivo errado | Alta | Filtro estrito `(VID, PID, UsagePage, Usage)` antes de abrir/escrever; controles Sony/Nintendo são 100% passivos (0 escritas); XInput e Bluetooth BAS são 100% somente-leitura. | Risco teórico apenas se um periférico falsificar exatamente `(VID, PID, UsagePage, Usage)` de HyperX, NZXT ou Logitech HID++. |
| **Denial of Service (Parser)** | Frame HID malformado/truncado ou valor `> 100` causar `panic` ou corrupção | Média | Fatias seguras Rust (`&b[..n]`), validação explícita de tamanho mínimo e faixa (`<= 100`) em todos os parsers + isolamento por dispositivo com `catch_unwind`. | Baixo; coberto por testes unitários com payloads malformados. |
| **Denial of Service (Config)** | `config.ini` gigante (ex.: centenas de MB) ou com milhares de chaves `device.*` esgotar RAM | Média | Leitura limitada a `64 KB` (`Read::take(MAX_CONFIG_BYTES + 1)`), validação UTF-8, `is_valid_device_id` (`[a-z0-9._-]`, <= 64 chars) e teto de `64` preferências de dispositivo. | Baixo. |
| **Denial of Service (GDI/Memória)** | Vazamento de `HICON`, `HBITMAP`, `HDC`, `HPEN`, `HBRUSH`, `HRGN`, `HFONT` ou `HMENU` ao longo de dias de uso | Média | Liberação determinística de todos os recursos GDI/GDI+ em todos os caminhos (incluindo retornos antecipados em erro) + checagens de nulidade e `checked_mul`. | Deve ser acompanhado empiricamente na Etapa 07 (medição de handles/objetos GDI). |
| **Elevation of Privilege** | Elevação UAC acidental ou execução de serviço privilegiado | Baixa | Manifesto Win32 `level="asInvoker" uiAccess="false"`; instalação em `%LOCALAPPDATA%\VandoVolt` (sem admin); nenhum driver ou serviço. | Um invasor com execução já no mesmo usuário Windows tem os mesmos privilégios do usuário (fora da fronteira de processo). |
| **Information Disclosure** | Vazamento de inventário de hardware para rede | Baixa | Nenhuma crate de rede ou socket WinSock; operação 100% offline. | Nulo no código-fonte. |
