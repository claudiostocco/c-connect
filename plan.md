# Plano de Implementação (`plan.md`) — C-Connect

| Atributo | Detalhe |
| :--- | :--- |
| **Produto** | **C-Connect** (Aplicação Desktop de Suporte e Acesso Remoto + Serviços em Nuvem) |
| **Documentos de Referência** | [prd.md](./prd.md) (v1.2) e [spec.md](./spec.md) (v1.1) |
| **Stack** | 100% Rust (Cargo Workspace monorepo) |
| **Plataformas Prioritárias (MVP)** | Windows e Linux (suporte total e testado desde o início); macOS (compatibilidade arquitetural) |
| **Data** | 08/12/2026 |
| **Status** | Aguardando Aprovação |

---

## 1. Resumo

Este plano detalha a implementação incremental do MVP (Release 1.0) do **C-Connect** em um monorepo 100% Rust seguindo *Clean Architecture* ([spec.md §2](./spec.md)), cobrindo o executável desktop único (portátil, serviço e helper elevado) e os serviços em nuvem (`cc-signal-server` e `cc-relay-server`). A entrega atende aos requisitos funcionais `RF-01` a `RF-38` ([prd.md §5](./prd.md)), incluindo acesso assistido com elevação administrativa padrão (`RF-38`), acesso não assistido tanto no modo instalado quanto no portátil (`RF-11`–`RF-15`), controle remoto multi-monitor individual (`RF-16`–`RF-24`), transferência de arquivos (`RF-25`–`RF-29`), clipboard (`RF-30`–`RF-32`) e contratos de extensibilidade de Fase 2 (`RF-36`–`RF-37`). Também cumpre os requisitos não funcionais `RNF-01` a `RNF-20` (com `RNF-09` e `ADR-04` removidos do escopo v1.0), as regras de negócio `RN-01` a `RN-07` ([prd.md §6–§7](./prd.md)) e a política de qualidade de no mínimo 2 testes automatizados por recurso ([spec.md §7](./spec.md)).

---

## 2. Decisões Técnicas

### 2.1. Arquitetura e Regra de Dependência

O workspace impõe *Clean Architecture* em tempo de compilação ([spec.md §2.1–§2.2](./spec.md)):

- **Camada 1 — Núcleo (Zero I/O):** `cc-domain`, `cc-crypto`, `cc-protocol`. Sem dependências de `tokio`, UI, sockets ou APIs de SO.
- **Camada 2 — Aplicação e *Ports*:** `cc-client-app`, `cc-cloud-app`. Orquestram casos de uso exclusivamente sobre *traits* (*Ports*), permitindo testes unitários determinísticos em milissegundos.
- **Camada 3 — Adaptadores e Infraestrutura:** `cc-transport`, `cc-media`, `cc-platform`, `cc-cloud-infra`. Implementam os *Ports* concretos.
- **Camada 4 — Binários (Composição/DI):** `apps/cc-desktop` (GUI `iced` + CLI + Serviço + Helper), `apps/cc-signal-server`, `apps/cc-relay-server`.

Assinaturas centrais de *Ports* e tipos que estruturam as fronteiras:

```rust
// cc-domain
pub struct DeviceId(u32); // 9 dígitos (100_000_000..=999_999_999), sempre persistente
pub struct SessionId([u8; 16]);
pub enum ExecutionMode { Portable, InstalledService, ElevatedHelper }
pub enum ElevationState { ElevatedNative, ElevatedOnDemand, Elevating, StandardFallback }
pub enum SessionState {
    Idle, Locating, PendingApproval, AuthenticatingUnattended, RateLimited,
    Elevating, ActiveElevated, ActiveStandard, Reconnecting,
    Rejected, TimedOut, Failed, Terminated, FailSafeCleanup,
    AwaitingRebootReturn, // contrato Fase 2 (RF-37)
}

// cc-cloud-app::ports
pub trait DeviceIdentityStorePort: Send + Sync {
    fn lookup_public_key(&self, id: DeviceId) -> Result<Option<Ed25519PublicKey>, CloudError>;
    fn bind_identity(&self, id: DeviceId, key: Ed25519PublicKey) -> Result<(), CloudError>;
}

pub trait PresenceRegistryPort: Send + Sync {
    fn upsert_online(&self, entry: OnlineDevice) -> Result<(), CloudError>;
    fn resolve(&self, id: DeviceId, now: Timestamp) -> Result<Option<OnlineDevice>, CloudError>;
    fn purge_expired(&self, now: Timestamp) -> usize;
}

// cc-client-app::ports (exemplos principais)
pub trait VideoCodecPort: Send + Sync {
    fn reconfigure(&mut self, profile: QualityProfile, loss_ratio: f32);
    fn encode_frame(&mut self, frame: &RawFrame, dirty: &[Rect]) -> Result<EncodedFrame, MediaError>;
    fn decode_frame(&mut self, encoded: &EncodedFrame, canvas: &mut FrameBuffer) -> Result<(), MediaError>;
}

pub trait PrivilegePort: Send + Sync {
    fn current_elevation(&self) -> ElevationState;
    fn request_local_elevation(&self, handover: &HandoverTicket) -> Result<ElevationOutcome, PlatformError>;
    fn elevate_with_credentials(&self, creds: AdminCredentials, handover: &HandoverTicket) -> Result<ElevationOutcome, PlatformError>;
    fn install_service(&self) -> Result<(), PlatformError>;
    fn uninstall_service(&self) -> Result<(), PlatformError>;
}

pub trait ClockPort: Send + Sync {
    fn now_utc(&self) -> Timestamp;
    fn now_monotonic(&self) -> MonotonicInstant;
}
```

### 2.2. Crates Externas e Justificativas

