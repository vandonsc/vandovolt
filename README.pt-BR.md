# VandoVolt

*Um monitor de bateria para periféricos sem fio leve, seguro e de código aberto para Windows, desenvolvido em Rust.*

[English](README.md) · [Matriz de Compatibilidade](docs/COMPATIBILITY.md) · [Política de Segurança](SECURITY.md) · [Desempenho](docs/PERFORMANCE.md)

---

## Visão Geral

O **VandoVolt** executa discretamente na área de notificação do Windows 11 (*System Tray*), exibindo o nível de bateria de mouses, headsets, teclados, controles e periféricos Bluetooth usando **APIs nativas Win32, GDI, GDI+ e DWM** — sem Electron, sem WebView2, sem serviços em segundo plano e com zero telemetria.

### Destaques

- **Extremamente leve:** ~`2,82 MB` de memória privada, `0%` de CPU em repouso, `7` objetos GDI e executável único de `371 KB` (veja as [medições reais](docs/PERFORMANCE.md)).
- **100% Offline e Privado:** Zero conexões de rede, zero analytics, zero publicidade e nenhuma atualização remota automática.
- **Segurança por Design:** Manifesto `asInvoker` (sem exigir UAC/administrador), proteção contra DLL hijacking (`LOAD_LIBRARY_SEARCH_SYSTEM32`), gravação atômica limitada a 64 KB e zero comandos proprietários desconhecidos (veja [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md) e [`docs/SECURITY_AUDIT.md`](docs/SECURITY_AUDIT.md)).
- **Visual Windows 11 (*Fluent Native*):** Suporte automático aos temas claro e escuro (`AppsUseLightTheme`), Per-Monitor DPI V2, ícones renderizados em 4× com antialiasing em 3 estilos (*Ícone + porcentagem*, *Somente porcentagem* e *Ícone com indicador de carga*) e painel flutuante sob demanda ao passar o mouse.
- **Bilíngue:** Detecção automática do idioma do Windows com suporte nativo a **Português (Brasil)** e **Inglês** selecionável pelo menu.

---

## Compatibilidade

O VandoVolt anuncia compatibilidade somente para protocolos realmente implementados e nunca inventa porcentagens exatas quando o hardware fornece apenas faixas aproximadas:

- **Testados em hardware real:** HyperX Cloud III Wireless e NZXT Lift Elite Wireless.
- **Implementados (aguardando validação física/comunidade):**
  - **Bluetooth Battery Service** nativo do Windows (`DEVPKEY_Bluetooth_Battery` — Logitech, Keychron, JBL, Microsoft, Razer/Corsair/SteelSeries/ASUS/Glorious/Redragon em modo Bluetooth, etc.)
  - **Logitech HID++ 2.0** (`0x1004` Unified Battery e `0x1000` Battery Status)
  - **Controles XInput** (Xbox, 8BitDo, GameSir, Flydigi, EasySMX, Logitech F710 em modo XInput — somente leitura, sem interferência em jogos)
  - **Sony DualSense / DualSense Edge e DualShock 4** (HID passivo somente leitura)
  - **Nintendo Switch Pro Controller e Joy-Con L/R** (HID passivo somente leitura)

Consulte a classificação completa (**Testado**, **Implementado**, **Parcial**, **Não suportado**) em [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md).

---

## Instalação (Usuários Finais — Sem Precisar Instalar Rust)

O usuário final **não** precisa instalar Rust nem Visual Studio Build Tools:

1. Baixe o pacote portátil `VandoVolt-<versão>-win64-portable.zip` (quando publicado) e valide o checksum SHA-256 em `SHA256SUMS.txt`.
2. Extraia `VandoVolt.exe` em qualquer pasta e execute diretamente — ou utilize `instalar.cmd` para instalar em `%LOCALAPPDATA%\VandoVolt` e iniciar com o Windows.
3. Clique com o botão direito em qualquer ícone para configurar estilo, intervalo (padrão: 5 minutos), idioma, visibilidade/alertas por dispositivo, painel flutuante e inicialização automática.

*(Usuários da versão legada Peripheral Battery têm suas configurações migradas automaticamente com preservação do arquivo original).*

## Compilação a partir do Código-Fonte (Desenvolvedores)

Requer Rust (`x86_64-pc-windows-msvc`), Visual Studio C++ Build Tools e Windows SDK:

```powershell
cargo test --locked
cargo build --release --locked
# Opcional: gerar ZIP portátil + SHA256SUMS.txt em dist/
powershell -ExecutionPolicy Bypass -File scripts\package_portable.ps1
```

Ou utilize `compilar.cmd` e `instalar.cmd`. `desinstalar.cmd` remove o executável instalado e a entrada de inicialização automática, preservando `%LOCALAPPDATA%\VandoVolt\config.ini`.

---

## Licença

Distribuído sob a [Licença MIT](LICENSE). Consulte também [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
