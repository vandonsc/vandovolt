# Suporte a Controles Sem Fio — VandoVolt (Etapa 04)

Este documento registra a investigação técnica de APIs do Windows e protocolos de controles sem fio, os provedores efetivamente implementados e a matriz honesta de compatibilidade (separando claramente **protocolo implementado** de **validado em hardware real**).

---

## 1. Investigação de APIs e Tecnologias no Windows 11

| Tecnologia | Avaliação Técnica | Decisão no VandoVolt |
| --- | --- | --- |
| **XInput (`XInputGetBatteryInformation`)** | DLL nativa do Windows (`xinput1_4.dll` / `xinput1_3.dll`), consulta 100% somente-leitura por slot (`0..=3`), sem alterar estado, vibração ou entradas em jogos. Expõe 4 níveis discretos (`EMPTY`, `LOW`, `MEDIUM`, `FULL`). | **Implementado** (`src/protocols/xinput.rs`) com carregamento seguro via `LOAD_LIBRARY_SEARCH_SYSTEM32` e mapeamento honesto para `Battery::Approximate`. |
| **USB HID (leitura passiva)** | Relatórios de entrada padrão já transmitidos por controles Sony DualSense, DualShock 4 e Nintendo Switch Pro/Joy-Con carregam metadados de bateria/carregamento sem precisar enviar relatórios de saída (`write`/`send_feature_report`). | **Implementado** (`dualsense.rs`, `dualshock4.rs`, `nintendo_switch.rs`) em modo estritamente passivo (`receive_passive`, janela de 250 ms), sem interferir em jogos, LEDs, gatilhos adaptativos ou vibração. |
| **Bluetooth Battery Service (GATT `0x180F` / PnP `DEVPKEY_Bluetooth_Battery`)** | O Windows armazena o nível de bateria de dispositivos Bluetooth BLE/Classic compatíveis na propriedade PnP `{104EA319-6EE2-4701-BD47-8DDBF425BBE5}, 2` (acessível via `cfgmgr32.dll`). Exige estratégia de deduplicação para não duplicar controles Xbox Bluetooth já vistos via XInput. | **Planejado para a Etapa 05** (junto ao suporte amplo a mouses, teclados e headsets Bluetooth, com deduplicação dedicada). |
| **GameInput (`GameInput.dll`)** | Biblioteca redistribuível do GDK não garantida em todas as instalações padrão do Windows 11 e voltada ao loop de jogos; não oferece vantagem real de telemetria sobre XInput + HID passivo + Bluetooth Battery Service para um utilitário de bandeja leve. | **Não adotado** (evita dependência externa redistribuível desnecessária). |
| **Windows.Gaming.Input (WinRT)** | Requer inicialização COM/WinRT e bindings pesados de projeção WinRT apenas para encapsular os mesmos drivers Xbox/XInput já acessíveis diretamente via `xinput1_4.dll`. | **Não adotado** (mantém consumo mínimo de RAM e zero dependências extras no `Cargo.toml`). |

---

## 2. Investigação por Fabricante

