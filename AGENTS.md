# AGENTS.md — C-Connect

Diretrizes obrigatórias para qualquer agente trabalhando neste repositório.

## 1. Contexto e Documentos de Referência

- **Projeto:** **C-Connect** — solução proprietária de suporte remoto 100% em **Rust** (monorepo Cargo Workspace com binário desktop único `cc-desktop` e serviços de nuvem `cc-signal-server` e `cc-relay-server`).
- **Fontes de verdade:**
  - `prd.md` — requisitos de produto (`RF-01`..`RF-38`), requisitos não funcionais (`RNF-01`..`RNF-20`) e regras de negócio (`RN-01`..`RN-07`).
  - `spec.md` — arquitetura Clean Architecture, ADRs, contratos de protocolo/ports, matriz obrigatória de testes (Seção 7) e marcos incrementais (Seção 9).
- **Skill obrigatória de Rust:** sempre consultar `.agents/skills/rust-skills/SKILL.md` (e abrir apenas os arquivos em `.agents/skills/rust-skills/rules/` relevantes para a tarefa) ao escrever, revisar ou refatorar código `.rs` ou `Cargo.toml`.
- **Arquivos auxiliares:** `temp/` contém apenas rascunhos/referências temporárias e não faz parte do produto.

---

## 2. Arquitetura (Clean Architecture Imposta pelo Compilador)

As dependências entre crates apontam **sempre para dentro**. Qualquer violação da *Dependency Rule* deve ser impedida no `Cargo.toml`.

| Camada | Crates | Responsabilidade | Restrições Estritas |
| :--- | :--- | :--- | :--- |
| **1 — Núcleo (Zero I/O)** | `cc-domain`, `cc-crypto`, `cc-protocol` | Entidades, Value Objects, regras `RN-01`..`RN-07`, FSM de sessão, Noise E2EE, Argon2id, framing/codec binário | `#![forbid(unsafe_code)]`; `cc-domain` **nunca** importa `tokio`, `iced`, `quinn`, `windows`, `objc2` ou crates de I/O |
| **2 — Aplicação (Use Cases & Ports)** | `cc-client-app`, `cc-cloud-app` | Casos de uso puros, traits (*Ports*) e test doubles determinísticos | `#![forbid(unsafe_code)]`; depende apenas da Camada 1 |
| **3 — Adaptadores e Infra** | `cc-transport`, `cc-media`, `cc-platform`, `cc-cloud-infra` | QUIC/TCP-TLS + QoS, captura/codecs, FFI Win/macOS/Linux, serviço/elevação, adaptadores Tokio | `unsafe` permitido **apenas** nas fronteiras FFI de `cc-platform` e `cc-media` |
| **4 — Entrypoints e UI** | `apps/cc-desktop`, `apps/cc-signal-server`, `apps/cc-relay-server` | GUI `iced` (MVU) + modos CLI/serviço/helper; binários de nuvem | `#![forbid(unsafe_code)]` em `cc-signal-server` e `cc-relay-server` |

### Escopo de MVP vs. Fase 2
- Implementar integralmente a **Release 1.0 (MVP)** na ordem dos Marcos 1 → 5 de `spec.md`.
- Para **Fase 2** (`RF-36` Modo Privacidade e `RF-37` Reinício com Reconexão), preservar apenas os contratos de extensibilidade (`Capabilities` anunciando `false` no MVP e `AdvancedControlPort` *no-op* / `UnsupportedInMvp`), sem implementar o escopo de Fase 2 no MVP.

---

## 3. Stack e Decisões Técnicas Fixas (ADRs)

- **Runtime assíncrono:** `tokio`.
- **Transporte e QoS (`ADR-01`, `ADR-03`):** `quinn` (QUIC UDP P2P com *Happy Eyeballs*) + fallback `tokio-rustls` (TCP/TLS 443) via `cc-relay-server` 100% opaco (Zero-Knowledge Cloud). Respeitar estritamente as 5 prioridades QoS:
  - `P0` Controle/revogação/encerramento/handover → `P1` Input/cursor → `P2` Vídeo (descartável sob congestão priorizando latência) → `P3` Clipboard → `P4` Arquivos (chunks de 64 KiB com backpressure, nunca saturando `P0`–`P2`).
- **Criptografia:** `snow` (Noise `XX`/`IK` E2EE fim a fim, inclusive sobre relay), `ed25519-dalek` (identidade do dispositivo e assinatura de `RelayTicket`/`OrgKey`), `argon2` (Argon2id para senha não assistida), `zeroize`.
- **Protocolo:** `serde` + `postcard` com cabeçalho `[protocol_version: u16][channel: u8][payload_len: u32][payload]` e **bounded decoding** obrigatório contra OOM.
- **GUI Desktop:** `iced` (100% Rust, padrão **MVU**, sem WebView/navegador embarcado).
- **Erros:** `thiserror` nas bibliotecas (`crates/*`); `anyhow` apenas nos binários (`apps/*`).
- **Observabilidade:** `tracing` + `tracing-subscriber` + `tracing-appender` (logs rotacionados).
- **Credenciais e CLI:** `keyring` (SO) e `clap` (`--portable`, `--service`, `--elevated-helper`, `--install`, `--uninstall`).

