# Security Policy — VandoVolt

## Versões Suportadas

| Versão | Suporte de Segurança |
| --- | :---: |
| `0.1.x` (`development`) | Ativo |

---

## Princípios de Segurança e Privacidade

O **VandoVolt** é desenvolvido segundo **Security by Design**, **Defense in Depth** e **Least Privilege**:

- **100% offline:** nenhuma conexão de rede, nenhuma telemetria, nenhum analytics e nenhuma atualização remota automática.
- **Privilégio mínimo (`asInvoker`):** manifesto Win32 explícito (`uiAccess="false"`); não solicita elevação UAC, não instala drivers de kernel e não cria serviços em segundo plano.
- **Proteção contra DLL hijacking:** `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` no início do processo e `LOAD_LIBRARY_SEARCH_SYSTEM32` em carregamentos dinâmicos (`xinput1_4.dll`, `cfgmgr32.dll`).
- **Entradas externas não confiáveis:** relatórios HID, propriedades PnP Bluetooth, `config.ini` e valores do Registro são validados quanto a limites, comprimentos e faixas antes do uso.
- **Protocolos seguros:** nenhum comando proprietário desconhecido ou não verificado é enviado a dispositivos HID/Bluetooth.

> **Transparência:** Nenhum software pode garantir ausência absoluta de vulnerabilidades. Riscos residuais e mitigações são documentados abertamente em [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md) e [`docs/SECURITY_AUDIT.md`](docs/SECURITY_AUDIT.md).

---

## Como Reportar uma Vulnerabilidade

Caso descubra uma falha de segurança (por exemplo, leitura/escrita fora de limites em parser HID, vazamento de handles, hijacking de DLL, problema no instalador ou na inicialização automática):

1. **Não publique detalhes exploráveis em issues públicas antes da correção.**
2. Utilize o recurso **GitHub Security Advisories** ("Report a vulnerability") na aba *Security* do repositório https://github.com/vandonsc/vandovolt.
3. Inclua, sempre que possível:
   - Versão do `VandoVolt.exe` e build do Windows 11.
   - Descrição clara do vetor, impacto e passos mínimos para reprodução.
   - Sugestão de mitigação (opcional).

Compromisso de triagem: confirmação inicial em até **7 dias corridos**, investigação, correção validada e divulgação coordenada após a disponibilização do patch.
