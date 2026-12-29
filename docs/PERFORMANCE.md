# Desempenho e Confiabilidade — VandoVolt (Etapa 07)

Data das medições: 2026-12-28 · Versão medida: `0.1.0` (`VandoVolt.exe`, perfil `release` com `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `strip = true`)  
Ambiente: Windows 11 (`x86_64-pc-windows-msvc`), Rust `1.100.0`, MSVC `14.29.30133`, Windows SDK `10.0.26100.0`.

> **Transparência metodológica:** Todos os números abaixo foram obtidos de medições reais executadas neste sistema. Métricas que dependem de interação visual direta (painel aberto por hover, reinício manual do `explorer.exe` e suspensão física do Windows) estão explicitamente marcadas como validação manual pendente — nenhum benchmark foi inventado.

---

## 1. Medições Reais de Recursos (`VandoVolt.exe` Release)

### 1.1. Binário e Inicialização

| Métrica | Valor Medido | Referência Histórica |
| --- | --- | --- |
| Tamanho do executável (`VandoVolt.exe`) | **`379.904 bytes` (`371,00 KB`)** | `312.832 bytes` (`305,50 KB` no baseline Etapa 01) |
| Tempo de inicialização (processo -> janela `VandoVoltMessageWindow` pronta) | **`104 ms`** | — |
| Encerramento limpo via `WM_CLOSE` | **`exitCode = 0`** (`True`) | — |

### 1.2. Consumo em Execução (Painel Fechado)

| Instante | Memória Privada | Working Set | CPU Total Acumulada | Threads | Handles | Objetos GDI | Objetos USER |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **T+0,5 s** *(após boot + varredura inicial)* | **2,82 MB** | **15,67 MB** | **62,50 ms** | 9 | 237 | **7** | **8** |
| **T+4,0 s** *(repouso 1)* | **2,82 MB** | **15,67 MB** | **62,50 ms** | 9 | 237 | **7** | **8** |
| **T+7,0 s** *(repouso 2)* | **2,82 MB** | **15,67 MB** | **62,50 ms** | 9 | 237 | **7** | **8** |
| **Delta em repouso (T+4,0 s -> T+7,0 s)** | **0,00 MB** | **0,00 MB** | **0,00 ms (0,00% CPU)** | **0** | **0** | **0** | **0** |

*Comparação histórica:* Versão anterior (2 dispositivos fixos): `~2,33 MB` de memória privada e `~15,43 MB` de working set. Mesmo após a arquitetura dinâmica, XInput, DualSense, DualShock 4, Switch Pro, Bluetooth Battery Service, Logitech HID++ 2.0, ícones de gamepad/teclado e hardening de segurança, o acréscimo real foi de apenas **`+0,49 MB` de memória privada** e **`+0,24 MB` de working set**, mantendo **0,00% de CPU em repouso**.

### 1.3. Consumo com Painel Aberto vs Fechado

- **Painel fechado (medido acima):** `2,82 MB` privada / `15,67 MB` working set / `7` objetos GDI / `8` objetos USER.
- **Painel aberto (hover):** *Pendente de medição manual pelo proprietário* no Gerenciador de Tarefas / Process Explorer durante o hover sobre um ícone (o painel usa double-buffering GDI/GDI+ alocado sob demanda apenas durante `WM_PAINT` e liberado imediatamente ao término de `EndPaint`).

---

## 2. Teste Automatizado de Estresse e Vazamento de Recursos GDI/USER

Executado via `cargo test --locked` (`icon::tests::creates_and_destroys_icons_across_all_glyphs_styles_and_dpis_without_gdi_leaks`):

- **Cenário:** 2 rodadas completas de **240 ícones** cada (480 ícones totais), cobrindo todos os **5 glifos** (`Headset`, `Mouse`, `Keyboard`, `Gamepad`, `Generic`), **3 estilos** (`IconPercent`, `Percent`, `Gauge`), **4 estados** (indisponível, bateria baixa, carregando, aproximado) e **4 tamanhos/DPIs** (`16`, `24`, `32`, `48` px).
- **Verificação:** `GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS)` e `GR_USEROBJECTS` comparados antes e depois da 2ª rodada de 240 ícones.
- **Resultado:** **APROVADO — Delta exato de `0` objetos GDI e `0` objetos USER.**

---

## 3. Matriz de Confiabilidade e Resiliência

| Cenário | Mecanismo Implementado | Validação Automatizada | Validação Manual (Hardware / UI) |
| --- | --- | --- | --- |
| **Conexão e desconexão** | `WM_DEVICECHANGE` (`DBT_DEVNODES_CHANGED`) com debounce de `1500 ms`; criação/remoção dinâmica de ícones e preservação do `uid` estável | Testado (`apply_scan` em `main.rs`) | Recomendado testar plug/unplug real |
| **Dispositivos em suspensão** | Mantém presença e retém `last_valid` com timestamp por dispositivo para o painel | Testado (`handles_multiple_devices_sleep_and_disconnect_cycles`) | Recomendado validar com headset/mouse em standby |
| **Reinicialização do Explorer** | Mensagem `TaskbarCreated` reseta `icon_shown` e recria todos os ícones ativos | Revisado no código (`window_proc`) | Recomendado reiniciar `explorer.exe` no Gerenciador de Tarefas |
| **Retomada do Windows (Sleep/Hibernate)** | `WM_POWERBROADCAST` tratando `PBT_APMRESUMEAUTOMATIC` e `PBT_APMRESUMESUSPEND` com debounce de `1500 ms` | Revisado no código (`window_proc`) | Recomendado testar após suspender o PC |
| **Mudança de tema (claro/escuro)** | `WM_SETTINGCHANGE` oculta painel aberto (`hide_panel`), relê `AppsUseLightTheme` e regenera ícones | Revisado no código (`window_proc`, `panel.rs`) | Recomendado alternar tema no Windows 11 |
| **Alteração de DPI / Monitor** | `PerMonitorV2`, `WM_DPICHANGED` / `WM_DISPLAYCHANGE`, `window_dpi()` com fallback `96` | Testado para 16/24/32/48 px em `icon.rs` | Recomendado testar troca de escala (100% / 125% / 150%) |
| **Múltiplos dispositivos simultâneos** | Gerenciamento dinâmico em `Vec<Entry>`, IDs únicos em 16 bits e limite defensivo de 64 no menu | Testado com 12 dispositivos simultâneos (`main.rs`) | Recomendado testar com 2+ dispositivos reais |
| **Falhas de comunicação / relatórios inválidos** | `catch_unwind` por provedor/dispositivo, recuperação de *lock poisoning*, validação de tamanho/faixa em todos os parsers | Testado (29/29 testes unitários aprovados) | Validado em conjunto com testes de hardware |