| Categoria | Crate | Justificativa |
| :--- | :--- | :--- |
| Runtime assíncrono | `tokio` | Runtime padrão para alta concorrência nos servidores em nuvem e I/O não bloqueante no cliente. |
| Transporte QUIC / TLS | `quinn`, `rustls`, `tokio-rustls` | QUIC sobre UDP elimina *head-of-line blocking* entre streams (`RNF-05`), unifica sinalização + descoberta de endpoint UDP (`ADR-01`) e facilita reconexão (`RNF-15`); `tokio-rustls` provê fallback TCP/TLS 443 (`RNF-14`). |
| Criptografia | `snow`, `ed25519-dalek`, `argon2`, `zeroize`, `rand`, `sha2`, `crc32fast` | Noise `XX`/`IK` E2EE (`RNF-06`, `RNF-07`), identidade persistente Ed25519 (`RF-03`), hash Argon2id (`RF-11`, `RNF-08`), limpeza segura de RAM, integridade de arquivos (`RF-25`, `RF-27`). |
| Serialização | `serde`, `postcard` | Formato binário compacto, determinístico e de baixo overhead para controle, input e sinalização. |
| Codec Mídia 100% Rust | `lz4_flex`, `jpeg-encoder`, `zune-jpeg`, `png` | Codec software leve 100% Rust sobre *dirty rects* (`64x64`), sem dependências C/C++: `lz4_flex` lossless para nitidez de texto (*Melhor Qualidade*), JPEG adaptativo para *Balanceado*/*Melhor Velocidade* (`RF-16`, `RF-20`), `png` para screenshots (`RF-35`) e clipboard (`RF-32`). |
| Persistência Nuvem | `redb` | Banco chave-valor ACID embutido 100% Rust para persistência durável do vínculo `DeviceId -> PublicKey` no `cc-signal-server` (`RF-03`, `RF-33`), compatível com binários estáticos `musl`. |
| Interface Desktop | `iced` | GUI nativa 100% Rust (MIT), arquitetura MVU alinhada à Clean Architecture, sem navegador embarcado (`RNF-04`, `RNF-13`), suporte multi-janela (`RF-09`, `RF-22`) e drop de arquivos (`RF-29`). |
| Armazenamento / SO | `keyring`, `directories`, `arboard` (ou wrapper direto em `cc-platform`), `clap` | Armazenamento seguro de credenciais via SO (`RNF-08`), caminhos padrão por SO, CLI limpa de modos (`RF-01`, `RF-02`, `RF-38`). |
| Plataforma (FFI restrito a `cc-platform`) | `windows` (Win32/DXGI/WTS/Services), `x11rb` + `ashpd` + `pipewire` + `evdev`/uinput (Linux), `zbus` (Polkit/systemd/Portal) | Acesso nativo completo e testado em Windows e Linux (`RF-02`, `RF-13`, `RF-16`–`RF-18`, `RF-24`, `RF-38`, `RNF-11`, `RNF-12`). |
| Erros e Observabilidade | `thiserror`, `anyhow`, `tracing`, `tracing-subscriber`, `tracing-appender` | Erros tipados nas libs, contexto ergonômico apenas em `apps/*`, logs estruturados rotacionados com redação (`RNF-19`). |
| Testes e Benchmarks | `proptest`, `criterion`, `tempfile` | Testes baseados em propriedades para protocolo/FSM, benchmarks de latência/codec e diretórios isolados para testes de arquivo. |

### 2.3. Estratégia de Tratamento de Erros

- **Bibliotecas (`crates/*`):** erros fortemente tipados com `thiserror` (`DomainError`, `CryptoError`, `ProtocolError`, `ClientAppError`, `CloudError`, `TransportError`, `MediaError`, `PlatformError`), preservando causa raiz e semântica acionável para a UI em `pt-BR`.
- **Binários (`apps/*`):** `anyhow` apenas na camada de bootstrap/CLI para composição de erros de inicialização.
- **Zero Panics em Produção:** `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` habilitado no workspace para todo código fora de `#[cfg(test)]` ([spec.md §6.2](./spec.md)).
- **Higiene de Segredos:** tipos sensíveis (`PlainPassword`, `AdminCredentials`, chaves efêmeras, `ClipboardPayload` sensível) implementam `ZeroizeOnDrop` e `Debug` mascarado (`[REDACTED]`), impedindo vazamento em logs ou mensagens de erro (`RNF-08`, `RNF-19`).

### 2.4. Uso de Async e Concorrência

- **Núcleo síncrono e puro:** `cc-domain`, `cc-crypto`, `cc-protocol` e `cc-media` são síncronos, facilitando determinismo e reutilização sem dependência de runtime.
- **I/O assíncrono (`tokio`):** `cc-transport`, `cc-cloud-infra` e os loopings de sessão em `apps/*` executam tarefas isoladas por sessão (`SessionId`), garantindo que uma sessão não interfira em outra (`RF-22`).
- **Isolamento de CPU-bound:** codificação/decodificação de frames (`cc-media`), hash Argon2id (`cc-crypto`) e captura bloqueante de SO executam em *threads* dedicadas / `tokio::task::spawn_blocking` com canais limitados (*bounded channels*) para evitar *starvation* do runtime de rede e aplicar *backpressure* natural (`RNF-03`, `RNF-04`, `RNF-05`).
- **Priorização QoS (`ADR-03`):** multiplexação em 5 filas de prioridade (`0: Controle`, `1: Input/Cursor`, `2: Vídeo com descarte de frames obsoletos`, `3: Clipboard`, `4: Arquivos em chunks de 64 KiB com janela adaptativa`).
- **Sincronização:** preferência por passagem de mensagens (`mpsc`/`watch`/`broadcast`) em vez de locks compartilhados; quando necessário estado concorrente (`PresenceRegistryPort`), uso de locks curtos sem segurar guardas através de `.await`.

### 2.5. Política de `unsafe`

- **`#![forbid(unsafe_code)]` obrigatório** em `cc-domain`, `cc-crypto` (nosso código), `cc-protocol`, `cc-client-app`, `cc-cloud-app`, `cc-media`, `cc-transport`, `cc-cloud-infra`, `apps/cc-signal-server`, `apps/cc-relay-server` e `apps/cc-desktop`.
- **Única exceção permitida:** fronteiras FFI de SO estritamente isoladas dentro de `cc-platform` (`windows/*`, `linux/*`, `macos/*`) para chamadas Win32/DXGI/WTS/`SendInput`/`CreateProcessWithLogonW`, X11 SHM/XTest/`uinput`/PipeWire e `SO_PEERCRED`.
- **Regras para cada bloco `unsafe`:** função wrapper segura mínima, encapsulada em módulo interno, com comentário obrigatório `// SAFETY: ...` documentando pré-condições, tempo de vida de ponteiros/handles e liberação RAII (ex.: wrappers `Drop` para `HANDLE`, `HDC`, `HBITMAP`, file descriptors).

---

## 3. Fases e Tarefas

Cada fase entrega um workspace compilável e testável, encerrando apenas após aprovação integral nos portões de qualidade da Seção 5.

### Fase 0 — Bootstrap do Workspace, Observabilidade e CI Base

- [x] **T0.1 — Configurar Cargo Workspace, lints globais e esqueleto dos crates**
  - **Requisitos:** [spec.md §2.2, §6.1–§6.2, §8.1](./spec.md), `RNF-13`.
  - **Arquivos/Módulos:** `Cargo.toml`, `rustfmt.toml`, `clippy.toml`, esqueletos `Cargo.toml`/`src/lib.rs`/`src/main.rs` em `crates/*` e `apps/*`.
  - **Dependências:** Nenhuma.
  - **Critério de aceite:** `cargo check --workspace --all-targets` compila com `#![forbid(unsafe_code)]` nas camadas definidas, lints `unwrap_used`/`expect_used`/`panic` ativos e perfil `[profile.release]` configurado (`lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "abort"`).

- [x] **T0.2 — Implementar logging estruturado rotacionado e redação de segredos**
  - **Requisitos:** `RNF-19`, [spec.md §6.4, §7.3](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-platform/src/common/logging.rs`, `crates/cc-domain/src/redacted.rs`.
  - **Dependências:** `T0.1`.
  - **Critério de aceite:** Rotação de arquivos de log funcional com `tracing-appender`; wrapper `Redacted<T>` mascara valores em `Debug`/`Display`; teste obrigatório `structured_logger_redacts_passwords_admin_credentials_and_clipboard_content` verde.

- [x] **T0.3 — Configurar pipeline de CI multiplataforma e verificação de orçamento de binário**
  - **Requisitos:** `RNF-11`, `RNF-13`, [spec.md §6.6, §8.3](./spec.md).
  - **Arquivos/Módulos:** `.github/workflows/ci.yml`, `deny.toml`.
  - **Dependências:** `T0.1`.
  - **Critério de aceite:** Workflow definido executando `fmt`, `clippy --all-targets -- -D warnings`, `test --workspace`, `cargo deny`/`cargo audit` e check de tamanho do binário portátil (meta ≤ 15 MiB, alerta > 20 MiB) em matriz obrigatória **Windows + Linux** (mais job macOS de compatibilidade).

---

### Fase 1 — Camada 1: Domínio (`cc-domain`), Criptografia (`cc-crypto`) e Protocolo (`cc-protocol`)

- [ ] **T1.1 — Modelar identidade do dispositivo, modos de execução e conectividade**
  - **Requisitos:** `RF-01`, `RF-03`, `RF-04`, `RF-05`, `RN-02`, [spec.md §4.1](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-domain/src/device.rs`, `crates/cc-domain/src/error.rs`.
  - **Dependências:** `T0.1`.
  - **Critério de aceite:** `DeviceId` valida exatamente 9 dígitos, formata em blocos `123 456 789`, faz parsing tolerante a espaços e sanitiza `DisplayName`; ≥ 2 testes unitários para validação/formatação de `DeviceId`, sanitização de nome e transições de `ConnectivityStatus`.

- [ ] **T1.2 — Implementar máquina de estados da sessão (`SessionState`) e `PermissionSet`**
  - **Requisitos:** `RF-06`, `RF-07`, `RF-08`, `RF-09`, `RF-10`, `RF-37` (contrato F2), `RF-38`, `RN-01`, `RN-04`, `RN-05`, `RN-07`, [spec.md §4.1–§4.2](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-domain/src/session.rs`, `crates/cc-domain/src/permissions.rs`.
  - **Dependências:** `T1.1`.
  - **Critério de aceite:** Todas as transições válidas do FSM (incluindo `AuthenticatingUnattended -> ActiveElevated | ActiveStandard`, `PendingApproval -> Elevating -> ActiveElevated | ActiveStandard`, `ActiveStandard -> Elevating`, `TerminateSession` prioritário e contrato `AwaitingRebootReturn`) implementadas; transições ilegais retornam `DomainError`; `PermissionSet` bloqueia auto-escalada (`RN-05`) e converte revogação de input em view-only (`RN-04`); testes unitários cobrindo todas as regras e `rf37_reboot_state_machine_contract_transitions_to_awaiting_return_and_reconnects`.

- [ ] **T1.3 — Implementar políticas de acesso não assistido e `BruteForceGuard`**
  - **Requisitos:** `RF-11`, `RF-14`, `RF-15`, `RN-03`, `RN-05`, `RN-06`, [spec.md §4.1](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-domain/src/unattended.rs`.
  - **Dependências:** `T1.2`.
  - **Critério de aceite:** `UnattendedPolicy::default()` vem desabilitado (`enabled = false`, `inactivity_timeout_secs = None`); `PasswordPolicy` aplica padrão configurável (10–128 chars, ≥ 3 de 4 classes); `BruteForceGuard` determinístico aplica backoff progressivo (3ª falha: 2s, 4s, 8s) e lockout (5ª falha: 900s); testes `rf11_weak_password_is_rejected_by_domain_policy` e `rf14_consecutive_failed_attempts_trigger_progressive_backoff_and_lockout` verdes.

- [ ] **T1.4 — Modelar mídia, entrada, `FailSafeInputTracker`, arquivos, clipboard e `PrivacyGuard` (F2)**
  - **Requisitos:** `RF-16`–`RF-21`, `RF-23`–`RF-25`, `RF-27`–`RF-32`, `RF-36` (contrato F2), `RNF-16`, [spec.md §4.1, §4.4](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-domain/src/media.rs`, `crates/cc-domain/src/input.rs`, `crates/cc-domain/src/transfer.rs`, `crates/cc-domain/src/clipboard.rs`, `crates/cc-domain/src/privacy.rs`.
  - **Dependências:** `T1.1`.
  - **Critério de aceite:** `FailSafeInputTracker` gera `KeyUp`/`MouseUp` para todos os itens retidos; `ClipboardPolicy` aplica limites configuráveis (1 MiB texto, 5 MiB imagem, 10 MiB arquivo); `TransferTask` calcula progresso/taxa e aplica `ConflictStrategy`; `PrivacyGuard` RAII executa restauração obrigatória no `Drop`; teste `rf36_privacy_guard_contract_restores_display_and_input_on_drop_failsafe` verde.

- [ ] **T1.5 — Implementar identidade Ed25519, `SecretString`/`Zeroize` e Argon2id em `cc-crypto`**
  - **Requisitos:** `RF-03`, `RF-11`, `RF-38`, `RNF-08`, [spec.md §3.1, §6.4](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-crypto/src/identity.rs`, `crates/cc-crypto/src/password.rs`, `crates/cc-crypto/src/secret.rs`, `crates/cc-crypto/src/error.rs`.
  - **Dependências:** `T0.1`.
  - **Critério de aceite:** Geração/assinatura/verificação Ed25519, hash e verificação Argon2id com salt aleatório, `SecretString`/`AdminCredentials` com `ZeroizeOnDrop` e `Debug` mascarado; ≥ 2 testes unitários por módulo.

- [ ] **T1.6 — Implementar canal E2EE Noise (`snow`) e `RelayTicket` assinado em `cc-crypto`**
  - **Requisitos:** `RNF-06`, `RNF-07`, `ADR-01`, [spec.md §3.1, §7.3](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-crypto/src/noise.rs`, `crates/cc-crypto/src/ticket.rs`.
  - **Dependências:** `T1.5`.
  - **Critério de aceite:** Handshake Noise com vinculação à identidade Ed25519 do peer, encriptação/decriptação AEAD e emissão/validação de `RelayTicket` com expiração; testes obrigatórios `crypto_noise_handshake_establishes_e2ee_and_detects_ciphertext_tampering` e `crypto_rejects_mitm_with_mismatched_peer_ed25519_identity` verdes.

- [ ] **T1.7 — Implementar protocolo binário versionado e framing seguro em `cc-protocol`**
  - **Requisitos:** `RNF-20`, `RF-36`, `RF-37`, [spec.md §4.3–§4.4](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-protocol/src/frame.rs`, `crates/cc-protocol/src/signal.rs`, `crates/cc-protocol/src/control.rs`, `crates/cc-protocol/src/media.rs`, `crates/cc-protocol/src/input.rs`, `crates/cc-protocol/src/file.rs`, `crates/cc-protocol/src/clipboard.rs`.
  - **Dependências:** `T1.4`, `T1.6`.
  - **Critério de aceite:** Cabeçalho `[protocol_version: u16][channel: u8][payload_len: u32][payload]` com `postcard` e validação estrita de limites máximos (*bounded decoding* anti-OOM); `Capabilities` anuncia `privacy_screen: false, remote_reboot: false`; testes `rf36_mvp_handshake_advertises_privacy_screen_unsupported_safely`, `rf37_mvp_handshake_advertises_remote_reboot_unsupported_safely` e round-trip de todos os grupos de mensagem verdes.

- [ ] **T1.8 — Adicionar testes property-based (`proptest`) para domínio e protocolo**
  - **Requisitos:** [spec.md §7.1](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-protocol/tests/proptest_framing.rs`, `crates/cc-domain/tests/proptest_fsm.rs`.
  - **Dependências:** `T1.7`.
  - **Critério de aceite:** `proptest` comprova que bytes arbitrários/truncados/oversized nunca causam panic no decoder de `cc-protocol`, que todo `DeviceId` válido faz round-trip de formatação/parsing e que sequências aleatórias de eventos preservam invariantes de `SessionState` e `PermissionSet`.

---

### Fase 2 — Serviços em Nuvem (`cc-cloud-*`, `apps/cc-signal-server`, `apps/cc-relay-server`) e Transporte (`cc-transport`)

- [ ] **T2.1 — Implementar *Ports* e casos de uso da nuvem em `cc-cloud-app`**
  - **Requisitos:** `RF-03`, `RF-04`, `RF-06`, `RNF-07`, `RNF-20`, [spec.md §5.3](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-cloud-app/src/ports.rs`, `crates/cc-cloud-app/src/use_cases/{register,heartbeat,resolve,mediate,relay_ticket}.rs`, `crates/cc-cloud-app/src/fakes.rs`.
  - **Dependências:** `T1.7`.
  - **Critério de aceite:** Casos de uso puros sem I/O validam assinatura Ed25519 na posse do `DeviceId`, verificam compatibilidade de versão (`ProtocolVersionMismatch`), consultam `DeviceIdentityStorePort` para impedir hijacking permanente, expiram apenas presença no `PresenceRegistryPort` via `ClockPort` e emitem `RelayTicket`; testes unitários `rf03_signal_server_rejects_duplicate_id_spoofing_with_wrong_public_key`, `cloud_signal_registers_resolves_and_expires_stale_device_after_heartbeat_ttl` e `cloud_signal_rejects_incompatible_protocol_version_and_invalid_signature` verdes.

- [ ] **T2.2 — Implementar adaptadores de infraestrutura em `cc-cloud-infra`**
  - **Requisitos:** `RF-03`, `RF-33`, `RNF-07`, `RNF-14`, [spec.md §3.1, §5.3](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-cloud-infra/src/{identity_store_redb,presence_memory,rate_limit,ticket_signer,tls}.rs`.
  - **Dependências:** `T2.1`.
  - **Critério de aceite:** `RedbIdentityStore` persiste `DeviceId -> Ed25519PublicKey` em disco sobrevivendo a reabertura do arquivo; `MemoryPresenceRegistry` é thread-safe com TTL; rate limiter por IP limita abuso; ≥ 2 testes de contrato por adaptador (incluindo persistência após reabertura de `redb`).

- [ ] **T2.3 — Implementar binário `apps/cc-signal-server` (QUIC + fallback TCP/TLS 443)**
  - **Requisitos:** `RF-03`, `RF-04`, `RF-06`, `RNF-14`, `RNF-20`, `ADR-01`, [spec.md §5.3](./spec.md).
  - **Arquivos/Módulos:** `apps/cc-signal-server/src/{main,config,quic_listener,tls_listener,handler}.rs`.
  - **Dependências:** `T2.2`.
  - **Critério de aceite:** Servidor escuta simultaneamente QUIC (UDP — observando endpoint público UDP do peer) e TCP/TLS 443 (fallback), despachando para `cc-cloud-app` com shutdown gracioso e logs estruturados; testes de integração validando registro/resolução em ambos os transportes.

- [ ] **T2.4 — Implementar binário `apps/cc-relay-server` (retransmissão opaca stateless)**
  - **Requisitos:** `RNF-07`, `RNF-14`, `ADR-01`, [spec.md §5.3, §7.3](./spec.md).
  - **Arquivos/Módulos:** `apps/cc-relay-server/src/{main,config,session_pairer,forwarder}.rs`.
  - **Dependências:** `T2.2`.
  - **Critério de aceite:** Valida assinatura/expiração do `RelayTicket` sem banco de dados, pareia peers A↔B por `SessionId` em QUIC e TCP/TLS 443, encaminha bytes opacos com buffers reutilizados e aplica rate limit + idle timeout; testes `cloud_relay_pairs_valid_tickets_and_forwards_encrypted_bytes_opaquely` e `cloud_relay_rejects_expired_or_tampered_ticket_and_enforces_idle_timeout` verdes.

- [ ] **T2.5 — Implementar transporte cliente em `cc-transport` (Sinalização, *Happy Eyeballs* P2P/Relay e túnel E2EE)**
  - **Requisitos:** `RNF-02`, `RNF-06`, `RNF-07`, `RNF-14`, `ADR-01`.
  - **Arquivos/Módulos:** `crates/cc-transport/src/{signaling_client,happy_eyeballs,quic_peer,tls_fallback,e2ee_channel}.rs`.
  - **Dependências:** `T1.7`, `T2.3`, `T2.4`.
  - **Critério de aceite:** Cliente conecta ao `cc-signal-server` via QUIC com fallback TCP/TLS 443; executa *UDP hole punching* QUIC direto e cai transparentemente para `cc-relay-server` após 800 ms (ou imediatamente se UDP bloqueado); estabelece Noise E2EE sobre qualquer um dos caminhos; testes de contrato cobrindo caminho direto e fallback forçado.

- [ ] **T2.6 — Implementar QoS multi-stream (`ADR-03`) e reconexão em microquedas (`RNF-15`)**
  - **Requisitos:** `RNF-03`, `RNF-05`, `RNF-15`, `ADR-03`, [spec.md §7.3](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-transport/src/{qos_scheduler,reconnect}.rs`.
  - **Dependências:** `T2.5`.
  - **Critério de aceite:** Agendador entrega canais 0 (controle) e 1 (input) com prioridade estrita sobre canal 4 (arquivos em chunks 64 KiB com janela adaptativa) e descarta frames obsoletos no canal 2 (vídeo); reconexão automática tenta por 30s com backoff exponencial antes de encerrar; testes `transport_qos_delivers_input_and_control_ahead_of_bulk_file_transfer`, `transport_backpressure_throttles_file_stream_without_dropping_control_channel` e `session_auto_reconnects_within_window_after_transient_network_drop` verdes.

- [ ] **T2.7 — Criar suíte E2E de nuvem e transporte em `tests/`**
  - **Requisitos:** `RF-03`, `RF-06`, `RNF-05`, `RNF-06`, `RNF-07`, `RNF-14`, `RNF-15`, `RNF-20`.
  - **Arquivos/Módulos:** `tests/cloud_and_transport_e2e.rs`.
  - **Dependências:** `T2.6`.
  - **Critério de aceite:** Instancia `cc-signal-server` + `cc-relay-server` + dois clientes em `localhost`, validando registro persistente pós-restart do signal server, conexão direta QUIC, fallback relay TCP/TLS 443, opacidade E2EE e priorização sob carga.

---

### Fase 3 — Camada 2 Local (`cc-client-app`): Casos de Uso, Sessão e Elevação (`RF-38`)

- [ ] **T3.1 — Definir todos os *Ports* e *fakes* determinísticos em `cc-client-app`**
  - **Requisitos:** [spec.md §5.1, §7.1](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-client-app/src/ports/{mod,screen,codec,input,privilege,fs,clipboard,credentials,storage,transport,clock,advanced}.rs`, `crates/cc-client-app/src/fakes/`.
  - **Dependências:** `T1.7`.
  - **Critério de aceite:** Todos os 12 *traits* de `spec.md §5.1` (incluindo `AdvancedControlPort` no-op para Fase 2) compilam com `#![forbid(unsafe_code)]` e *test doubles* determinísticos in-memory prontos para os casos de uso.

- [ ] **T3.2 — Implementar casos de uso de modo portátil, serviço, identidade persistente, conectividade e nome**
  - **Requisitos:** `RF-01`, `RF-02`, `RF-03`, `RF-04`, `RF-05`, `RN-02`.
  - **Arquivos/Módulos:** `crates/cc-client-app/src/use_cases/{startup,service_lifecycle,device_identity,connectivity,display_name}.rs`.
  - **Dependências:** `T3.1`.
  - **Critério de aceite:** Testes obrigatórios `rf01_portable_starts_without_admin_or_install_and_leaves_no_background_service_on_exit`, `rf01_portable_does_not_persist_unattended_or_system_changes_without_explicit_action`, `rf02_install_service_registers_autostart_and_elevated_context`, `rf02_uninstall_service_removes_daemon_and_keeps_clean_state_on_failure`, `rf03_device_id_is_unique_persistent_and_formatted_in_readable_blocks`, `rf04_status_transitions_connecting_to_online_on_signal_ack`, `rf04_status_transitions_to_reconnecting_and_offline_with_clear_error_on_network_loss`, `rf05_requester_display_name_is_persisted_and_sent_in_access_request` e `rf05_empty_or_oversized_display_name_is_sanitized_or_falls_back_to_device_id` verdes.

- [ ] **T3.3 — Implementar casos de uso de Acesso Assistido (solicitação, aceite, permissões, encerramento e timeout)**
  - **Requisitos:** `RF-06`, `RF-07`, `RF-08`, `RF-09`, `RF-10`, `RN-01`, `RN-04`, `RNF-10`.
  - **Arquivos/Módulos:** `crates/cc-client-app/src/use_cases/{request_session,assisted_session}.rs`.
  - **Dependências:** `T3.2`.
  - **Critério de aceite:** Testes obrigatórios `rf06_connection_request_emits_ordered_states_locating_to_pending_approval`, `rf06_connection_request_to_offline_or_invalid_id_returns_specific_error`, `rf07_assisted_session_never_activates_without_explicit_local_accept`, `rf07_local_decline_immediately_notifies_controller_and_closes_channel`, `rf08_initial_permissions_applied_on_accept_restrict_disabled_capabilities`, `rf08_revoking_input_or_file_permission_mid_session_takes_immediate_effect`, `rf09_assisted_user_terminate_overrides_any_controller_action_immediately`, `rf09_assisted_session_always_exposes_active_session_indicator_state`, `rf10_unanswered_request_expires_after_configured_120s_timeout` e `rf10_accept_before_timeout_cancels_expiration_timer` verdes.

- [ ] **T3.4 — Implementar Elevação de Privilégios como Modo Padrão e Handover IPC (`RF-38`)**
  - **Requisitos:** `RF-38`, `RN-07`, `ADR-02`, [spec.md §7.2](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-client-app/src/use_cases/elevation_handover.rs`.
  - **Dependências:** `T3.3`.
  - **Critério de aceite:** Fluxo padrão oferece modo administrativo, gera token efêmero de handover 32 bytes, suporta elevação local ou via credenciais administrativas E2EE (zeroizadas após uso) e faz fallback transparente para `StandardFallback` com retry sob demanda; testes obrigatórios `rf38_default_connection_offers_elevated_mode_and_completes_handover_preserving_session`, `rf38_technician_can_elevate_standard_user_with_admin_credentials_zeroized_after_use` e `rf38_elevation_denied_falls_back_transparently_to_standard_mode_with_on_demand_retry` verdes.

- [ ] **T3.5 — Implementar casos de uso de Acesso Não Assistido (instalado e portátil)**
  - **Requisitos:** `RF-11`, `RF-12`, `RF-13`, `RF-14`, `RF-15`, `RN-03`, `RN-05`, `RN-06`, `RNF-08`.
  - **Arquivos/Módulos:** `crates/cc-client-app/src/use_cases/unattended_access.rs`.
  - **Dependências:** `T3.3`, `T3.4`.
  - **Critério de aceite:** Suporta configuração explícita tanto em serviço instalado (`ActiveElevated`) quanto em modo portátil (`ActiveStandard` com elevação sob demanda); timeout de inatividade opcional desativado por padrão (`RN-06`); testes obrigatórios `rf11_unattended_is_disabled_by_default_and_stores_argon2_hash_when_enabled`, `rf12_valid_unattended_password_starts_session_without_local_approval`, `rf12_invalid_unattended_password_is_rejected_without_leaking_state`, `rf13_service_mode_registers_online_and_accepts_unattended_session_without_user_login`, `rf13_session_survives_transition_from_lock_screen_to_user_desktop`, `rf14_password_rotation_or_disable_invalidates_previous_credentials_immediately`, `rf15_unattended_policy_enforces_configured_view_only_and_transfer_flags` e `rf15_controller_cannot_self_escalate_beyond_unattended_policy` verdes.

- [ ] **T3.6 — Implementar controle de streaming, monitores individuais, view-only, atalhos, multi-sessão, favoritos e screenshot**
  - **Requisitos:** `RF-16`–`RF-24`, `RF-33`, `RF-35`, `RNF-16`.
  - **Arquivos/Módulos:** `crates/cc-client-app/src/use_cases/{stream_desktop,input_dispatch,session_manager,favorites,screenshot}.rs`.
  - **Dependências:** `T3.3`, `T3.5`.
  - **Critério de aceite:** Testes obrigatórios `rf16_screen_capture_encodes_transmits_and_decodes_frame_within_protocol`, `rf16_congestion_drops_stale_intermediate_frames_and_requests_keyframe`, `rf18_monitor_enumeration_and_switching_updates_capture_target_and_bounds`, `rf18_disconnected_monitor_falls_back_gracefully_to_primary_display`, `rf21_cursor_shape_and_hotspot_updates_propagate_to_controller`, `rf21_unchanged_cursor_shape_is_deduplicated_to_save_bandwidth`, `rf22_controller_maintains_two_independent_sessions_without_cross_talk`, `rf22_closing_or_dropping_one_session_keeps_other_active_sessions_unaffected`, `rf23_view_only_blocks_all_outbound_mouse_and_keyboard_events`, `rf23_toggling_view_only_mid_session_releases_currently_held_keys`, `rf24_special_shortcut_message_dispatches_os_specific_handler`, `rf24_ctrl_alt_del_without_elevated_service_returns_informative_warning`, `rf33_successful_connection_records_recent_entry_with_editable_alias_and_favorite_flag`, `rf33_history_respects_max_capacity_and_recovers_from_corrupted_storage_file`, `rf35_screenshot_saves_latest_decoded_remote_frame_as_valid_png`, `rf35_screenshot_before_first_frame_or_on_unwritable_path_returns_handled_error` e `abrupt_disconnect_triggers_failsafe_releasing_all_held_keys_and_mouse_buttons` verdes.

- [ ] **T3.7 — Implementar casos de uso de Transferência de Arquivos (integrado, direto e Drag & Drop)**
  - **Requisitos:** `RF-25`, `RF-26`, `RF-27`, `RF-28`, `RF-29`, `RN-04`, `RNF-05`.
  - **Arquivos/Módulos:** `crates/cc-client-app/src/use_cases/file_transfer.rs`.
  - **Dependências:** `T3.3`, `T3.5`.
  - **Critério de aceite:** Chunks de 64 KiB com CRC32 e verificação SHA-256 final, modo direto sem inicializar `ScreenCapturePort`, remoção de `.part` no cancelamento, conflitos *Substituir*/*Ignorar*/*Renomear* (*aplicar a todos*), `mkdir`/`rename`/`delete`, drop de múltiplos caminhos; testes obrigatórios `rf25_bidirectional_upload_and_download_preserves_directory_tree_and_checksum`, `rf25_path_traversal_and_unauthorized_transfer_attempts_are_blocked`, `rf26_direct_file_only_session_transfers_files_without_starting_video_pipeline`, `rf26_direct_file_mode_enforces_same_assisted_accept_or_unattended_auth`, `rf27_transfer_emits_monotonic_progress_speed_and_completion_events`, `rf27_cancelling_active_transfer_stops_chunks_and_cleans_partial_temp_file`, `rf28_conflict_strategies_overwrite_skip_and_rename_behave_as_specified`, `rf28_remote_mkdir_rename_and_delete_succeed_when_permitted_and_fail_safely_on_error`, `rf29_drop_event_queues_multiple_local_paths_to_active_remote_directory` e `rf29_drop_event_is_ignored_with_feedback_when_file_permission_is_disabled` verdes.

- [ ] **T3.8 — Implementar casos de uso de Sincronização de Clipboard e guia de permissões do SO**
  - **Requisitos:** `RF-30`, `RF-31`, `RF-32`, `RNF-12`.
  - **Arquivos/Módulos:** `crates/cc-client-app/src/use_cases/{clipboard_sync,os_permissions}.rs`.
  - **Dependências:** `T3.3`.
  - **Critério de aceite:** Supressão de eco por hash + origem, pausa sem vazamento retroativo ao reativar, rejeição não bloqueante acima dos limites de tamanho, guia passo a passo em `pt-BR` para permissões ausentes; testes obrigatórios `rf30_text_copied_on_either_peer_syncs_to_opposite_peer_utf8_intact`, `rf30_received_clipboard_update_does_not_trigger_infinite_echo_loop`, `rf31_pausing_clipboard_blocks_both_outbound_and_inbound_sync`, `rf31_reenabling_clipboard_does_not_retroactively_leak_secret_copied_while_paused`, `rf32_image_payload_within_size_limit_syncs_correctly`, `rf32_oversized_clipboard_payload_is_rejected_without_stalling_session` e `platform_permission_check_detects_missing_screen_or_input_grants_and_builds_guide` verdes.

---

### Fase 4 — Mídia 100% Rust (`cc-media`) e Adaptadores de Plataforma Windows & Linux (`cc-platform`)

- [ ] **T4.1 — Implementar codec software leve 100% Rust (tiles `64x64` + `lz4_flex` + JPEG adaptativo)**
  - **Requisitos:** `RF-16`, `RF-20`, `RF-21`, `RNF-03`, `RNF-04`, `RNF-13`, [spec.md §3.1](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-media/src/{tile_codec,dirty_rects,rate_control,cursor_cache}.rs`.
  - **Dependências:** `T3.1`.
  - **Critério de aceite:** Zero dependências C/C++ e `#![forbid(unsafe_code)]`; detecção incremental de tiles alterados (`64x64`), modo lossless `lz4_flex` (*Melhor Qualidade*), modo lossy `jpeg-encoder`/`zune-jpeg` (*Balanceado*/*Melhor Velocidade*), adaptação automática de qualidade/FPS sob perda de pacotes e deduplicação de cursor; testes `rf20_switching_quality_profile_reconfigures_encoder_bitrate_and_fps_targets` e `rf20_auto_profile_adapts_down_on_packet_loss_and_recovers_on_stable_link` verdes.