---

## 4. Regras de Negócio e Segurança Invioláveis

1. **Soberania do Assistido (`RN-01`, `RNF-10`):** encerramento local tem prioridade máxima e imediata; o indicador de sessão ativa na máquina assistida nunca pode ser ocultado.
2. **Isolamento do Modo Portátil (`RN-02`):** nunca instalar serviços, alterar configurações permanentes do SO ou habilitar acesso não assistido sem ação explícita do usuário.
3. **Acesso Não Assistido Seguro (`RN-03`, `RN-06`, `RF-14`):** desabilitado por padrão; armazenar apenas hash Argon2id via Keyring; aplicar backoff exponencial e bloqueio temporário contra força bruta; timeout por inatividade é opcional e desativado por padrão.
4. **Permissões Dinâmicas e Não Escalonáveis (`RN-04`, `RN-05`):** revogação de permissão durante sessão ativa tem efeito imediato (aborta transferências e passa para *view-only*); o controlador jamais pode elevar suas próprias permissões acima da política remota.
5. **Elevação Padrão e Fallback (`RF-38`, `RN-07`):** oferecer acesso administrativo como padrão de conexão com handover IPC autenticado (token efêmero de 32 bytes preservando `SessionId`), suportando elevação local ou via credenciais E2EE do técnico; em caso de cancelamento/indisponibilidade, entrar em `ElevationState::StandardFallback` com alerta claro e retry sob demanda.
6. **Fail-Safe de Entrada (`RNF-16`):** desconexão abrupta ou ativação de *view-only* deve liberar todas as teclas e botões de mouse pressionados (`FailSafeInputTracker`).
7. **Segurança em Arquivos e Clipboard (`RF-25`, `RF-27`, `RF-30`..`RF-32`):** bloquear *path traversal* (`../`), remover arquivos parciais `.part` ao cancelar, suprimir loop de eco no clipboard e não vazar conteúdo copiado enquanto o clipboard estiver pausado.
8. **Higiene de Segredos (`RNF-08`, `RNF-19`):** senhas, chaves e credenciais administrativas temporárias devem implementar `ZeroizeOnDrop` e `Debug` mascarado (`"[REDACTED]"`). **Nunca** registrar senhas, credenciais ou conteúdo de clipboard/arquivos em logs.

---

## 5. Padrões de Código Rust

- **Zero Panics em Produção:** habilitar `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` no workspace para código de produção (permitido apenas em `#[cfg(test)]`).
- **Isolamento de `unsafe`:** quando inevitável em fronteiras FFI (`cc-platform`, `cc-media`), encapsular em funções seguras pequenas com comentário `// SAFETY: ...` documentando todas as invariantes.
- **Modelagem Forte de Tipos:** usar *NewTypes* (`DeviceId`, `SessionId`, `PlainPassword`, `PasswordHash`) e `enum` exaustivos para estados — evitar combinações de múltiplos `bool` interdependentes.
- **Determinismo Total:** nunca acessar relógio do sistema ou RNG global diretamente em domínio/casos de uso; injetar `ClockPort` e `RngCore`.
- **Idiomas:**
  - **Inglês técnico consistente** para código, crates, módulos, traits, structs, funções, comentários técnicos e nomes de testes (ex.: `AcceptAssistedSession`, `ElevationHandover`).
  - **Português (`pt-BR`)** para textos voltados ao usuário na interface (`apps/cc-desktop`), mensagens de erro amigáveis e guias de permissões do SO.
- **Release enxuto (`RNF-13`):** manter o perfil `release` otimizado (`lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "abort"` nos binários).

---

## 6. Política Obrigatória de Testes

- **Regra mínima:** todo recurso/funcionalidade implementado deve ter **no mínimo 2 testes automatizados** cobrindo os cenários e nomes definidos na **Seção 7 de `spec.md`** (RF-01..RF-38, contratos Fase 2, Nuvem e RNFs críticos).
- **Sem exceções:** um recurso **não está concluído** até que seus testes mínimos estejam implementados e passando.
- **Camadas de teste:**
  - **Unitários (`cc-domain`, `cc-client-app`, `cc-cloud-app`):** determinísticos e rápidos em milissegundos, usando *fakes/mocks* dos *Ports* (`FakeClock`, etc.), sem rede real, GUI ou SO.
  - **Contrato (`cc-crypto`, `cc-protocol`, `cc-transport`, `cc-media`, `cc-platform`):** serialização/limites, E2EE, mapeamento ABNT2/cross-OS, codecs e adaptadores por SO.
  - **Integração E2E (`tests/`):** sobem `cc-signal-server` + `cc-relay-server` + clientes em `localhost` validando P2P, fallback relay, QoS, microquedas, arquivos e handover.

---

## 7. Portões de Qualidade (Quality Gates)

Antes de finalizar qualquer alteração de código Rust, executar e garantir sucesso em:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Quando aplicável (e quando ferramentas estiverem instaladas no ambiente):

```bash
cargo deny check
cargo audit
```
