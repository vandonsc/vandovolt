# AGENTS.md — Regras Permanentes de Engenharia do VandoVolt

Este documento define as diretrizes arquiteturais, operacionais, de segurança, desempenho, privacidade e fluxo de trabalho obrigatórias para qualquer engenheiro ou agente de IA atuando neste repositório.

---

## 1. Identidade Oficial do Projeto

- **Nome oficial:** VandoVolt (anteriormente *Peripheral Battery*)
- **Descrição oficial:** *"A lightweight, secure and open-source wireless peripheral battery monitor for Windows, built with Rust."*
- **Proprietário:** `vandonsc`
- **Repositório:** https://github.com/vandonsc/vandovolt
- **Branch de desenvolvimento:** `development`
- **Linguagem:** Rust (edição 2021, toolchain MSVC)
- **Sistema operacional e arquitetura-alvo:** Windows 11 (`x86_64-pc-windows-msvc`)
- **Interface gráfica:** APIs nativas do Windows (Win32, Shell NotifyIcon, GDI, GDI+, DWM)
- **Executável:** `VandoVolt.exe`
- **Diretório de dados/configurações:** `%LOCALAPPDATA%\VandoVolt`

---

## 2. Regra Fundamental de Execução Incremental

1. **NUNCA execute múltiplas etapas do roadmap de uma só vez.**
2. O trabalho deve seguir estritamente a etapa autorizada em `docs/ROADMAP.md`.
3. **Inspeção prévia obrigatória:** Antes de alterar qualquer código, inspecione os arquivos reais do repositório. Nunca presuma que a implementação coincide com versões antigas ou com a documentação.
4. **Preservação de código validado:** Não altere nem reescreva funcionalidades já testadas e operacionais (especialmente protocolos HID validados para *HyperX Cloud III Wireless* e *NZXT Lift Elite Wireless*) fora do escopo estritamente necessário e autorizado.
5. **Fluxo obrigatório em cada etapa:**
   1. Analisar os requisitos da etapa atual.
   2. Inspecionar o código correspondente.
   3. Identificar riscos e dependências.
   4. Apresentar brevemente o plano técnico.
   5. Implementar somente o escopo autorizado.
   6. Executar as verificações técnicas aplicáveis.
   7. Corrigir eventuais erros encontrados.
   8. Validar que funcionalidades anteriores permanecem íntegras.
   9. Documentar as alterações realizadas e atualizar `docs/ROADMAP.md`.
   10. Apresentar o relatório padronizado completo da etapa.
   11. **PARAR E AGUARDAR AUTORIZAÇÃO EXPLÍCITA DO PROPRIETÁRIO.**

---

## 3. Regras de Git e Segurança Operacional

- **Proibido executar operações destrutivas no Git** (`git reset --hard`, `git checkout -- .`, `git restore`, `git clean`, rebase destrutivo, force-push).
- **Proibido descartar modificações locais existentes** sem autorização explícita.
- **Proibido realizar `git push`, `git merge`, criação/publicação de releases ou alterações remotas** sem autorização explícita.
- Caso seja identificado um problema crítico fora do escopo da etapa atual, ele deve ser relatado imediatamente com recomendação técnica, sem expandir unilateralmente o escopo de execução.

---

## 4. Princípios Permanentes de Engenharia

### 4.1. Desempenho e Leveza

- Manter consumo mínimo de CPU (próximo de zero em repouso) e memória RAM.
- Priorizar código nativo enxuto e estruturas sem alocações supérfluas em estado ocioso.
- Evitar polling de interface, animações contínuas ou threads ociosas permanentes.
- Manter o intervalo padrão de atualização de bateria em **5 minutos** (configurável pelo usuário).
- **Terminantemente proibido** introduzir Electron, Tauri, WebView2 ou frameworks de UI pesados.
- **Terminantemente proibido** instalar serviços de sistema em segundo plano sem necessidade.
- Evitar qualquer nova dependência externa (`Cargo.toml`) sem justificativa técnica rigorosa.
- Preservar a excelência visual (antialiasing, DPI scaling, temas) mesmo quando exigir pequeno custo controlado e pontual de memória.

