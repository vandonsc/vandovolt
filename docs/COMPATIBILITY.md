# Matriz Oficial de Compatibilidade — VandoVolt

O **VandoVolt** anuncia compatibilidade **exclusivamente** para protocolos efetivamente implementados. Nenhum dispositivo é listado como suportado apenas por aparecer no Windows, nenhum comando proprietário desconhecido é enviado a interfaces HID/Bluetooth e nenhuma porcentagem exata é inventada quando o hardware fornece apenas níveis aproximados.

Legenda de status:
- **Testado** — Protocolo implementado e validado em hardware real.
- **Implementado** — Protocolo público/documentado implementado e coberto por testes unitários, aguardando validação em hardware real.
- **Parcial** — Suportado apenas em modos padronizados (ex.: Bluetooth Battery Service ou XInput); receptores proprietários 2.4 GHz sem especificação aberta verificada não são consultados.
- **Não suportado** — Protocolo proprietário não implementado.

---

## 1. Periféricos por Fabricante (Mouses, Teclados, Headsets, Fones e Controles)

| Fabricante | Modelos / Escopo | Protocolo / Conexão | Tipo de Leitura | Status |
| --- | --- | --- | --- | :---: |
| **HyperX** | Cloud III Wireless (`03F0:05B7`, `03F0:0C9D`) | USB HID (`hyperx_cloud_iii.rs`) | Exata (`0–100%`) + Carregamento | **Testado** |
| **HyperX** | Outros headsets/periféricos Bluetooth com BAS | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Parcial** |
| **NZXT** | Lift Elite Wireless (`1E71:2101`, `1E71:2129`) | USB HID (`nzxt_lift_elite.rs`) | Exata (`0–100%`) + Carregamento | **Testado** |
| **Logitech** | Mouses, teclados e headsets HID++ 2.0 (Lightspeed, Unifying, Bolt, USB — `VID 0x046D`, `UsagePage 0xFF00`) | Logitech HID++ 2.0 (`logitech_hidpp.rs`: features `0x1004` e `0x1000`) | Exata (`0–100%`) ou Aproximada + Carregamento | **Implementado** |
| **Logitech** | Mouses, teclados e headsets Bluetooth (ex.: MX Master, MX Keys) | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Implementado** |
| **Logitech** | F710 Wireless Gamepad (modo XInput) | XInput (`xinput.rs`) | Aproximada (`CR`/`BX`/`MD`/`CH`) | **Implementado** |
| **Keychron** | Teclados mecânicos sem fio (séries K, Q Pro, V Max) em modo Bluetooth | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Parcial** *(somente Bluetooth; dongles 2.4 GHz proprietários não suportados)* |
| **JBL** | Fones e headsets Bluetooth (Quantum, Tune, Live, Tour) | Bluetooth Battery Service / HFP (`bt_battery.rs`) | Exata (`0–100%`) | **Parcial** *(somente Bluetooth; dongles USB proprietários não suportados)* |
| **Microsoft** | Mouses, teclados e acessórios Bluetooth / Surface | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Implementado** |
| **Xbox (Microsoft)** | Controles Xbox 360 / One / Series X\|S | XInput (`xinput.rs`) e Bluetooth BAS (`bt_battery.rs`) | Aproximada (XInput) / Exata (BT BAS) | **Implementado** |
| **Sony** | DualSense (`054C:0CE6`), DualSense Edge (`054C:0DF2`), DualShock 4 (`054C:05C4`, `09CC`, `0BA0`) | USB HID passivo (`dualsense.rs`, `dualshock4.rs`) | Aproximada + Carregamento | **Implementado** |
| **Nintendo** | Switch Pro Controller (`057E:2009`), Joy-Con L/R (`2006`, `2007`) | USB/BT HID passivo (`nintendo_switch.rs`) | Aproximada + Carregamento | **Implementado** |
| **8BitDo / GameSir / Flydigi / EasySMX** | Controles sem fio em modo XInput ou Bluetooth BAS | XInput (`xinput.rs`) / Bluetooth BAS (`bt_battery.rs`) | Aproximada (XInput) / Exata (BT BAS) | **Parcial** *(modos proprietários D-Input/2.4 GHz não suportados)* |
| **Razer** | Periféricos em modo Bluetooth com BAS (ex.: Basilisk, Orochi, BlackWidow BT, Barracuda BT) | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Parcial** *(dongles HyperSpeed 2.4 GHz proprietários: **Não suportado**)* |
| **Corsair** | Periféricos em modo Bluetooth com BAS (ex.: K63, Dark Core, HS/Virtuoso BT) | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Parcial** *(dongles Slipstream 2.4 GHz proprietários: **Não suportado**)* |
| **SteelSeries** | Periféricos em modo Bluetooth com BAS (ex.: Aerox, Rival, Arctis Nova BT) | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Parcial** *(dongles Quantum 2.4 GHz proprietários: **Não suportado**)* |
| **ASUS (ROG)** | Periféricos em modo Bluetooth com BAS | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Parcial** *(dongles Omni/2.4 GHz proprietários: **Não suportado**)* |
| **Glorious** | Periféricos em modo Bluetooth com BAS | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Parcial** *(dongles 2.4 GHz proprietários: **Não suportado**)* |
| **Redragon** | Periféricos em modo Bluetooth com BAS | Bluetooth Battery Service (`bt_battery.rs`) | Exata (`0–100%`) | **Parcial** *(dongles 2.4 GHz proprietários: **Não suportado**)* |