- [ ] **T4.2 — Implementar projeção de viewport/escala, letterboxing e exportação PNG de screenshot**
  - **Requisitos:** `RF-17`, `RF-19`, `RF-35`.
  - **Arquivos/Módulos:** `crates/cc-media/src/{viewport,screenshot_png}.rs`.
  - **Dependências:** `T4.1`.
  - **Critério de aceite:** Projeção exata de ponteiro nos modos *Ajustar à janela*, *1:1* e *Tela Cheia* com DPI/resoluções distintas; cliques em faixas de letterboxing ignorados; gravação PNG válida em `cc-media`; testes `rf17_mouse_coordinates_normalize_and_scale_accurately_across_resolutions`, `rf19_scale_modes_compute_expected_viewport_and_pointer_projection` e `rf19_aspect_ratio_letterboxing_ignores_out_of_bounds_pointer_clicks` verdes.

- [ ] **T4.3 — Implementar adaptadores comuns em `cc-platform::common` (FS, Keyring, Storage, Teclado ABNT2)**
  - **Requisitos:** `RF-03`, `RF-17`, `RF-25`, `RF-28`, `RF-33`, `RNF-08`.
  - **Arquivos/Módulos:** `crates/cc-platform/src/common/{fs_adapter,keyring_adapter,local_storage,keymap_abnt2}.rs`.
  - **Dependências:** `T3.1`.
  - **Critério de aceite:** `FsAdapter` bloqueia *path traversal* (`..`) e escreve via `.part` + rename atômico; `KeyringAdapter` usa Keyring do SO; `LocalStorage` persiste favoritos/recentes com recuperação de arquivo corrompido; tabela de mapeamento ABNT2/dead keys/`Ctrl`↔`Cmd` validada no teste obrigatório `rf17_keyboard_maps_abnt2_and_cross_os_modifiers_ctrl_cmd_correctly`.