### 4.2. Segurança

- Aplicar **Security by Design**, **Defense in Depth** e **Least Privilege**.
- Tratar todos os relatórios HID, pacotes Bluetooth, entradas de arquivo (`config.ini`) e valores do Registro como **entradas externas não confiáveis**.
- Minimizar blocos `unsafe`, restringindo seu escopo ao mínimo indispensável e documentando invariantes de segurança (`// SAFETY:`).
- Validar todos os ponteiros, tamanhos de buffers, conversões numéricas e códigos de retorno de APIs Win32/GDI/GDI+.
- Garantir liberação determinística de handles do sistema, objetos GDI (`HBITMAP`, `HDC`, `HPEN`, `HBRUSH`, `HRGN`, `HFONT`, `HICON`, `HMENU`) e recursos GDI+.
- **Nunca enviar comandos proprietários desconhecidos ou não verificados** para interfaces HID/Bluetooth; validar estritamente `(VID, PID, UsagePage, Usage)` antes de qualquer escrita.
- Não instalar drivers de kernel nem exigir privilégios administrativos (UAC) para operação normal.
- Auditar regularmente dependências e cadeia de compilação/distribuição.
- Nunca declarar o software "invulnerável"; documentar riscos residuais com transparência.

### 4.3. Privacidade

- Operação **100% offline**.
- Zero telemetria, zero analytics, zero publicidade, zero rastreamento e zero coleta/envio de dados.
- Sem verificação ou atualização remota automática nesta fase do projeto.

### 4.4. Design, UX e Honestidade de Compatibilidade

- Visual minimalista, nativo do Windows 11 (*Fluent Design*), com suporte automático aos temas claro e escuro (`AppsUseLightTheme`).
- Suporte completo a Per-Monitor DPI Awareness V2, tipografia legível (`Segoe UI Variable` / `Segoe UI`), transparência alpha limpa e antialiasing de qualidade.
- Manter o painel flutuante sob demanda (hover) sem ativação de foco e fora do `Alt+Tab`.
- **Proibido** reintroduzir overlay permanente sobre a barra de tarefas.
- **Honestidade técnica em protocolos:** Compatibilidade deve refletir protocolos efetivamente implementados. Nunca classificar dispositivos como suportados apenas pelo nome no Windows e **nunca inventar porcentagens exatas** quando o hardware fornecer apenas faixas aproximadas.

---

## 5. Validação Técnica Obrigatória

Sempre que houver modificação de código, executar e reportar fielmente:

```powershell
cargo fmt --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

Nas etapas de segurança e pré-lançamento, executar também (quando instalados):

```powershell
cargo audit
cargo deny check
```

- Se alguma ferramenta não estiver instalada ou não puder ser executada no ambiente, informar explicitamente.
- Nunca reportar testes não executados como concluídos.
- Sempre diferenciar **compilação/testes automatizados bem-sucedidos** de **validação funcional em hardware real e inspeção visual no Windows**.

---

## 6. Padrão Obrigatório de Relatório de Etapa

Ao concluir cada etapa, apresentar relatório estruturado com os 13 itens oficiais:

1. Nome e objetivo da etapa.
2. Análise realizada.
3. Alterações implementadas.
4. Arquivos criados.
5. Arquivos modificados.
6. Testes executados e resultados.
7. Problemas identificados.
8. Correções realizadas.
9. Riscos e limitações restantes.
10. Impacto em desempenho (quando medido).
11. Testes manuais necessários pelo proprietário.
12. Estado atual do Git.
13. Próxima etapa recomendada.

Encerrar obrigatoriamente com a linha:

**ETAPA CONCLUÍDA — AGUARDANDO AUTORIZAÇÃO PARA CONTINUAR.**
