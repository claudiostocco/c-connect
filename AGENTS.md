# AGENTS.md — C-Connect

## 1. Visão geral

O **C-Connect** é uma aplicação desktop proprietária (uso interno) de suporte e acesso remoto 100% em Rust, com suporte completo em Windows e Linux e compatibilidade arquitetural em macOS. Um binário desktop único (`cc-desktop`) opera em modo portátil (sem instalação), serviço do sistema (pré-login) e helper elevado (elevação administrativa padrão — `RF-38`), apoiado por serviços em nuvem *zero-knowledge* (`cc-signal-server` e `cc-relay-server`) com criptografia ponta a ponta (Noise + Ed25519).

**Fontes de verdade (leia antes de implementar):**
- [prd.md](./prd.md) — requisitos funcionais (`RF-01`–`RF-38`), não funcionais (`RNF-01`–`RNF-20`) e regras de negócio (`RN-01`–`RN-07`).
- [spec.md](./spec.md) — arquitetura Clean Architecture, ADRs, protocolo, contratos e matriz obrigatória de testes.
- [plan.md](./plan.md) — plano incremental por fases (`Fase 0`–`Fase 5`), tarefas (`T0.1`–`T5.8`) e critérios de aceite.

---

## 2. Estrutura do repositório

> **Estado atual:** o repositório ainda está antes da `T0.1` (contém apenas `prd.md`, `spec.md`, `plan.md`, `.agents/` e `temp/`). O layout abaixo é o Cargo Workspace (`edition = "2024"`, sem MSRV restrita por enquanto, `publish = true`) especificado em [spec.md §2.2](./spec.md) a ser criado na Fase 0.

A *Dependency Rule* é imposta pelo Cargo — dependências apontam **sempre para dentro**:

- **Camada 1 — Núcleo compartilhado (zero I/O, sem `tokio`, UI ou APIs de SO):**
  - `crates/cc-domain` — entidades, *Value Objects* (`DeviceId`, `SessionId`), FSM `SessionState`, `PermissionSet`, `UnattendedPolicy`, `BruteForceGuard`, `FailSafeInputTracker`, `Redacted<T>`, `PrivacyGuard` (contrato Fase 2) e regras `RN-01`–`RN-07`.
  - `crates/cc-crypto` — Noise E2EE (`snow`), identidade Ed25519 (`ed25519-dalek`), Argon2id (`argon2`), `RelayTicket` assinado e tipos `ZeroizeOnDrop`.
  - `crates/cc-protocol` — wire protocol binário versionado (`postcard` + cabeçalho `[version: u16][channel: u8][len: u32]`), *bounded decoding* anti-OOM, mensagens (`SignalMsg`, `ControlMsg`, `MediaMsg`, `InputMsg`, `FileMsg`, `ClipboardMsg`) e `Capabilities`.
- **Camada 2 — Casos de uso e *Ports* (apenas *traits*, zero I/O):**
  - `crates/cc-client-app` — casos de uso locais, *Ports* (`ScreenCapturePort`, `VideoCodecPort`, `InputInjectorPort`, `PrivilegePort`, `FileSystemPort`, `ClipboardPort`, `CredentialStorePort`, `LocalStoragePort`, `TransportPort`/`SignalingPort`, `ClockPort`, `AdvancedControlPort`) e *fakes* determinísticos.
  - `crates/cc-cloud-app` — casos de uso da nuvem, *Ports* (`DeviceIdentityStorePort`, `PresenceRegistryPort`, `RelayTicketPort`, `ClockPort`) e *fakes*.
- **Camada 3 — Adaptadores e infraestrutura:**
  - `crates/cc-transport` — sinalização e P2P QUIC (`quinn`), fallback TCP/TLS 443 (`tokio-rustls`), *Happy Eyeballs* (800 ms), túnel Noise E2EE, agendador QoS de 5 prioridades (`ADR-03`) e reconexão (`RNF-15`).
  - `crates/cc-media` — codec software 100% Rust por *dirty rects* (`64x64`, `lz4_flex` lossless + JPEG adaptativo), viewport/letterboxing, deduplicação de cursor e PNG de screenshot.
  - `crates/cc-platform` — adaptadores de SO (`windows/`, `linux/`, `macos/`, `common/`): captura, input/ABNT2, serviço, elevação/handover IPC, FS com guarda de *path traversal*, Keyring, clipboard e logs rotacionados.
  - `crates/cc-cloud-infra` — `RedbIdentityStore` (`redb`), presença em memória com TTL, rate limiting, assinatura de tickets e TLS.