- [ ] **T4.4 — Implementar captura de tela e detecção de permissões no Linux (`cc-platform::linux`)**
  - **Requisitos:** `RF-16`, `RF-18`, `RF-21`, `RNF-11`, `RNF-12`.
  - **Arquivos/Módulos:** `crates/cc-platform/src/linux/{screen_x11,screen_wayland_portal,cursor,permissions}.rs`.
  - **Dependências:** `T4.3`.
  - **Critério de aceite:** Enumera monitores individuais e captura quadros + cursor em X11 (XCB/SHM) e Wayland (XDG Desktop Portal / PipeWire), detecta sessão gráfica/permissões ausentes gerando instruções em `pt-BR`; testes de contrato compilam e passam no runner Linux (com fallback seguro em ambiente headless/Xvfb no CI).

- [ ] **T4.5 — Implementar entrada, clipboard, serviço `systemd` e elevação Polkit/IPC no Linux (`cc-platform::linux`)**
  - **Requisitos:** `RF-01`, `RF-02`, `RF-13`, `RF-17`, `RF-24`, `RF-30`–`RF-32`, `RF-38`, `RNF-11`, `RNF-16`.
  - **Arquivos/Módulos:** `crates/cc-platform/src/linux/{input_xtest,input_uinput,clipboard,systemd_service,polkit_elevation,ipc_unix}.rs`.
  - **Dependências:** `T4.4`.
  - **Critério de aceite:** Injeção de mouse/teclado/atalhos especiais com liberação fail-safe, clipboard texto/imagem, geração/instalação/remoção de unidade `systemd` (disponível pré-login), elevação via `pkexec`/Polkit e handover autenticado via Unix Domain Socket (`SO_PEERCRED`); testes de contrato verdes no CI Linux (incluindo handover IPC real em teste local).

