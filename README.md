# VandoVolt 0.1.0

*A lightweight, secure and open-source wireless peripheral battery monitor for Windows, built with Rust.*

**VandoVolt** é um monitor de bateria para periféricos sem fio leve, seguro e de código aberto para Windows 11 (`x86_64`), desenvolvido em Rust com APIs nativas Win32/GDI/GDI+ e `hidapi`. A arquitetura é dinâmica: cada dispositivo compatível detectado recebe seu próprio ícone na área de notificação. Protocolos validados em hardware real: **HyperX Cloud III Wireless** e **NZXT Lift Elite Wireless**; protocolos de controles implementados (somente leitura, sem interferência em jogos): **XInput** (Xbox, 8BitDo, GameSir, Flydigi, EasySMX, Logitech em modo XInput), **Sony DualSense / DualShock 4** e **Nintendo Switch Pro / Joy-Con** (detalhes em [`docs/CONTROLLERS.md`](docs/CONTROLLERS.md)).

## Compilação e instalação

1. Instale o Rust com o toolchain MSVC (`x86_64-pc-windows-msvc`), o Visual Studio Build Tools (C++) e o Windows SDK.
2. Execute `compilar.cmd` (usa `--locked` para garantir reprodutibilidade com `Cargo.lock`).
3. Feche NGENUITY, NZXT CAM e outros softwares que disputem acesso aos mesmos dispositivos HID.
4. Execute `target\x86_64-pc-windows-msvc\release\VandoVolt.exe` diretamente ou utilize `instalar.cmd` para instalar em `%LOCALAPPDATA%\VandoVolt\VandoVolt.exe` e configurar a inicialização automática com o Windows.

`instalar.cmd` encerra graciosamente instâncias anteriores em execução (incluindo versões legadas do *Peripheral Battery*) antes de atualizar o executável. `desinstalar.cmd` encerra o aplicativo, remove o executável instalado e limpa as entradas de inicialização automática, preservando as preferências locais em `%LOCALAPPDATA%\VandoVolt\config.ini`.

## Uso

- Cada periférico compatível conectado ganha seu próprio ícone e tooltip (`VandoVolt — <Dispositivo>: <Estado>`). O ícone aparece ao conectar e some ao desconectar; quando nenhum ícone de dispositivo está visível, o ícone da marca VandoVolt mantém o menu acessível.
- O submenu **Dispositivos** mostra estado, fabricante, modelo, categoria e conexão de cada dispositivo, com opções individuais para mostrar o ícone e ativar alertas.
- Clique com o botão esquerdo em qualquer ícone para atualizar imediatamente.
- Clique com o botão direito para abrir o menu de configurações do **VandoVolt**.
- Estilos disponíveis: **Ícone + porcentagem**, **Somente porcentagem** e **Ícone com indicador de carga**.
- Os ícones são renderizados em resolução 4× e reduzidos com transparência alpha para suavizar curvas, texto e contornos.
- A geometria visual segue proporções inspiradas em ícones Fluent/Lucide, com traços de aproximadamente 2 px no tamanho final e ocupação de até 94% da área útil.
- O estilo “Ícone + porcentagem” combina a silhueta do periférico com um badge escuro compacto de alto contraste no canto inferior direito exibindo o valor numérico.
- No estilo de indicador proporcional, a carga é preenchida dentro do mouse ou das conchas do headset, mantendo contorno neutro independente (off-white quando conectado e cinza quando indisponível) e área interna recuada.
- Intervalos disponíveis: 1, 5, 10, 15 ou 30 minutos (padrão: **5 minutos**).
- Por padrão, manter o ponteiro sobre um ícone abre após ~500 ms um painel flutuante compacto com dispositivo, estado de conexão, carga, barra de progresso e tempo desde a última atualização. A opção pode ser desativada pelo menu.
- O painel segue a direção “Fluent Native”, acompanha `AppsUseLightTheme` e usa superfície neutra para o periférico, status com indicador visual e texto, porcentagem em destaque e progresso arredondado.
- Escala tipográfica do painel: dispositivo em 15,5 px bold, status em 12,5 px, bateria em 32 px bold e última atualização em 12 px.
- As preferências são gravadas de forma atômica em `%LOCALAPPDATA%\VandoVolt\config.ini`.
- Branco indica estado normal, vermelho indica 10% ou menos, verde indica carregamento e cinza indica dispositivo indisponível.
- Os alertas de bateria baixa (`VandoVolt — Bateria baixa`) são emitidos uma vez por ciclo, até o nível subir acima de 10% ou o dispositivo entrar em carregamento.