- **Camada 4 — Binários (composição / DI):**
  - `apps/cc-desktop` — executável desktop único: GUI MVU em `iced` (`pt-BR` em `src/i18n/pt_br.rs`), CLI `clap`, serviço e helper elevado.
  - `apps/cc-signal-server` — descoberta, identidade persistente (`DeviceId -> PublicKey`) e sinalização (QUIC + TCP/TLS 443).
  - `apps/cc-relay-server` — retransmissão opaca *stateless* por `RelayTicket`.
- **Testes e empacotamento:**
  - `tests/` — testes de integração E2E (servidores efêmeros + clientes em `localhost`).
  - `packaging/` — empacotamento Windows, Linux (`systemd`/AppImage/deb) e OCI nuvem (Fase 5).

---

## 3. Comandos essenciais

> Aplicáveis após a criação do workspace em `T0.1` (execução local de binários e benchmarks conforme as fases correspondentes forem concluídas).

- **Build / verificação:**
  ```bash
  cargo check --workspace --all-targets
  cargo build --workspace
  cargo build --release --workspace
  ```
- **Testes:**
  ```bash
  cargo test --workspace                                       # suíte completa
  cargo test -p cc-domain                                      # apenas um crate
  cargo test -p cc-domain nome_do_teste -- --exact --nocapture # teste isolado com saída
  cargo test --test cloud_and_transport_e2e                    # arquivo específico em tests/
  ```
- **Formatação e lint:**
  ```bash
  cargo fmt --all
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --all-features -- -D warnings
  ```
- **Auditoria de dependências (após `T0.3`):**
  ```bash
  cargo deny check
  cargo audit
  ```
- **Benchmarks (`criterion`, após `T5.7`):**
  ```bash
  cargo bench --no-run
  cargo bench -p cc-media
  ```
- **Execução local:**
  - Cliente desktop (após `T5.1`, modos previstos em `spec.md §3.1`):
    ```bash
    cargo run -p cc-desktop -- --portable
    cargo run -p cc-desktop -- --service
    cargo run -p cc-desktop -- --elevated-helper --handover-ipc <id>
    cargo run -p cc-desktop -- --install
    cargo run -p cc-desktop -- --uninstall
    ```
  - Servidores em nuvem (após `T2.3` e `T2.4`; flags/variáveis de ambiente serão definidas nessas tarefas):
    ```bash
    cargo run -p cc-signal-server
    cargo run -p cc-relay-server
    ```

---

## 4. Portões de qualidade

Antes de considerar qualquer tarefa concluída, execute e garanta saída limpa (exit code 0) em:

1. `cargo fmt --check` (no workspace: `cargo fmt --all -- --check`)
2. `cargo clippy --all-targets --all-features -- -D warnings` (no workspace: `cargo clippy --workspace --all-targets --all-features -- -D warnings`)
3. `cargo test` (no workspace: `cargo test --workspace`)

Verificações adicionais obrigatórias do projeto ([spec.md §6–§7](./spec.md), [plan.md §5](./plan.md)):
- `#![forbid(unsafe_code)]` preservado em todos os crates fora de `cc-platform` (incluindo `cc-media`); 100% dos blocos `unsafe` em `cc-platform` com comentário `// SAFETY:`.
- Cobertura mínima de **2 testes automatizados por recurso/funcionalidade** (usando os nomes obrigatórios da matriz em [spec.md §7.2–§7.3](./spec.md) quando aplicável).
- `cargo deny check` e `cargo audit` limpos (após `T0.3`).
- Orçamento do binário portátil `release` (`RNF-13`): meta **≤ 25 MiB** e alerta de CI acima de **50 MiB** (prevalece sobre valores antigos de 15/20 MiB nos docs).
- Nenhuma violação da *Dependency Rule* entre camadas.

---

## 5. Convenções de código

### Toolchain, formatação e workspace
- **Rust:** `edition = "2024"`, sem restrição de MSRV por enquanto; `publish = true` nos manifests criados a partir de `T0.1`.
- **Formatação e lints:** `rustfmt.toml` com `max_width = 120` e `imports_granularity = "Crate"`; `clippy.toml` com os padrões do Clippy; `#![warn(missing_docs)]` habilitado no workspace.