- [ ] **T4.6 — Implementar captura de tela no Windows (`cc-platform::windows`)**
  - **Requisitos:** `RF-13`, `RF-16`, `RF-18`, `RF-21`, `RNF-11`.
  - **Arquivos/Módulos:** `crates/cc-platform/src/windows/{screen_dxgi,screen_gdi_fallback,cursor,monitors}.rs`.
  - **Dependências:** `T4.3`.
  - **Critério de aceite:** DXGI Desktop Duplication com troca de monitores individuais (incluindo coordenadas negativas no desktop virtual) e fallback automático para GDI em desktops protegidos (Winlogon/tela bloqueada/UAC), com handles encapsulados via RAII e comentários `// SAFETY:`; testes de contrato verdes no CI Windows.

- [ ] **T4.7 — Implementar entrada, atalhos (`SendSAS`) e clipboard no Windows (`cc-platform::windows`)**
  - **Requisitos:** `RF-17`, `RF-24`, `RF-30`–`RF-32`, `RNF-11`, `RNF-16`.
  - **Arquivos/Módulos:** `crates/cc-platform/src/windows/{input_sendinput,sas_shortcut,clipboard_win32}.rs`.
  - **Dependências:** `T4.6`.
  - **Critério de aceite:** `SendInput` com scancodes/ABNT2 e liberação fail-safe, `Ctrl+Alt+Del` via `SendSAS` quando serviço elevado (e erro informativo quando portátil não elevado), clipboard Win32 texto/imagem/arquivos com supressão de eco; testes de contrato verdes no CI Windows.

- [ ] **T4.8 — Implementar Serviço Windows, Elevação UAC/Credenciais e Handover Named Pipe (`cc-platform::windows`)**
  - **Requisitos:** `RF-01`, `RF-02`, `RF-13`, `RF-38`, `ADR-02`, `RNF-11`.
  - **Arquivos/Módulos:** `crates/cc-platform/src/windows/{win_service,session_broker,uac_elevation,ipc_named_pipe}.rs`.
  - **Dependências:** `T4.7`.
  - **Critério de aceite:** Serviço `LocalSystem` com `WTSGetActiveConsoleSessionId` + `DuplicateTokenEx` + `CreateProcessAsUser` para acesso pré-login/UAC; elevação portátil via `ShellExecuteEx` (`"runas"`) e `CreateProcessWithLogonW` (credenciais zeroizadas imediatamente); Named Pipe com DACL restrita + token efêmero 32 bytes; testes de contrato de IPC/serviço verdes no CI Windows.