- **Xbox (Xbox 360, Xbox One, Xbox Series X\|S):** Cobertos via **XInput (`XInputGetBatteryInformation`)** quando conectados via Xbox Wireless Adapter ou Bluetooth (modo XInput). Níveis discretos reportados como aproximados (`CR`/`BX`/`MD`/`CH`). Porcentagem exata via Bluetooth Battery Service será avaliada na Etapa 05 com deduplicação contra o slot XInput.
- **Sony DualSense (`054C:0CE6`) e DualSense Edge (`054C:0DF2`):** Protocolo HID documentado (`hid-playstation.c`). Relatório USB `0x01` (offset `53`) e relatório Bluetooth estendido `0x31` (offset `54`) lidos de forma passiva. O hardware expõe degraus `0..=10`, exibidos honestamente como `Battery::Approximate` + estado de carregamento. *(Nota: em Bluetooth no modo básico curto `0x01` de 10 bytes, o controle não envia byte de bateria; o VandoVolt não envia feature reports para forçar troca de modo, preservando jogos e Steam Input).*
- **Sony DualShock 4 (`054C:05C4`, `054C:09CC`, `054C:0BA0`):** Protocolo HID documentado (`hid-playstation.c` / `hid-sony.c`). Relatório USB `0x01` (offset `30`) e Bluetooth estendido `0x11` (offset `32`) lidos de forma passiva, com degraus `0..=10` + bit de cabo mapeados para `Battery::Approximate` + estado de carregamento.
- **Nintendo Switch Pro Controller (`057E:2009`) e Joy-Con L/R (`057E:2006`, `057E:2007`):** Protocolo HID documentado (`hid-nintendo.c`). Relatórios padrão `0x21` e `0x30`–`0x33` (offset `2`, nibble superior) lidos de forma passiva sem enviar subcomandos.
- **8BitDo (Ultimate, Ultimate 2C, Pro 2, SN30 Pro, M30, etc.):** Em **modo XInput** (dongle 2.4 GHz ou Bluetooth XInput), são cobertos automaticamente pelo provedor `XInput` quando o firmware/driver reporta `XInputGetBatteryInformation`. Em modo Switch Pro (`057E:2009`), também podem ser reconhecidos pelo leitor passivo de Switch Pro se enviarem relatórios `0x30`. Modos proprietários D-Input não documentados não recebem comandos de escrita.
- **GameSir, Flydigi, EasySMX e Logitech (ex.: F710):** Quando operam em **modo XInput** no Windows, são cobertos pelo provedor `XInput` sempre que o driver/firmware expõe o nível via `XInputGetBatteryInformation`. Protocolos proprietários não documentados em dongles 2.4 GHz (ex.: canais vendor-specific sem documentação pública confiável) **não** recebem pacotes desconhecidos, em respeito às regras de segurança de `AGENTS.md`.

---

## 3. Matriz Honesta de Compatibilidade (Controles)

| Fabricante / Família | Protocolo / Provedor | Tipo de Leitura | Interferência em Jogos | Status do Código | Validado em Hardware Real |
| --- | --- | --- | --- | --- | --- |
| **Xbox / 8BitDo / GameSir / Flydigi / EasySMX / Logitech F710 (modo XInput)** | `xinput.rs` (`XInputGetBatteryInformation`) | Aproximado (`CR`/`BX`/`MD`/`CH`) | Nenhuma (somente leitura) | **Implementado** | Pendente de teste pelo proprietário/comunidade |
| **Sony DualSense / DualSense Edge** (`054C:0CE6`, `054C:0DF2`) | `dualsense.rs` (HID passivo `0x01`/`0x31`) | Aproximado + Carregamento | Nenhuma (0 escritas HID) | **Implementado** | Pendente de teste pelo proprietário/comunidade |
| **Sony DualShock 4** (`054C:05C4`, `054C:09CC`, `054C:0BA0`) | `dualshock4.rs` (HID passivo `0x01`/`0x11`) | Aproximado + Carregamento | Nenhuma (0 escritas HID) | **Implementado** | Pendente de teste pelo proprietário/comunidade |
| **Nintendo Switch Pro / Joy-Con L & R** (`057E:2009`, `2006`, `2007`) | `nintendo_switch.rs` (HID passivo `0x21`/`0x30`–`0x33`) | Aproximado + Carregamento | Nenhuma (0 escritas HID) | **Implementado** | Pendente de teste pelo proprietário/comunidade |
| **Controles Bluetooth (GATT Battery Service)** | Bluetooth Battery Service (`cfgmgr32.dll`) | Exato (0–100%) quando exposto pelo firmware | Nenhuma (somente leitura) | **Planejado (Etapa 05)** | Não aplicável |
| **Modos proprietários não documentados (2.4 GHz / D-Input)** | Nenhum comando proprietário enviado | — | — | **Não suportado** | Não aplicável |

---

## 4. Representação Visual de Níveis Aproximados

Para nunca inventar porcentagens quando o controle só fornece degraus aproximados:
- **Bandeja (estilos *Ícone + porcentagem* e *Somente porcentagem*):** exibe siglas curtas (`CR` = Crítico, `BX` = Baixo, `MD` = Médio, `AL` = Alto, `CH` = Cheio).
- **Bandeja (estilo *Ícone com indicador de carga*):** preenche proporcionalmente a silhueta vetorial de gamepad usando a fração nominal do degrau, com cor semântica (vermelho em `CR`, verde carregando, neutro normal).
- **Painel flutuante e Tooltip:** exibem explicitamente o rótulo aproximado (`Médio`, `Conectado · nível aproximado`, `nível aproximado: médio`).