O aplicativo mantém apenas uma janela Win32 invisível para receber mensagens (`VandoVoltMessageWindow`) e previne múltiplas instâncias via mutex `Local\VandoVolt`. Os ícones são recriados após a mensagem `TaskbarCreated`, enviada quando o Explorer restaura a barra de tarefas.

## Desempenho e limitações

- Não há polling de interface, animação contínua, navegador, rede, serviço de sistema ou injeção no Explorer.
- A consulta HID ocorre em uma thread curta no intervalo configurado; os ícones só são regenerados quando estado, estilo, DPI ou configurações visuais mudam.
- O painel usa uma janela Win32 temporária sem ativação (`VandoVoltHoverPanel`), fora do `Alt+Tab`, posicionada a partir de `Shell_NotifyIconGetRect`. Nenhuma consulta HID é realizada ao exibi-lo.
- A apresentação do painel é renderizada com GDI+ em modo antialias, incluindo curvas, superfícies, progresso e tipografia `Segoe UI Variable Text` / `Segoe UI`.
- Os símbolos ampliados do painel são vetores GDI+ próprios e não reutilizam o `HICON` compacto.
- A visibilidade e a ordem dos ícones são controladas pelo próprio Windows.
- Caso o Windows não forneça a posição do ícone, o aplicativo ativa automaticamente o tooltip nativo como fallback.
- Aparência, DPI por monitor e consumo de recursos devem ser confirmados visualmente no sistema de destino; a compilação automatizada não substitui essa validação.

## Prévias de design

As prévias em escala 2× ficam em `design/previews/`, cobrindo temas claro e escuro, headset e mouse, bateria baixa, estado normal e carregamento (`design/generate_previews.ps1`). As matrizes `tray-mouse-states.png` e `tray-headset-states.png` mostram o indicador integrado em diferentes níveis e estados (`design/generate_tray_state_previews.ps1`).

## Protocolos

Os protocolos ficam em `src/protocols/`, com um módulo por família de dispositivos, e são selecionados por filtro estrito `(VID, PID, UsagePage, Usage)`. Eles usam apenas consultas de telemetria e não alteram firmware nem configurações dos periféricos. A arquitetura, o fluxo de detecção e o guia para novos protocolos estão em [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md). A compatibilidade é anunciada somente para protocolos efetivamente implementados.

## Migração de versões anteriores (Peripheral Battery -> VandoVolt)

- **Encerramento automático do legado:** Ao iniciar, `VandoVolt.exe` verifica se existe uma instância ativa do antigo *Peripheral Battery* (`PeripheralBatteryMessageWindow`) e solicita seu encerramento limpo (`WM_CLOSE`), removendo os ícones antigos da bandeja e evitando concorrência HID.
- **Configurações (`config.ini`):** Na primeira execução (ou via `instalar.cmd`), se `%LOCALAPPDATA%\VandoVolt\config.ini` ainda não existir, `%LOCALAPPDATA%\PeripheralBattery\config.ini` é validado (limite de 64 KB e UTF-8 válido), copiado com verificação byte a byte e promovido atomicamente para `%LOCALAPPDATA%\VandoVolt\config.ini`. O arquivo antigo é preservado intacto e uma configuração existente do VandoVolt nunca é sobrescrita.
- **Inicialização com o Windows (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`):** A entrada legada `PeripheralBattery` só é removida após a confirmação de que a entrada `VandoVolt` está gravada com sucesso (ou imediatamente removida caso `VandoVolt` já esteja registrada), impedindo inicializações duplicadas.

Código-fonte e acompanhamento do projeto: [github.com/vandonsc/vandovolt](https://github.com/vandonsc/vandovolt) (branch de desenvolvimento: `development`).

## Identidade visual

A identidade visual do **VandoVolt** fica em `assets/branding/`:
- `vandovolt-mark.png`: marca principal minimalista combinando a letra **V** geométrica com um raio de energia em fundo transparente (32-bpp ARGB).
- `vandovolt.ico`: ícone multirresolução (16, 24, 32, 48, 64, 128 e 256 px) incorporado juntamente aos metadados `VERSIONINFO` do `VandoVolt.exe` durante a compilação via `build.rs`.

Os ícones funcionais de periféricos no System Tray e o painel flutuante mantêm integralmente seu design validado.