- [ ] **T4.9 — Estruturar módulo de compatibilidade macOS (`cc-platform::macos`)**
  - **Requisitos:** `RNF-11`, `RNF-12`, [spec.md §2.2, §8.3](./spec.md).
  - **Arquivos/Módulos:** `crates/cc-platform/src/macos/{mod,permissions_tcc,stubs}.rs`.
  - **Dependências:** `T4.3`.
  - **Critério de aceite:** Adaptadores macOS isolados sob `#[cfg(target_os = "macos")]` implementam os *Ports* com detecção de permissões TCC (*Gravação de Tela* / *Acessibilidade*) e instruções em `pt-BR`, compilando sem warnings e passando a suíte de workspace no runner macOS.

---

### Fase 5 — Interface Desktop (`apps/cc-desktop` em `iced`), Integração E2E e Empacotamento

- [ ] **T5.1 — Implementar entrypoint único (`clap`), DI e internacionalização `pt-BR` em `apps/cc-desktop`**
  - **Requisitos:** `RF-01`, `RF-02`, `RF-38`, `RNF-01`, `RNF-18`, `RNF-20`.
  - **Arquivos/Módulos:** `apps/cc-desktop/src/{main,cli,bootstrap,i18n/pt_br}.rs`.
  - **Dependências:** `T2.6`, `T3.8`, `T4.5`, `T4.8`, `T4.9`.
  - **Critério de aceite:** Binário único aceita `--portable`, `--service`, `--elevated-helper --handover-ipc <id>`, `--install`, `--uninstall`; inicia modo portátil sem privilégios administrativos em < 5s (`RNF-01`); todas as strings de UI centralizadas em `i18n/pt_br.rs` (pronto para i18n futuro); ≥ 2 testes unitários de parsing CLI e lookup i18n.

- [ ] **T5.2 — Implementar Tela Inicial Unificada MVU (`iced`)**
  - **Requisitos:** `RF-03`, `RF-04`, `RF-05`, `RF-06`, `RF-11`, `RF-15`, `RF-26`, `RF-33`, `RNF-12`, `RNF-17`, `RNF-18`.
  - **Arquivos/Módulos:** `apps/cc-desktop/src/ui/{app,home_view,settings_modal,permissions_banner}.rs`.
  - **Dependências:** `T5.1`.
  - **Critério de aceite:** Tela dividida claramente em **"Receber Suporte (Este Dispositivo)"** (ID `123 456 789` + botão copiar 1 clique, status de nuvem, acesso não assistido configurável no modo instalado ou portátil, banner de permissões do SO) e **"Prestar Suporte (Conectar a Outro Dispositivo)"** (campo ID, conectar tela ou só arquivos, favoritos/recentes, nome de exibição); testes unitários MVU cobrindo transições de estado da tela inicial.

- [ ] **T5.3 — Implementar Modal de Aceite Ad-Hoc e Indicador Flutuante Persistente (*Always-on-Top*)**
  - **Requisitos:** `RF-07`, `RF-08`, `RF-09`, `RF-38`, `RN-01`, `RN-04`, `RN-07`, `RNF-10`.
  - **Arquivos/Módulos:** `apps/cc-desktop/src/ui/{accept_modal,active_session_bar}.rs`.
  - **Dependências:** `T5.2`.
  - **Critério de aceite:** Modal destaca **"Aceitar com Acesso Completo (Administrador)"** como ação padrão, oferece **"Aceitar em Modo Padrão"**, checkboxes de permissões e **"Recusar"**; barra flutuante *always-on-top* permanece sempre visível em sessões assistidas com toggles em tempo real e botão vermelho **"Encerrar Sessão"** de 1 clique; testes unitários MVU validando que o indicador não pode ser ocultado (`RNF-10`) e que o clique em encerrar dispara `TerminateSession` imediato.

- [ ] **T5.4 — Implementar Janela do Controlador multi-sessão e Barra de Ferramentas Retrátil**
  - **Requisitos:** `RF-16`–`RF-24`, `RF-29`, `RF-31`, `RF-34`, `RF-35`, `RF-38`, `RN-07`.
  - **Arquivos/Módulos:** `apps/cc-desktop/src/ui/{controller_window,remote_canvas,toolbar,elevation_dialog}.rs`.
  - **Dependências:** `T5.3`, `T4.2`.
  - **Critério de aceite:** Suporte a múltiplas abas/janelas simultâneas via `iced::daemon`, renderização de canvas remoto + cursor, captura de eventos mouse/teclado/`FileDropped`, barra retrátil com troca de monitor individual, escala, qualidade, view-only, toggle clipboard, arquivos, atalhos especiais, screenshot e badge/botão *Solicitar Elevação* (com diálogo seguro de credenciais administrativas); testes obrigatórios `rf34_toolbar_collapse_and_expand_updates_ui_state_and_preserves_viewport` e `rf34_toolbar_actions_reflect_live_session_permissions_and_elevation_badge` verdes.

- [ ] **T5.5 — Implementar Interface do Gerenciador de Arquivos (Painel Duplo)**
  - **Requisitos:** `RF-25`, `RF-26`, `RF-27`, `RF-28`, `RF-29`.
  - **Arquivos/Módulos:** `apps/cc-desktop/src/ui/{file_manager_view,conflict_modal}.rs`.
  - **Dependências:** `T5.4`.
  - **Critério de aceite:** Painel duplo Local ↔ Remoto acessível dentro da sessão ou diretamente no modo arquivos, fila de transferências com progresso/velocidade/cancelamento, ações de pasta/renomear/excluir e modal de conflitos (*Substituir*, *Ignorar*, *Renomear* + *Aplicar a todos*); ≥ 2 testes unitários MVU cobrindo fila de transferências e resolução de conflitos.

- [ ] **T5.6 — Executar suíte completa de integração ponta a ponta (`tests/`) e auditoria da matriz de testes**
  - **Requisitos:** `RF-01`–`RF-38`, `RNF-01`–`RNF-20` (exceto `RNF-09`), `RN-01`–`RN-07`, [spec.md §7.2–§7.3](./spec.md).
  - **Arquivos/Módulos:** `tests/{assisted_session_e2e,unattended_session_e2e,file_transfer_e2e,clipboard_and_multisession_e2e}.rs`.
  - **Dependências:** `T5.5`.
  - **Critério de aceite:** Todos os testes obrigatórios nomeados em [spec.md §7.2 e §7.3](./spec.md) (≥ 2 testes por recurso/capacidade) implementados e passando simultaneamente nos runners Windows e Linux.

- [ ] **T5.7 — Criar benchmarks de desempenho (`criterion`) e validar metas não funcionais**
  - **Requisitos:** `RNF-01`, `RNF-02`, `RNF-03`, `RNF-04`, `RNF-05`, `RNF-13`.
  - **Arquivos/Módulos:** `crates/cc-media/benches/tile_codec_bench.rs`, `crates/cc-protocol/benches/framing_bench.rs`, `crates/cc-crypto/benches/noise_bench.rs`.
  - **Dependências:** `T5.6`.
  - **Critério de aceite:** `cargo bench --no-run` compila limpo; execução em hardware de referência comprova tempo de codificação/decodificação de frame 1080p compatível com fluidez interativa (< 16 ms em *dirty rects* típicos), abertura do portátil ≤ 5s, primeiro quadro ≤ 3s e tamanho do binário dentro do orçamento.

- [ ] **T5.8 — Configurar empacotamento multiplataforma (Windows, Linux e OCI Nuvem)**
  - **Requisitos:** `RF-01`, `RF-02`, `RNF-11`, `RNF-13`, `RNF-20`, [spec.md §8.1–§8.2](./spec.md).
  - **Arquivos/Módulos:** `packaging/linux/{c-connect.service,appimage.sh,deb/}`, `packaging/windows/build-release.ps1`, `packaging/cloud/{Dockerfile.signal,Dockerfile.relay}`, `.github/workflows/release.yml`.
  - **Dependências:** `T5.7`.
  - **Critério de aceite:** Pipeline de release gera `c-connect.exe` portátil/instalável (gancho pronto para assinatura Authenticode), binário único + unidade `systemd` + pacote Linux, e imagens OCI *distroless/scratch* `musl` para `cc-signal-server` e `cc-relay-server`, com validação automática do teto de tamanho do binário portátil.

---

## 4. Estratégia de Testes

Seguindo a pirâmide definida em [spec.md §7](./spec.md) e a política obrigatória de **no mínimo 2 testes automatizados por recurso/funcionalidade**:

1. **Testes Unitários (Camadas 1, 2 e MVU):**
   - Executam em milissegundos usando *fakes* determinísticos (`FakeClock`, `FakeScreenCapture`, `FakeInputInjector`, `FakePrivilege`, `FakeTransport`, `InMemoryIdentityStore`).
   - Cobrem 100% das transições de `SessionState`, regras de negócio `RN-01`–`RN-07`, todos os fluxos de erro e os estados MVU de `apps/cc-desktop` (sem exigir janela real).