---

## 2. Notas Técnicas sobre Protocolos Investigados

1. **Bluetooth Battery Service (`src/protocols/bt_battery.rs`):**
   - Utiliza a API nativa do Windows `cfgmgr32.dll` (`CM_Get_Device_ID_ListW` com `CM_GETIDLIST_FILTER_PRESENT`, `CM_Locate_DevNodeW` e `CM_Get_DevNode_PropertyW` para `DEVPKEY_Bluetooth_Battery`).
   - Somente dispositivos Bluetooth atualmente presentes que efetivamente reportam um byte de bateria válido (`0..=100`) são exibidos.
   - Em controles Xbox conectados via Bluetooth, o dispositivo pode aparecer simultaneamente via Bluetooth BAS (porcentagem exata) e XInput (nível aproximado); qualquer ícone individual pode ser ocultado no submenu *Dispositivos → <nome> → Mostrar ícone na área de notificação*.
2. **Logitech HID++ 2.0 (`src/protocols/logitech_hidpp.rs`):**
   - Baseado na especificação pública do protocolo Logitech HID++ 2.0 e na documentação do driver `hid-logitech-hidpp` do kernel Linux (implementado de forma independente em Rust, sem cópia de código GPL).
   - Consulta estritamente a coleção vendor-specific `VID 0x046D`, `UsagePage 0xFF00`, `Usage 0x0002`, usando apenas as consultas somente-leitura `0x0000` (`IRoot::GetFeature`), `0x1004` (`UNIFIED_BATTERY`) e `0x1000` (`BATTERY_STATUS`).
3. **Dongles 2.4 GHz proprietários (Razer, Corsair, SteelSeries, ASUS, Keychron, Glorious, Redragon):**
   - Projetos open source de referência (como *OpenRazer*, *ckb-next*, *HeadsetControl* e *rivalcfg*) utilizam protocolos proprietários obtidos por engenharia reversa com pacotes específicos por PID e checksums/estados de firmware próprios.
   - Por segurança e respeito às regras do projeto (*"Nunca enviar comandos proprietários desconhecidos ou não verificados"*), esses dongles 2.4 GHz permanecem classificados como **Não suportado** até que exista protocolo verificado por modelo/PID específico com validação em hardware real.