### Tratamento de erros
- **Bibliotecas (`crates/*`):** erros fortemente tipados com `thiserror` (`DomainError`, `CryptoError`, `ProtocolError`, `ClientAppError`, `CloudError`, `TransportError`, `MediaError`, `PlatformError`).
- **Binários (`apps/*`):** usar `anyhow` apenas no bootstrap/CLI.
- **Sem panics em produção:** workspace com `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]`. É proibido usar `unwrap()`, `expect()` ou `panic!()` fora de `#[cfg(test)]`; qualquer exceção estritamente inevitável por invariante comprovada exige justificativa explícita em comentário.

### Política de `unsafe`
- `#![forbid(unsafe_code)]` obrigatório em todos os crates fora de `cc-platform`, **incluindo `cc-media`** (regra mais restrita conforme [plan.md §2.5](./plan.md)).
- Em `cc-platform`, usar `unsafe` apenas nas fronteiras FFI de SO (`windows/`, `linux/`, `macos/`), no menor bloco possível, encapsulado em wrapper seguro interno, com comentário obrigatório `// SAFETY: ...` (pré-condições, lifetimes e invariantes) e liberação RAII (`Drop`).

### Modelagem, módulos, nomenclatura e visibilidade
- **Estados inválidos irrepresentáveis:** preferir *NewTypes* (`DeviceId`, `SessionId`, `PlainPassword`, `PasswordHash`) e `enum` exaustivos em vez de primitivos soltos ou múltiplos `bool` interdependentes.
- **Segredos e logs (`RNF-08`, `RNF-19`):** senhas, chaves e credenciais administrativas implementam `ZeroizeOnDrop` e `Debug` mascarado (`[REDACTED]`); usar `Redacted<T>`. Nunca logar senhas, conteúdo de clipboard ou conteúdo de arquivos.
- **Idioma:** identificadores de código em inglês técnico consistente com `spec.md` (`AcceptAssistedSession`, `ElevationHandover`); textos de UI em `pt-BR` centralizados em `apps/cc-desktop/src/i18n/pt_br.rs`.
- **Organização e concorrência:** um caso de uso por arquivo em `use_cases/`; funções curtas com `?` e *early returns*; tempo e aleatoriedade sempre injetados via *traits* (`ClockPort`, `RngCore`); Camada 1 e `cc-media` síncronos; trabalho CPU-bound isolado via `spawn_blocking`/threads dedicadas com canais limitados (*bounded*).
- **Visibilidade:** manter privado ou `pub(crate)` por padrão; usar `pub` apenas para contratos necessários entre crates.

### Documentação
- `#![warn(missing_docs)]` ativo no workspace: documentar com `///` todo item `pub` (módulos, traits, structs, enums, funções e variantes de erro relevantes), incluindo exemplos (`# Examples`) quando ajudarem a esclarecer invariantes ou uso de contratos públicos.

### Novas dependências
- Usar primeiro as crates já aprovadas em [plan.md §2.2](./plan.md) / [spec.md §3.1](./spec.md) e declarar versões centralmente em `[workspace.dependencies]`.
- Para adicionar qualquer nova dependência externa: obter aprovação prévia, justificar a necessidade, garantir licença compatível com uso interno proprietário (`cargo deny`), evitar dependências C/C++ (preservar cross-compilação e tamanho portátil `RNF-13`) e respeitar a *Dependency Rule*.

---

## 6. Testes

- **Localização:**
  - **Unitários (Camadas 1, 2 e MVU):** `#[cfg(test)] mod tests` nos módulos de `cc-domain`, `cc-crypto`, `cc-client-app`, `cc-cloud-app` e `apps/cc-desktop`.
  - **Contrato de adaptadores (Camada 3):** testes nos crates `cc-transport`, `cc-media`, `cc-platform` (condicionais por SO via `#[cfg(target_os = "...")]`) e `cc-cloud-infra`.
  - **Property-based (`proptest`):** `crates/cc-domain/tests/` e `crates/cc-protocol/tests/`.
  - **Integração E2E:** diretório raiz `tests/` (instanciando `cc-signal-server`, `cc-relay-server` e clientes em `localhost`).
  - **Benchmarks (`criterion`):** `crates/*/benches/`.