2. **Testes de Contrato de Adaptadores (Camada 3):**
   - `cc-crypto`: handshake Noise, detecção de adulteração/MITM, Argon2id, `RelayTicket`, `Zeroize`.
   - `cc-media`: codec software 100% Rust (`lz4_flex` + JPEG), adaptação de perfil, viewport/letterboxing, PNG.
   - `cc-cloud-infra`: durabilidade do `RedbIdentityStore` após fechamento/reabertura, expiração TTL de presença, rate limiting.
   - `cc-platform`: executados nativamente nos runners **Windows** e **Linux** do CI (captura, mapeamento ABNT2, IPC Named Pipe / Unix Socket `SO_PEERCRED`, guarda de filesystem, Keyring, serviço/permissões).
3. **Testes de Integração Ponta a Ponta (`tests/`):**
   - Subida efêmera em `localhost` de `cc-signal-server` + `cc-relay-server` + múltiplos clientes `cc-client-app` + `cc-transport`.
   - Validam descoberta QUIC e fallback TCP/TLS 443, hole punching + fallback relay opaco, persistência de `DeviceId` pós-restart do servidor, QoS sob saturação de transferência de arquivos, reconexão em microquedas, fail-safe de teclas presas, acesso assistido/elevação e não assistido (serviço e portátil).
4. **Testes Property-Based (`proptest`):**
   - Fuzzing determinístico do decoder `cc-protocol` (frames truncados, corrompidos ou acima do limite), round-trip de `DeviceId` e invariantes da máquina de estados/`PermissionSet`.
5. **Benchmarks (`criterion`):**
   - Medição de throughput e latência do codec *dirty-rects* (`cc-media`), serialização `postcard` (`cc-protocol`) e cifragem Noise (`cc-crypto`) para garantir `RNF-03`, `RNF-04` e `RNF-05`.

---

## 5. Portões de Qualidade (Quality Gates)

Nenhuma fase (Fase 0 a Fase 5) é considerada concluída até passar integralmente em todos os comandos abaixo:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Verificações adicionais obrigatórias por fase/CI ([spec.md §6.6, §8.3](./spec.md)):

- Presença de `#![forbid(unsafe_code)]` em todos os crates fora de `cc-platform` e comentário `// SAFETY:` em 100% dos blocos `unsafe` de `cc-platform`.
- `cargo deny check` / `cargo audit` sem vulnerabilidades conhecidas nem licenças incompatíveis.
- Conferência de cobertura da matriz obrigatória de [spec.md §7.2–§7.3](./spec.md) (≥ 2 testes passando por recurso introduzido na fase).
- Execução verde da matriz **Windows + Linux** no CI (mais checagem de compilação/testes no runner macOS).
- Na Fase 5, verificação de orçamento de tamanho do executável portátil `release` (meta ≤ 15 MiB; alerta > 20 MiB).

---

## 6. Riscos e Pontos em Aberto

### 6.1. Riscos Técnicos e Mitigações

| Risco | Impacto | Mitigação no Plano |
| :--- | :---: | :--- |
| **Captura/Input em Wayland (Linux)** varia entre compositores (GNOME, KDE, wlroots) e exige consentimento via XDG Desktop Portal | Alto | Isolar backend X11 e backend Wayland Portal/PipeWire em `cc-platform::linux` (`T4.4`–`T4.5`), com detecção automática e guia de permissões `pt-BR` (`RNF-12`). |
| **Interação com Winlogon/UAC no Windows** (desktop seguro bloqueia DXGI comum e exige contexto `LocalSystem` + `WTS` token) | Alto | Implementar fallback GDI em `T4.6` e broker `LocalSystem` com `CreateProcessAsUser` + handover Named Pipe autenticado em `T4.8`, testados no CI Windows. |
| **Tamanho do executável portátil com `iced` (`wgpu` + `tiny-skia`)** ultrapassar o orçamento de `RNF-13` | Médio | Monitorar tamanho já no CI (`T0.3`, `T5.8`), usar codec 100% Rust leve sem libs C pesadas, aplicar `lto = "fat"`, `strip = "symbols"` e `panic = "abort"`, e avaliar desabilitar backends gráficos não usados do `wgpu` se necessário. |
| **Largura de banda do codec de tiles 100% Rust** em telas com vídeo em movimento intenso | Médio | Aplicar *dirty rects* `64x64`, JPEG lossy adaptativo sob perda/congestão (`T4.1`), descarte de frames obsoletos no QoS (`T2.6`) e manter `VideoCodecPort` pronta para plugar codec inter-frame/HW pós-MVP. |
| **Alertas de SmartScreen / Antivírus** em binário portátil Windows não assinado | Alto | Preparar pipeline de assinatura Authenticode em `T5.8` (dependência operacional de certificado da organização). |
| **Abuso de infraestrutura na nuvem** sem autenticação organizacional (removida no MVP) | Médio | Aplicar rate limiting por IP, limite de sessões simultâneas, `RelayTicket` assinado de curta duração (60s) e idle timeout em `T2.2`–`T2.4`. |

### 6.2. Pontos em Aberto / Parâmetros Propostos para Sua Validação

Estes valores padrão configuráveis foram propostos na [spec.md §4.1](./spec.md) e adotados nas tarefas acima — confirme se deseja mantê-los ou ajustá-los antes da implementação:

| Item | Requisito | Valor Padrão Proposto |
| :--- | :---: | :--- |
| Política de senha não assistida | `RF-11` | Mínimo **10 caracteres** (máx. 128), exigindo ≥ **3 de 4 classes** (maiúscula, minúscula, dígito, símbolo). |
| Proteção contra força bruta | `RF-14` | Backoff progressivo na **3ª falha** (`2s`, `4s`, `8s`); bloqueio de **15 min (900s)** após **5 falhas consecutivas**. |
| Limites de payload no Clipboard | `RF-32` | Texto: **1 MiB**; Imagem: **5 MiB**; Arquivo via clipboard: **10 MiB**. |
| Janela de reconexão em microquedas | `RNF-15` | **30 segundos** (backoff `500ms`, `1s`, `2s`, `4s`, teto `5s`). |
| Orçamento binário portátil (CI) | `RNF-13` | Meta **≤ 25 MiB**; alerta de CI acima de **50 MiB**. |
| Provisão de certificado Authenticode e hospedagem de nuvem | `spec.md §8.2` | A definir antes da publicação da Release 1.0 (desenvolvimento e CI funcionam com TLS de teste/self-signed em `localhost`). |

---

## 7. Rastreabilidade (PRD & Spec → Tarefas)

### 7.1. Requisitos Funcionais (`RF-01` a `RF-38`)

