# Arquitetura do VandoVolt

Estado: Etapa 03 (arquitetura dinâmica e extensível).

## Módulos

| Módulo | Responsabilidade |
| --- | --- |
| `src/model.rs` | Modelo de domínio: `DeviceId`, `DeviceInfo`, `Category`, `Connection`, `Battery` (`Exact` / `Approximate` / `Unknown`), `ChargeState`, `Reading`. |
| `src/protocols/mod.rs` | Registro de protocolos (`Descriptor`) e filtro estrito `(VID, PID, UsagePage, Usage)`. |
| `src/protocols/hid_io.rs` | Utilitários HID comuns (`drain`, `receive` com janela de 1,5 s). |
| `src/protocols/hyperx_cloud_iii.rs` | Protocolo validado do HyperX Cloud III Wireless (bytes inalterados). |
| `src/protocols/nzxt_lift_elite.rs` | Protocolo validado do NZXT Lift Elite Wireless (bytes inalterados). |
| `src/protocols/xinput.rs` | Provedor somente-leitura via `XInputGetBatteryInformation` (`System32`). |
| `src/protocols/dualsense.rs` | Leitor HID passivo (0 escritas) para Sony DualSense / DualSense Edge. |
| `src/protocols/dualshock4.rs` | Leitor HID passivo (0 escritas) para Sony DualShock 4. |
| `src/protocols/nintendo_switch.rs` | Leitor HID passivo (0 escritas) para Nintendo Switch Pro e Joy-Con L/R. |
| `src/protocols/bt_battery.rs` | Leitor passivo do Bluetooth Battery Service (`cfgmgr32.dll` / `DEVPKEY_Bluetooth_Battery`). |
| `src/protocols/logitech_hidpp.rs` | Protocolo público Logitech HID++ 2.0 (`0x1004` Unified Battery e `0x1000` Battery Status). |
| `src/devices.rs` | Descoberta (`detect`) e varredura (`scan`) unificando HID, Logitech HID++, XInput e Bluetooth BAS, com deduplicação e isolamento (`catch_unwind`). |
| `src/main.rs` | Estado por dispositivo, ícones dinâmicos na bandeja, menu e submenu *Dispositivos*, alertas, temporizadores e mensagens do Windows. |
| `src/config.rs` | Preferências globais e individuais em `config.ini`, migração e inicialização automática. |
| `src/icon.rs` / `src/panel.rs` | Renderização vetorial de headset, mouse, teclado, gamepad e símbolo genérico, diferenciando níveis exatos e aproximados (`CR`/`BX`/`MD`/`AL`/`CH`). |

## Fluxo

```mermaid
flowchart LR
    A["WM_TIMER / clique / WM_DEVICECHANGE / retomada"] --> B["poll(): thread curta"]
    B --> C["devices::scan()"]
    C --> D["protocols::find + read"]
    D --> E["apply_scan(): mescla por DeviceId"]
    E -->|mudou| F["UPDATE"]
    F --> G["sync_icons() + check_alerts()"]
```

- **Identificador estável:** o `id` do protocolo (por exemplo `hyperx-cloud-iii-wireless`). Interfaces do mesmo dispositivo (dongle e cabo, PIDs diferentes) são agrupadas; prevalece a primeira leitura válida, substituída apenas por uma leitura em carregamento (regra original).
- **IDs da bandeja:** HyperX = `1` e NZXT = `2`, preservados para manter as preferências de posição do Windows. Novos dispositivos recebem um ID estável derivado de hash FNV-1a no intervalo `0x1000–0xEFFF` (cabe em 16 bits, exigido por `NOTIFYICON_VERSION_4`). O ícone da marca (`uID 100`) aparece somente quando nenhum ícone de dispositivo está visível, mantendo o menu acessível.
- **Presença:** o dispositivo está presente quando alguma interface compatível é enumerada. Sem resposta (por exemplo, headset desligado com o dongle conectado), o ícone fica cinza. Quando a interface desaparece, o ícone é removido e a última leitura válida fica guardada para o painel.
- **Conexão e desconexão:** `WM_DEVICECHANGE` (`DBT_DEVNODES_CHANGED`) e `WM_POWERBROADCAST` (`PBT_APMRESUMEAUTOMATIC`) disparam uma nova varredura com debounce de 1,5 s. Não há polling adicional.
- **Concorrência:** a E/S HID acontece sem nenhum lock. A mescla é curta. Locks envenenados são recuperados (`lock()`), e pedidos durante uma varredura são reagendados (`PENDING`).
- **Isolamento de falhas:** a falha ou o `panic` de um protocolo afeta somente o dispositivo correspondente. Se a enumeração HID falhar, o estado anterior é mantido.

## Preferências individuais

No submenu *Dispositivos → <nome>* é possível escolher se o ícone aparece na bandeja e se os alertas de bateria baixa ficam ativos. Os valores são gravados no `config.ini` somente quando diferem do padrão:

```ini
device.nzxt-lift-elite-wireless.visible=false
device.nzxt-lift-elite-wireless.alerts=true
```

IDs são validados (`[a-z0-9._-]`, até 64 caracteres) e o arquivo aceita no máximo 64 entradas de dispositivo.

## Como adicionar um protocolo

1. Crie `src/protocols/<fabricante_modelo>.rs` com um `pub const DESCRIPTOR: Descriptor`.
2. `matches` deve verificar exatamente `(VID, PID, UsagePage, Usage)`. Nunca escreva em interfaces genéricas.
3. `read` deve enviar somente consultas de telemetria documentadas ou verificadas, validar o tamanho e os intervalos de cada resposta e retornar `Battery::Approximate` quando o hardware informar apenas faixas.
4. Registre o descritor em `protocols::ALL` e adicione testes de parsing com frames válidos e inválidos.
5. Atualize a matriz de compatibilidade e só classifique o modelo como **testado** depois da validação em hardware real.

## Limitações conhecidas (Etapa 03)

- Duas unidades idênticas do mesmo modelo são tratadas como um único dispositivo, porque o identificador vem do modelo, não do número de série (comportamento original preservado).
- Leituras aproximadas aparecem como texto no painel e no tooltip. Na bandeja compacta, elas usam o estado neutro (`--`) até existir um protocolo aproximado real (Etapa 04).
- Categorias sem símbolo próprio (teclado, controle e outros) usam a representação numérica na bandeja e um símbolo de bateria no painel.