- **Padrões adotados:**
  - Camadas 1 e 2 devem ser 100% determinísticas usando *fakes* (`FakeClock`, `FakeScreenCapture`, `FakeInputInjector`, `FakePrivilege`, `FakeTransport`, `InMemoryIdentityStore`) — sem `sleep`, rede real ou GUI real.
  - Seguir exatamente os nomes de teste obrigatórios da matriz em [spec.md §7.2–§7.3](./spec.md) para facilitar auditoria de rastreabilidade.
- **Cobertura mínima para código novo:**
  - Pelo menos **2 testes automatizados por recurso/funcionalidade** (caminho feliz + caso de erro, borda ou invariante de negócio).
  - Toda regra de negócio (`RN-01`–`RN-07`) e requisito de segurança (redação de logs, `Zeroize`, anti-*path traversal*, bloqueio de auto-escalada, *bounded decoding*) exige teste dedicado.

---

## 7. Fluxo de trabalho

1. **Branches por tarefa/fase:** trabalhar em branch dedicada por tarefa/fase (não commitar diretamente na `main`) e fazer o merge na `main` ao final de cada fase, após todos os portões de qualidade passarem.
2. **Seguir o [plan.md](./plan.md) em ordem:** executar **uma tarefa por vez** (`T0.1` → `T5.8`), respeitando as dependências declaradas.
3. **Validar requisitos e critérios:** conferir os `RF`/`RNF`/`RN` linkados na tarefa em [prd.md](./prd.md) e [spec.md](./spec.md) antes de codificar.
4. **Executar os portões de qualidade** (Seção 4) e confirmar todos os critérios de aceite da tarefa.
5. **Atualizar progresso e contexto:** marcar o checkbox da tarefa concluída (`- [x]`) em [plan.md](./plan.md) e atualizar este [AGENTS.md](./AGENTS.md) sempre que a tarefa alterar a estrutura do workspace, comandos, flags/variáveis de ambiente ou configurações.
6. **Commits pequenos (Conventional Commits em inglês):** fazer commits focados por tarefa ou unidade lógica coesa, incluindo o ID da tarefa — ex.: `feat(cc-domain): implement DeviceId and ConnectivityStatus (T1.1)`, `chore(workspace): bootstrap cargo workspace and lints (T0.1)`.
7. **Sem suposições silenciosas:** se houver ambiguidade de requisito ou parâmetro em aberto ([plan.md §6.2](./plan.md)), perguntar antes de implementar.

---

## 8. O que não fazer

- **Não editar sem autorização explícita:**
  - [prd.md](./prd.md) e [spec.md](./spec.md) (baselines de requisitos e arquitetura).
  - `temp/` (rascunhos antigos; não usar como fonte de verdade nem modificar).
  - [plan.md](./plan.md) além de marcar checkboxes de tarefas concluídas (replanejar exige aprovação).
  - `Cargo.lock` manualmente.
- **Não realizar sem aprovação prévia:**
  - Alterações de arquitetura ou quebra da *Dependency Rule* (ex.: importar `tokio`, `iced`, `quinn` ou crates de SO em `cc-domain`, `cc-client-app` ou `cc-cloud-app`).
  - Mudanças em API pública, assinaturas de *Ports* ou formato do protocolo binário (`cc-protocol`).
  - Adição de novas dependências externas fora de [plan.md §2.2](./plan.md).
  - Qualquer bloco `unsafe` fora de `cc-platform`.
  - Implementação de itens fora de escopo do MVP (`prd.md §2.4`: web, mobile, monetização) ou implementação completa da Fase 2 (`RF-36`/`RF-37` além dos contratos/stubs previstos).
- **Restrições de segurança e qualidade:**
  - Não commitar diretamente na `main` durante o desenvolvimento das tarefas (fazer merge apenas ao final da fase).
  - Não usar `unwrap()`, `expect()` ou `panic!()` em código de produção.
  - Não logar senhas, credenciais, chaves privadas, clipboard ou conteúdo de arquivos.
  - Não contornar aceite explícito em sessões assistidas, não ocultar o indicador de sessão ativa (`RNF-10`) e não habilitar acesso não assistido por padrão (`RN-03`).
  - Não silenciar avisos/lints (`#[allow(...)]` sem justificativa, remover `-D warnings`, ignorar testes com `#[ignore]` para mascarar falhas).
  - Não usar `sleep` real em testes unitários de domínio ou casos de uso.