| ID | Requisito | Prioridade | Tarefas que Cobrem |
| :--- | :--- | :---: | :--- |
| `RF-01` | Execução Portátil (Sem Instalação) | P0 | `T1.1`, `T3.2`, `T4.5`, `T4.8`, `T5.1`, `T5.6`, `T5.8` |
| `RF-02` | Modo Instalado (Serviço do Sistema) | P0 | `T3.2`, `T4.5`, `T4.8`, `T5.1`, `T5.6`, `T5.8` |
| `RF-03` | Identificação Única Persistente (`DeviceId`) | P0 | `T1.1`, `T1.5`, `T2.1`, `T2.2`, `T2.3`, `T2.7`, `T3.2`, `T4.3`, `T5.2`, `T5.6` |
| `RF-04` | Indicador de Status de Conectividade | P0 | `T1.1`, `T2.1`, `T2.3`, `T3.2`, `T5.2`, `T5.6` |
| `RF-05` | Identificação Amigável do Solicitante | P1 | `T1.1`, `T3.2`, `T5.2`, `T5.6` |
| `RF-06` | Solicitação de Conexão por ID | P0 | `T1.2`, `T2.1`, `T2.3`, `T2.7`, `T3.3`, `T5.2`, `T5.6` |
| `RF-07` | Consentimento Explícito (Aceite/Recusa) | P0 | `T1.2`, `T3.3`, `T5.3`, `T5.6` |
| `RF-08` | Permissões Granulares na Sessão Assistida | P0 | `T1.2`, `T3.3`, `T5.3`, `T5.6` |
| `RF-09` | Controle Soberano e Encerramento Imediato | P0 | `T1.2`, `T3.3`, `T5.3`, `T5.6` |
| `RF-10` | Timeout de Solicitação (120s padrão) | P1 | `T1.2`, `T3.3`, `T5.6` |
| `RF-11` | Configuração de Senha Fixa (Instalado e Portátil) | P0 | `T1.3`, `T1.5`, `T3.5`, `T5.2`, `T5.6` |
| `RF-12` | Autenticação Direta sem Intervenção Local | P0 | `T1.2`, `T3.5`, `T5.6` |
| `RF-13` | Disponibilidade Pré-Login e Tela Bloqueada | P0 | `T3.5`, `T4.5`, `T4.6`, `T4.8`, `T5.6` |
| `RF-14` | Proteção Contra Força Bruta e Revogação | P0 | `T1.3`, `T3.5`, `T5.6` |
| `RF-15` | Perfil de Permissões do Acesso Não Assistido | P1 | `T1.3`, `T3.5`, `T5.2`, `T5.6` |
| `RF-16` | Transmissão de Tela em Tempo Real | P0 | `T1.4`, `T3.6`, `T4.1`, `T4.4`, `T4.6`, `T5.4`, `T5.6` |
| `RF-17` | Controle de Mouse e Teclado Multiplataforma (ABNT2) | P0 | `T1.4`, `T3.6`, `T4.2`, `T4.3`, `T4.5`, `T4.7`, `T5.4`, `T5.6` |
| `RF-18` | Suporte a Múltiplos Monitores (Troca Individual) | P0 | `T1.4`, `T3.6`, `T4.4`, `T4.6`, `T5.4`, `T5.6` |
| `RF-19` | Modos de Escala e Visualização | P0 | `T1.4`, `T3.6`, `T4.2`, `T5.4`, `T5.6` |
| `RF-20` | Modos de Qualidade vs. Fluidez | P0 | `T1.4`, `T3.6`, `T4.1`, `T5.4`, `T5.6` |
| `RF-21` | Exibição do Cursor Remoto | P1 | `T1.4`, `T3.6`, `T4.1`, `T4.4`, `T4.6`, `T5.4`, `T5.6` |
| `RF-22` | Múltiplas Sessões Simultâneas | P1 | `T3.6`, `T5.4`, `T5.6` |
| `RF-23` | Modo Somente Visualização (View-Only) | P1 | `T1.4`, `T3.6`, `T5.4`, `T5.6` |
| `RF-24` | Envio de Atalhos Especiais do Sistema | P1 | `T1.4`, `T3.6`, `T4.5`, `T4.7`, `T5.4`, `T5.6` |
| `RF-25` | Gerenciador de Arquivos Bidirecional | P0 | `T1.4`, `T3.7`, `T4.3`, `T5.5`, `T5.6` |
| `RF-26` | Acesso ao Modo Arquivos (Integrado e Direto) | P1 | `T3.7`, `T5.2`, `T5.5`, `T5.6` |
| `RF-27` | Acompanhamento e Controle da Transferência | P0 | `T1.4`, `T3.7`, `T5.5`, `T5.6` |
| `RF-28` | Tratamento de Conflitos e Operações Básicas | P1 | `T1.4`, `T3.7`, `T4.3`, `T5.5`, `T5.6` |
| `RF-29` | Arrastar e Soltar (Drag & Drop) | P1 | `T1.4`, `T3.7`, `T5.4`, `T5.5`, `T5.6` |
| `RF-30` | Sincronização Bidirecional de Texto | P0 | `T1.4`, `T3.8`, `T4.5`, `T4.7`, `T5.6` |
| `RF-31` | Controle Rápido de Ativação do Clipboard | P0 | `T1.4`, `T3.8`, `T4.5`, `T4.7`, `T5.4`, `T5.6` |
| `RF-32` | Sincronização de Imagens/Arquivos via Clipboard | P1 | `T1.4`, `T3.8`, `T4.5`, `T4.7`, `T5.6` |
| `RF-33` | Histórico Local de Conexões Recentes e Favoritos | P1 | `T2.2`, `T3.6`, `T4.3`, `T5.2`, `T5.6` |
| `RF-34` | Barra de Ferramentas Não Intrusiva | P0 | `T5.4`, `T5.6` |
| `RF-35` | Captura de Tela Local (Screenshot) | P1 | `T3.6`, `T4.2`, `T5.4`, `T5.6` |
| `RF-36` | Modo Privacidade — Contrato de Extensibilidade (F2) | F2 | `T1.4`, `T1.7`, `T3.1`, `T5.6` |
| `RF-37` | Reinício com Reconexão — Contrato de Extensibilidade (F2) | F2 | `T1.2`, `T1.7`, `T3.1`, `T5.6` |
| `RF-38` | Elevação de Privilégios como Modo Padrão (Admin/UAC/Root) | P0 | `T1.2`, `T1.5`, `T3.4`, `T4.5`, `T4.8`, `T5.1`, `T5.3`, `T5.4`, `T5.6` |

### 7.2. Requisitos Não Funcionais (`RNF-01` a `RNF-20`) e Regras de Negócio (`RN-01` a `RN-07`)

| ID | Descrição Curta | Tarefas que Cobrem |
| :--- | :--- | :--- |
| `RNF-01` | Início do executável portátil ≤ 5s | `T5.1`, `T5.7` |
| `RNF-02` | Primeiro quadro da sessão ≤ 3s | `T2.5`, `T5.7` |
| `RNF-03` | Fluidez interativa / baixa latência | `T2.6`, `T4.1`, `T5.7` |
| `RNF-04` | Impacto reduzido de CPU/RAM na máquina assistida | `T4.1`, `T5.7` |
| `RNF-05` | Transferência de arquivos sem travar controle (QoS) | `T2.6`, `T2.7`, `T3.7`, `T5.7` |
| `RNF-06` | Criptografia ponta a ponta (Noise E2EE) | `T1.6`, `T2.5`, `T2.7`, `T5.6` |
| `RNF-07` | Isolamento zero-knowledge da nuvem (Relay opaco) | `T1.6`, `T2.1`, `T2.2`, `T2.4`, `T2.5`, `T2.7` |
| `RNF-08` | Proteção de credenciais locais (Argon2id + Keyring) | `T1.5`, `T3.5`, `T4.3`, `T5.6` |
| `RNF-09` | *Removido do escopo v1.0 (decisão de produto)* | N/A |
| `RNF-10` | Sem acesso silencioso indevido em sessões assistidas | `T3.3`, `T5.3`, `T5.6` |
| `RNF-11` | Paridade funcional Windows e Linux (e compatibilidade macOS) | `T0.3`, `T4.4`–`T4.9`, `T5.6`, `T5.8` |
| `RNF-12` | Orientação guiada de permissões do SO em `pt-BR` | `T3.8`, `T4.4`, `T4.9`, `T5.2` |
| `RNF-13` | Tamanho enxuto do artefato portátil | `T0.1`, `T0.3`, `T4.1`, `T5.7`, `T5.8` |
| `RNF-14` | Travessia transparente de NAT/firewalls (QUIC + TCP/TLS 443) | `T2.2`–`T2.5`, `T2.7`, `T5.6` |
| `RNF-15` | Recuperação automática de microquedas | `T2.6`, `T2.7`, `T5.6` |
| `RNF-16` | Fail-safe de periféricos/teclas presas | `T1.4`, `T3.6`, `T4.5`, `T4.7`, `T5.6` |
| `RNF-17` | Simplicidade da Tela Inicial Unificada | `T5.2` |
| `RNF-18` | Interface completa em `pt-BR` preparada para i18n | `T5.1`, `T5.2` |
| `RNF-19` | Logs rotacionados sem vazamento de segredos | `T0.2`, `T5.6` |
| `RNF-20` | Compatibilidade de versão de protocolo e atualização | `T1.7`, `T2.1`, `T2.3`, `T2.7`, `T5.1`, `T5.8` |
| `RN-01` | Prioridade absoluta do encerramento local | `T1.2`, `T3.3`, `T5.3`, `T5.6` |
| `RN-02` | Independência do modo portátil (sem serviço silencioso) | `T1.1`, `T3.2`, `T5.6` |
| `RN-03` | Acesso não assistido desabilitado por padrão | `T1.3`, `T3.5`, `T5.6` |
| `RN-04` | Revogação de permissões em tempo real | `T1.2`, `T3.3`, `T3.7`, `T5.3`, `T5.6` |
| `RN-05` | Prevalência da política de segurança (sem auto-escalada) | `T1.2`, `T1.3`, `T3.5`, `T5.6` |
| `RN-06` | Timeout de inatividade configurável (desativado por padrão) | `T1.3`, `T3.5`, `T5.6` |
| `RN-07` | Acesso elevado padrão e fallback transparente | `T1.2`, `T3.4`, `T5.3`, `T5.4`, `T5.6` |
| `ADR-01` | Sinalização unificada QUIC + fallback TCP/TLS 443 e Relay opaco | `T1.6`, `T2.3`, `T2.4`, `T2.5`, `T2.7` |
| `ADR-02` | Elevação padrão e handover IPC sem perda de sessão | `T3.4`, `T4.5`, `T4.8`, `T5.3`, `T5.4` |
| `ADR-03` | Priorização de fluxos QoS em 5 níveis | `T2.6`, `T2.7` |

---

## Notas de implementação

### Fase 0
- **Dependências não utilizadas (Cargo 1.100):** o Cargo 1.100 habilita `cargo::unused_dependencies` e `cargo::unused_workspace_dependencies` por padrão. Para manter build e `clippy` com zero warnings, as dependências internas entre crates e `[workspace.dependencies]` estão sendo declaradas incrementalmente à medida que cada crate passa a utilizá-las, preservando a *Dependency Rule* em tempo de compilação.
- **`rustfmt.toml`:** `imports_granularity = "Crate"` foi configurado conforme `AGENTS.md §5`; no canal `stable` o `rustfmt` emite aviso não-bloqueante informando que a opção requer `nightly`, mas mantém exit code 0.
- **Orçamento de binário no CI (`T0.3`):** `.github/workflows/ci.yml` aplica a meta de **≤ 25 MiB** e alerta acima de **50 MiB** conforme `AGENTS.md §4` (que prevalece sobre os valores anteriores de 15/20 MiB em `plan.md`/`spec.md`).
- **Auditoria local (`T0.3`):** `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`) e `cargo audit` (0 vulnerabilidades) validados localmente; `license = "LicenseRef-Proprietary"` foi definido no workspace e `allow-wildcard-paths = true` + `unused-allowed-license = "allow"` em `deny.toml`.
