# Especificação Técnica e Arquitetural (`spec.md`) — C-Connect

| Atributo | Detalhe |
| :--- | :--- |
| **Produto** | **C-Connect** *(nome de trabalho)* |
| **Documento de Origem** | [prd.md](./prd.md) (v1.2) |
| **Versão da Especificação** | 1.1 |
| **Data** | 08/12/2026 |
| **Linguagem / Ecossistema** | **100% Rust** (Aplicação Local Desktop + Serviços em Nuvem em Monorepo Cargo Workspace) |
| **Arquitetura Base** | **Clean Architecture (Hexagonal / Ports & Adapters)** + **Clean Code** |
| **Plataformas Alvo (Local)** | Windows (x64/ARM64) e Linux (x64/ARM64 — X11 e Wayland) com suporte total e testado desde o início; macOS (Apple Silicon/x64) com compatibilidade arquitetural |
| **Política de Qualidade** | Mínimo de **2 testes automatizados por recurso/funcionalidade** (obrigatório em CI) |
| **Status** | Especificação Pronta para Implementação |

---

## 1. Visão Geral Técnica e Objetivos

Esta especificação traduz integralmente os requisitos funcionais (`RF-01` a `RF-38`), requisitos não funcionais (`RNF-01` a `RNF-20`, com `RNF-09` removido do escopo v1.0) e regras de negócio (`RN-01` a `RN-07`) do [prd.md](./prd.md) em uma arquitetura técnica coesa em **Rust**.

### 1.1. Diretrizes Arquiteturais Centrais
1. **Monorepo 100% Rust:** cliente desktop (portátil e serviço) e servidores em nuvem (sinalização e relay) compartilham exatamente o mesmo domínio base, protocolo binário versionado e camada criptográfica, eliminando divergências entre pontas.
2. **Clean Architecture Imposta pelo Compilador:** a *Dependency Rule* é garantida fisicamente pela divisão em *crates* do Cargo Workspace — camadas internas (`cc-domain`, `cc-client-app`, `cc-cloud-app`) **não possuem** dependências de frameworks de UI, sockets, banco de dados ou APIs de sistema operacional.
3. **Execução Local Única com 3 Papéis de Processo:** a aplicação desktop é distribuída em um executável compacto único (`cc-desktop`) capaz de operar como:
   * **Modo Portátil (Ad-Hoc):** executa sem instalação e sem exigir privilégios prévios (`RF-01`), mas solicita **elevação administrativa como modo padrão de conexão** (`RF-38`).
   * **Modo Serviço do Sistema (Instalado):** daemon/serviço nativo com inicialização no boot, acesso pré-login (`RF-02`, `RF-13`) e contexto elevado permanente (`RF-38`).
   * **Modo Helper Elevado / Sessão Gráfica:** processo auxiliar efêmero ou vinculado à sessão de console ativa para captura de tela, injeção de entrada e interação com telas protegidas (ex.: UAC / Winlogon).
4. **Criptografia Ponta a Ponta Real (Zero-Knowledge Cloud):** os serviços em nuvem jamais têm acesso às chaves de sessão nem ao conteúdo trafegado (`RNF-06`, `RNF-07`).
5. **Testabilidade por Design:** toda integração externa (rede, captura de tela, injeção de mouse/teclado, elevação de SO, sistema de arquivos, clipboard, keyring, relógio) é abstraída atrás de *traits* (*Ports*), permitindo testes determinísticos e rápidos em qualquer máquina, com **no mínimo 2 testes por recurso/funcionalidade**.

---

## 2. Clean Architecture e Estrutura do Monorepo (Cargo Workspace)

### 2.1. Diagrama de Camadas (Regra de Dependência)

```mermaid
flowchart TB
    subgraph Entrypoints["Camada 4 — Apresentação e Binários (Frameworks & Drivers)"]
        DesktopBin["apps/cc-desktop<br/>(GUI Iced + CLI/Service Entrypoint)"]
        SignalBin["apps/cc-signal-server<br/>(Binário Descoberta/Sinalização)"]
        RelayBin["apps/cc-relay-server<br/>(Binário Retransmissão Opaca)"]
    end

    subgraph Adapters["Camada 3 — Adaptadores e Infraestrutura"]
        Platform["cc-platform<br/>(Win32 / macOS / Linux FFI, UAC, Service, Clipboard, FS, Keyring)"]
        Media["cc-media<br/>(Captura, Dirty Rects, Codecs Vídeo, Qualidade Adaptativa)"]
        Transport["cc-transport<br/>(QUIC P2P, ICE/STUN, Fallback TCP/TLS, QoS Streams)"]
        CloudInfra["cc-cloud-infra<br/>(QUIC+TLS, Identity Store redb, Presence In-Memory, Rate Limit, Tracing)"]
    end

    subgraph Application["Camada 2 — Casos de Uso e Ports (Traits)"]
        ClientApp["cc-client-app<br/>(Use Cases Cliente + Ports de SO/Mídia/Transporte)"]
        CloudApp["cc-cloud-app<br/>(Use Cases Nuvem + Ports de Identidade/Presença/Relay)"]
    end

    subgraph Core["Camada 1 — Núcleo Compartilhado (Zero I/O)"]
        Domain["cc-domain<br/>(Entidades, Value Objects, Regras RN-01..RN-07, FSM)"]
        Protocol["cc-protocol<br/>(Mensagens Versionadas, Framing, Codec Binário)"]
        Crypto["cc-crypto<br/>(Noise E2EE, Ed25519, Argon2id, Zeroize)"]
    end

    DesktopBin --> ClientApp
    DesktopBin --> Platform
    DesktopBin --> Media
    DesktopBin --> Transport

    SignalBin --> CloudApp
    SignalBin --> CloudInfra
    RelayBin --> CloudApp
    RelayBin --> CloudInfra

    Platform --> ClientApp
    Media --> ClientApp
    Transport --> ClientApp
    Transport --> Protocol
    Transport --> Crypto

    CloudInfra --> CloudApp
    CloudInfra --> Protocol
    CloudInfra --> Crypto

    ClientApp --> Domain
    ClientApp --> Protocol
    ClientApp --> Crypto

    CloudApp --> Domain
    CloudApp --> Protocol
    CloudApp --> Crypto

    Protocol --> Domain
```

> **Invariante Arquitetural:** As setas apontam **sempre para dentro**. `cc-domain` não importa `tokio`, `iced`, `quinn`, `windows`, `objc2` nem qualquer crate de I/O. Qualquer violação dessa regra falha na compilação do Cargo.

### 2.2. Layout de Diretórios do Workspace

```text
c-connect/
├── Cargo.toml                         # Workspace manifest, dependências centralizadas e lints globais
├── Cargo.lock
├── prd.md                             # Requisitos de produto (v1.1)
├── spec.md                            # Esta especificação técnica
├── crates/
│   ├── cc-domain/                     # [Camada 1] Entidades, Value Objects, Regras RN-01..RN-07, FSM
│   │   └── src/
│   │       ├── device.rs              # DeviceId, DeviceIdentity, ExecutionMode, ConnectivityStatus
│   │       ├── session.rs             # SessionId, SessionState (FSM), SessionRole, ElevationState
│   │       ├── permissions.rs         # PermissionSet, PermissionUpdate, regras RN-01/RN-04/RN-05/RN-07
│   │       ├── unattended.rs          # PasswordPolicy, BruteForceGuard, UnattendedPolicy (RN-03/RN-06)
│   │       ├── media.rs               # MonitorInfo, ScaleMode, QualityProfile, CursorShape
│   │       ├── input.rs               # InputEvent, KeyCode canônico, Modifiers, FailSafeTracker
│   │       ├── transfer.rs            # FileEntry, TransferTask, ConflictStrategy, TransferState
│   │       ├── clipboard.rs           # ClipboardPayload, ClipboardPolicy, tamanho máximo seguro
│   │       └── error.rs               # DomainError tipado
│   ├── cc-crypto/                     # [Camada 1] E2EE (Noise), Ed25519, Argon2id, SecretString/Zeroize
│   ├── cc-protocol/                   # [Camada 1] Wire protocol versionado, framing, streams QoS
│   ├── cc-client-app/                 # [Camada 2] Casos de uso locais + Traits (Ports) + Test Doubles
│   │   └── src/
│   │       ├── ports/                 # Traits: ScreenPort, InputPort, ElevationPort, FilePort, ...
│   │       └── use_cases/             # StartPortable, InstallService, RequestSession, AcceptSession,
│   │                                  # ElevateSession, AuthenticateUnattended, StreamDesktop,
│   │                                  # TransferFiles, SyncClipboard, ManageFavorites, ...
│   ├── cc-cloud-app/                  # [Camada 2] Casos de uso da nuvem + Traits (Ports)
│   │   └── src/
│   │       ├── ports/                 # DeviceIdentityStorePort, PresenceRegistryPort, RelayTicketPort, ClockPort
│   │       └── use_cases/             # RegisterDevice, Heartbeat, ResolvePeer, MediateHandshake,
│   │                                  # IssueRelayTicket, ForwardOpaqueFrame
│   ├── cc-transport/                  # [Camada 3] QUIC P2P (quinn), ICE-lite/STUN, Fallback TCP/TLS, QoS
│   ├── cc-media/                      # [Camada 3] Codec software 100% Rust (dirty rects/tiles), escala/screenshot
│   ├── cc-platform/                   # [Camada 3] Adaptadores OS (isolamento total de unsafe/FFI)
│   │   └── src/
│   │       ├── windows/               # DXGI/GDI, SendInput, WinService, UAC/Elevated Helper, Keyring
│   │       ├── linux/                 # X11/Wayland(PipeWire), XTest/uinput, systemd, Polkit, SecretService
│   │       ├── macos/                 # Adaptadores macOS (compatibilidade arquitetural)
│   │       └── common/                # FileSystem sandbox/path guards, clipboard wrapper, logs rotacionados
│   └── cc-cloud-infra/                # [Camada 3] QUIC+TLS, Identity Store (redb), Presence In-Memory, RateLimiter, Metrics
├── apps/
│   ├── cc-desktop/                    # [Camada 4] Binário único desktop (GUI Iced + Service + Helper)
│   ├── cc-signal-server/              # [Camada 4] Servidor de descoberta, endereçamento e sinalização
│   └── cc-relay-server/               # [Camada 4] Servidor de retransmissão opaca de baixa latência
└── tests/                             # Testes de integração ponta a ponta (local + nuvem efêmera)
```

---

## 3. Decisões Arquiteturais (ADRs) e Stack Rust

### 3.1. Seleção de Crates e Justificativas

| Domínio Técnico | Crate / Tecnologia | Justificativa Alinhada ao PRD |
| :--- | :--- | :--- |
| **Runtime Assíncrono** | `tokio` | Padrão consolidado em Rust para alta concorrência na nuvem e I/O não bloqueante no cliente. |
| **Transporte P2P / Multiplexação** | `quinn` (QUIC sobre UDP) + fallback `tokio-rustls` (TCP/TLS 443) | QUIC elimina *head-of-line blocking* entre streams (vital para `RNF-05`), suporta migração de conexão (`RNF-15`) e reduz latência (`RNF-02`). O fallback TCP/TLS na porta 443 garante travessia em redes corporativas que bloqueiam UDP (`RNF-14`). |
| **Criptografia Ponta a Ponta** | `snow` (Noise Protocol `XX`/`IK`), `ed25519-dalek`, `argon2`, `zeroize` | Estabelece canal E2EE autenticado por chave pública do dispositivo (`RNF-06`, `RNF-07`), hash seguro de senha não assistida com Argon2id (`RNF-08`) e limpeza de segredos da RAM. |
| **Serialização de Protocolo** | `serde` + `postcard` (com prefixo de versão e tamanho) | Extremamente compacto, determinístico, zero-overhead e ideal para pacotes de controle, input e sinalização de baixa latência. |
| **Interface Gráfica Desktop** | `iced` (100% Rust, licença MIT, renderização `wgpu` + fallback software `tiny-skia`) | **Sem navegador embarcado** (atende `RNF-04` e `RNF-13`), licença permissiva para uso proprietário interno, arquitetura funcional (Elm/MVU) perfeitamente aderente à Clean Architecture e excelente portabilidade Win/macOS/Linux. |
| **Codecs de Vídeo (Mídia)** | Interface `VideoCodecPort` em `cc-media` com codec software leve **100% Rust** baseado em *dirty rects* / tiles (`64x64`), usando `lz4_flex` (lossless ultrarrápido para *Melhor Qualidade*/texto) e `jpeg-encoder` + `zune-jpeg` (lossy adaptativo para *Balanceado*/*Melhor Velocidade*), mais `png` puro Rust para screenshots (`RF-35`) e clipboard (`RF-32`) | Zero dependências C/C++, cross-compilação trivial, executável portátil enxuto (`RNF-13`), baixa latência interativa (`RNF-03`) e adaptação dinâmica de qualidade/FPS (`RF-20`), preservando a trait `VideoCodecPort` extensível para codecs/aceleração de hardware futuros. |
| **Persistência na Nuvem** | `redb` (embedded ACID KV store **100% Rust**) | Persiste duravelmente o vínculo `DeviceId -> PublicKey` no `cc-signal-server` (`RF-03`, `RF-33`) sem dependências C externas, compatível com binários estáticos Linux (`musl`). |
| **Credenciais Locais** | `keyring` (Windows Credential Manager, macOS Keychain, Linux Secret Service) | Atende integralmente ao `RNF-08` sem armazenar senhas em texto puro em disco. |
| **Erros** | `thiserror` (bibliotecas) e `anyhow` (apenas `apps/*`) | Erros fortemente tipados nas camadas de domínio/aplicação e contexto ergonômico nos binários. |
| **Observabilidade e Logs** | `tracing` + `tracing-subscriber` + `tracing-appender` (rotação diária/tamanho) | Logs estruturados rotacionados (`RNF-19`) com wrapper `Redacted<T>` impedindo vazamento de senhas ou clipboard. |
| **CLI / Modos de Execução** | `clap` | Alternância limpa entre `--portable`, `--service`, `--elevated-helper`, `--install`, `--uninstall`. |

### 3.2. ADRs Críticos

#### ADR-01 — Sinalização Unificada (QUIC + Fallback TCP/TLS 443), Travessia de NAT e Relay Opaco (`RNF-14`)
1. O canal Cliente ↔ `cc-signal-server` conecta-se preferencialmente via **QUIC (UDP)**, unificando sinalização e observação *STUN-like* do endpoint público UDP do cliente em uma única conexão; em redes que bloqueiam UDP, realiza **fallback automático para TCP/TLS na porta 443** (sinalizando indisponibilidade de UDP para preferir o relay TCP/TLS).
2. Ao iniciar uma sessão, o `cc-signal-server` informa às duas pontas seus endpoints públicos observados (quando em QUIC/UDP) e um **Relay Ticket** assinado (Ed25519) com validade curta (ex.: 60s).
3. As pontas executam tentativa paralela (*Happy Eyeballs*):
   * **Caminho 1 (Preferencial, quando ambos possuem endpoint UDP):** *UDP hole punching* + QUIC direto ponta a ponta.
   * **Caminho 2 (Fallback Transparente — após 800 ms sem resposta direta, ou imediato quando sinalização caiu para TCP/TLS):** conexão ao `cc-relay-server` (QUIC UDP ou TCP/TLS 443) apresentando o *Relay Ticket*.
4. **Opacidade Absoluta:** mesmo no Caminho 2, o handshake **Noise E2EE** ocorre diretamente entre Técnico e Assistido dentro do túnel do relay; o relay apenas encaminha frames criptografados entre dois sockets pareados pelo `SessionId`.

#### ADR-02 — Elevação de Privilégios como Modo Padrão (`RF-38` — P0)
Para garantir que o Técnico consiga instalar softwares/serviços, alterar configurações do SO, acessar pastas protegidas e interagir com prompts UAC/administrativos **já no MVP**:
* **Modo Instalado (`RF-02`, `RF-13`):**
  * O serviço roda com privilégios elevados (`LocalSystem` no Windows; `LaunchDaemon` root no macOS; serviço `systemd` root no Linux).
  * O serviço gerencia um *broker* persistente conectado à nuvem e lança/supervisiona um processo agente na sessão gráfica ativa (incluindo *Winlogon*/tela de bloqueio e desktop seguro do UAC no Windows via `WTSGetActiveConsoleSessionId` + `DuplicateTokenEx` + `CreateProcessAsUser`).
* **Modo Portátil Ad-Hoc (`RF-01`, `RF-38`):**
  * O binário inicia normalmente sem exigir privilégios administrativos (garantindo que qualquer usuário final consiga abri-lo e exibir seu `DeviceId`).
  * Na janela de aceite de conexão, a opção padrão destacada é **"Aceitar com Acesso Completo (Administrador)"** (com opção secundária explícita **"Aceitar em Modo Padrão (Sem Privilégios)"**).
  * **Fluxo de Elevação Sem Perda de Sessão (Handover):**
    1. O processo portátil cria um **token de handover efêmero** (32 bytes aleatórios) em memória/IPC local autenticado (Named Pipe no Windows / Unix Domain Socket com verificação de UID/peercred no macOS/Linux) vinculado ao `SessionId` em andamento.
    2. Aciona a elevação:
       * *Via usuário local administrador:* solicita elevação nativa (`ShellExecuteEx` com verbo `"runas"` no Windows; prompt de autorização no macOS; `pkexec` no Linux).
       * *Via credenciais do Técnico (quando o usuário assistido é conta padrão sem admin):* o Técnico envia credenciais administrativas pelo canal já criptografado E2EE (`RF-38`), usadas exclusivamente em memória (`zeroize` imediato após uso) para iniciar o processo elevado (`CreateProcessWithLogonW` / mecanismo equivalente do SO) sem gravá-las em disco.
    3. O processo elevado (`--elevated-helper --handover-ipc <id>`) assume a captura de tela, injeção de input, operações de arquivo e retoma a mesma sessão sem exigir novo ID ou novo aceite.
    4. Se o usuário cancelar o prompt de elevação ou não houver credenciais administrativas disponíveis, a sessão entra em **Fallback Explícito (`ElevationState::StandardFallback`)** conforme `RN-07`, exibindo um badge persistente no controlador (*"Sessão sem privilégios administrativos — [Solicitar Elevação]"*).

#### ADR-03 — Priorização de Fluxos (QoS) no Transporte (`RNF-05`)
Sobre a conexão multiplexada (QUIC streams ou mux interno sobre TCP/TLS), cada categoria de tráfego utiliza um canal lógico dedicado com agendamento por prioridade:
1. **Prioridade 0 (Crítica — Confiável, Ordenado):** Controle de sessão, revogação de permissões (`RN-04`), encerramento emergencial (`RN-01`), heartbeat, handover de elevação (`RF-38`).
2. **Prioridade 1 (Interativa — Confiável, Baixa Latência):** Eventos de mouse, teclado, atalhos especiais (`RF-17`, `RF-24`) e posição/forma do cursor (`RF-21`).
3. **Prioridade 2 (Tempo Real — Parcialmente Descartável sob Congestionamento):** Quadros de vídeo (`RF-16`, `RF-20`); em caso de congestão, quadros antigos intermediários são descartados em favor do próximo *keyframe/delta* recente, priorizando latência sobre FPS fixo (`RNF-03`).
4. **Prioridade 3 (Média — Confiável):** Sincronização de clipboard (`RF-30`..`RF-32`).
5. **Prioridade 4 (Fundo — Confiável com Backpressure):** Transferência de arquivos em chunks (64 KiB) com limite de janela adaptativo para jamais saturar ou congelar os canais 0–2 (`RNF-05`).

---

## 4. Especificação de Domínio, Máquinas de Estado e Protocolo

### 4.1. Entidades e Value Objects (`cc-domain`)

* `DeviceId`: número único de 9 dígitos (ex.: `123456789`, formatado na UI como `123 456 789`), **sempre persistente (nunca efêmero — inclusive no modo portátil)**, gerado no primeiro registro, armazenado localmente com o par de chaves **Ed25519** e persistido permanentemente na nuvem (`DeviceId -> PublicKey`) para impedir falsificação de ID e viabilizar o histórico de conexões (`RF-03`, `RF-33`).
* `SessionId`: UUID v7/aleatório de 128 bits único por tentativa de conexão.
* `ExecutionMode`: `Portable | InstalledService | ElevatedHelper`.
* `ElevationState`: `ElevatedNative | ElevatedOnDemand | Elevating | StandardFallback`.
* `PermissionSet`: estrutura imutável com flags explícitas `{ allow_input: bool, allow_clipboard: bool, allow_file_transfer: bool, view_only: bool }`, com validação das regras `RN-04` e `RN-05`.
* `UnattendedPolicy`: `{ enabled: bool (default: false — RN-03), password_hash: Option<Argon2Hash>, permissions: PermissionSet, inactivity_timeout_secs: Option<u64> (default: None — RN-06) }`, habilitável tanto no modo instalado quanto no modo portátil (quando explicitamente configurado pelo usuário).
* `BruteForceGuard`: máquina determinística que contabiliza falhas consecutivas de senha por origem/dispositivo, aplicando atraso exponencial e bloqueio temporário (`RF-14`).
* `TransferTask`: estado de transferência de arquivo/diretório (`Queued | Running | Completed | Cancelled | Failed`), contagem de bytes, taxa estimada e `ConflictStrategy` (`Overwrite | Skip | Rename | Ask`).
* `FailSafeInputTracker`: rastreia teclas e botões de mouse atualmente pressionados pelo controlador remoto para sintetizar eventos de soltura (`KeyUp`/`MouseUp`) automaticamente em caso de desconexão abrupta (`RNF-16`).

#### Parâmetros Padrão Propostos (Configuráveis — Sujeitos à Validação Final)

| Parâmetro | Requisito | Valor Padrão Proposto |
| :--- | :---: | :--- |
| **Política de Senha Não Assistida** | `RF-11` | Mínimo **10 caracteres** (máx. 128), exigindo ao menos **3 de 4 classes** (maiúscula, minúscula, dígito, símbolo). |
| **Proteção Contra Força Bruta** | `RF-14` | Backoff progressivo a partir da **3ª falha** (`2s`, `4s`, `8s`) e **bloqueio de 15 min (900s)** após **5 falhas consecutivas** por origem; reset após sucesso ou fim do cooldown. |
| **Timeout de Solicitação Assistida** | `RF-10` | **120 segundos** (configurável). |
| **Limites de Payload no Clipboard** | `RF-32` | Texto: **1 MiB**; Imagem (PNG/WebP): **5 MiB**; Arquivo via clipboard: **10 MiB** (acima disso, aviso não bloqueante). |
| **Janela de Reconexão (Microquedas)** | `RNF-15` | **30 segundos** com backoff exponencial (`500ms`, `1s`, `2s`, `4s`, teto `5s`). |
| **Orçamento Binário Portátil (CI)** | `RNF-13` | Meta **≤ 15 MiB**; alerta de CI acima de **20 MiB** (build `release` com LTO + strip). |

### 4.2. Máquina de Estados da Sessão (`SessionState`)

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Locating : RequestConnection(DeviceId)
    Locating --> Failed : DeviceOffline
    Locating --> PendingApproval : AssistedMode
    Locating --> AuthenticatingUnattended : UnattendedMode

    PendingApproval --> Rejected : UserDeclined
    PendingApproval --> TimedOut : TimeoutExpired (120s padrão)
    PendingApproval --> Elevating : UserAcceptedElevated (Padrão RF-38)
    PendingApproval --> ActiveStandard : UserAcceptedStandard

    AuthenticatingUnattended --> RateLimited : TooManyFailures (RF-14)
    AuthenticatingUnattended --> ActiveElevated : PasswordValid (Serviço/Contexto Elevado)
    AuthenticatingUnattended --> ActiveStandard : PasswordValid (Modo Portátil Padrão)
    AuthenticatingUnattended --> Rejected : InvalidPassword

    Elevating --> ActiveElevated : ElevationHandoverSuccess
    Elevating --> ActiveStandard : ElevationCancelledOrUnavailable (RN-07)

    ActiveStandard --> Elevating : RequestElevationOnDemand (RF-38)
    ActiveStandard --> Reconnecting : NetworkDrop (RNF-15)
    ActiveElevated --> Reconnecting : NetworkDrop (RNF-15)

    Reconnecting --> ActiveElevated : ReconnectedElevated
    Reconnecting --> ActiveStandard : ReconnectedStandard
    Reconnecting --> Terminated : ReconnectWindowExpired

    ActiveStandard --> Terminated : LocalTerminate (RN-01) / RemoteClose
    ActiveElevated --> Terminated : LocalTerminate (RN-01) / RemoteClose

    Terminated --> FailSafeCleanup : ReleaseHeldKeysAndState (RNF-16)
    FailSafeCleanup --> [*]
```

### 4.3. Contratos de Mensagens (`cc-protocol`)

Todas as mensagens trafegam com cabeçalho `[protocol_version: u16][channel: u8][payload_len: u32][payload_bytes]` validado contra limites máximos de tamanho (*bounded decoding*, prevenindo ataques de OOM).

| Grupo | Mensagens Principais | Destino |
| :--- | :--- | :--- |
| **Sinalização (`SignalMsg`)** | `RegisterDevice`, `RegisterAck(DeviceId)`, `Heartbeat`, `LookupPeer`, `SessionOffer`, `IceCandidates`, `RelayTicketIssued`, `ProtocolVersionMismatch` (`RNF-20`) | Cliente ↔ `cc-signal-server` |
| **Controle de Sessão (`ControlMsg`)** | `AccessRequest(RequesterName, RequestedMode, RequestedElevation)`, `AccessResponse(Accepted/Declined, PermissionSet)`, `UnattendedAuthChallenge`, `UnattendedAuthResponse`, `PermissionsUpdated` (`RN-04`), `ElevationRequest`, `ElevationCredentials`, `ElevationStatus`, `TerminateSession(Reason)` (`RN-01`), `Ping/Pong` | Técnico ↔ Assistido (E2EE) |
| **Mídia (`MediaMsg`)** | `MonitorList`, `SelectMonitor`, `SetQualityProfile` (`RF-20`), `VideoFrame(keyframe, codec, dirty_rects, bytes)`, `CursorUpdate` (`RF-21`) | Assistido ↔ Técnico (E2EE) |
| **Entrada (`InputMsg`)** | `MouseMove`, `MouseButton`, `MouseWheel`, `KeyEvent(canonical_scancode, state, modifiers)`, `SpecialShortcut(CtrlAltDel/AltTab/Meta)` (`RF-24`) | Técnico → Assistido (E2EE) |
| **Arquivos (`FileMsg`)** | `ListDir`, `DirListing`, `StartTransfer(id, direction, metadata)`, `FileChunk(id, offset, data, crc32)`, `TransferAck`, `CancelTransfer(id)`, `ConflictPrompt/Resolution`, `CreateDir`, `RenameItem`, `DeleteItem` | Bidirecional (E2EE) |
| **Clipboard (`ClipboardMsg`)** | `ClipboardToggle(enabled)`, `ClipboardText(utf8)`, `ClipboardImage(png/webp, size_limit)`, `ClipboardFileRef` | Bidirecional (E2EE) |

### 4.4. Preparação de Extensibilidade para Fase 2 (`RF-36` e `RF-37`)
Sem implementar as funcionalidades de Fase 2 no MVP, `cc-protocol` e `cc-client-app` já reservam:
* Enum de capacidades negociadas no handshake (`Capabilities { privacy_screen: bool, remote_reboot: bool }`, retornando `false` no MVP).
* Trait `AdvancedControlPort` opcional (implementação *no-op* / `UnsupportedInMvp` na Release 1.0) para evitar refatorações estruturais ao adicionar **Modo Privacidade (`RF-36`)** e **Reinicialização com Reconexão (`RF-37`)** na Fase 2.

---

## 5. Especificação da Aplicação Local (`cc-desktop`) e Serviços em Nuvem

### 5.1. Ports (Traits) da Aplicação Local (`cc-client-app::ports`)

| Port (Trait) | Responsabilidade |
| :--- | :--- |
| `ScreenCapturePort` | Listar monitores (`RF-18`), capturar quadros e regiões alteradas, capturar forma/posição do cursor (`RF-21`), verificar permissões do SO (`RNF-12`). |
| `VideoCodecPort` | Codificar/decodificar frames respeitando o `QualityProfile` ativo (`RF-20`). |
| `InputInjectorPort` | Injetar eventos de mouse, teclado (com tradução cross-OS/ABNT2 `RF-17`) e atalhos especiais (`RF-24`); garantir liberação de teclas no fail-safe (`RNF-16`). |
| `PrivilegePort` | Consultar nível de privilégio atual, acionar elevação local/por credenciais, gerenciar IPC de handover (`RF-38`), instalar/desinstalar serviço do SO (`RF-02`). |
| `FileSystemPort` | Listar diretórios, ler/escrever streams em chunks, criar/renomear/remover itens com validação de acesso e tratamento de conflitos (`RF-25`..`RF-28`). |
| `ClipboardPort` | Observar alterações locais e aplicar conteúdo recebido (texto/imagem/arquivo dentro do limite seguro) evitando loops de eco (`RF-30`..`RF-32`). |
| `CredentialStorePort` | Persistir e recuperar hash de senha não assistida, identidade Ed25519 do dispositivo e senhas memorizadas via Keyring do SO (`RNF-08`). |
| `LocalStoragePort` | Persistir favoritos, histórico recente de IDs/apelidos (`RF-33`), nome de exibição (`RF-05`) e preferências locais. |
| `TransportPort` / `SignalingPort` | Comunicação com `cc-signal-server`, estabelecimento P2P/Relay (`RNF-14`), envio priorizado nos canais QoS (`RNF-05`) e reconexão em microquedas (`RNF-15`). |
| `ClockPort` | Abstração de tempo monotônico/UTC para testes determinísticos de timeouts (`RF-10`, `RF-14`, `RNF-15`, `RN-06`). |

### 5.2. Camada de Apresentação (`apps/cc-desktop`)
Organizada estritamente no padrão **MVU (Model–View–Update)** do `iced`:
* **Tela Inicial Unificada (`RNF-17`):** dividida em dois painéis claros — *"Receber Suporte (Este Dispositivo)"* (ID grande com botão copiar, status de nuvem, status de serviço/acesso não assistido, guia de permissões do SO se pendente) e *"Prestar Suporte (Conectar a Outro Dispositivo)"* (campo ID, opção conectar tela ou apenas arquivos `RF-26`, lista de favoritos e recentes `RF-33`).
* **Modal de Aceite Ad-Hoc (`RF-07`, `RF-08`, `RF-38`):** destaque para o nome/ID do solicitante, ação primária **"Aceitar com Acesso Completo (Administrador)"**, ação secundária **"Aceitar em Modo Padrão"**, checkboxes de permissões granulares e botão **"Recusar"**.
* **Indicador Persistente na Máquina Assistida (`RF-09`, `RNF-10`):** janela flutuante compacta (*always-on-top*) exibindo *"Sessão Remota Ativa — [Nome do Técnico]"*, toggles rápidos de permissão (`RN-04`) e botão vermelho de 1 clique **"Encerrar Sessão"** (`RN-01`).
* **Janela do Controlador (`RF-18`..`RF-24`, `RF-34`, `RF-35`):** suporte a múltiplas abas/janelas simultâneas, barra superior retrátil não intrusiva (seletor de monitor, escala, qualidade, view-only, clipboard, arquivos, atalhos especiais, screenshot, badge de status de elevação com botão *Solicitar Elevação* quando em fallback, encerrar).
* **Gerenciador de Arquivos (`RF-25`..`RF-29`):** painel duplo Local ↔ Remoto, fila de transferências com progresso/velocidade/cancelamento e modal de resolução de conflitos.

### 5.3. Serviços em Nuvem (`cc-signal-server` e `cc-relay-server`)
* **`cc-signal-server`:**
  * Aceita conexões de clientes via **QUIC (UDP)** (unificando sinalização + observação de endpoint público UDP) com **fallback automático TCP/TLS na porta 443** (`ADR-01`).
  * Persiste duravelmente em disco (`DeviceIdentityStorePort` sobre `redb`) o vínculo permanente `DeviceId -> PublicKey Ed25519`, garantindo que o ID nunca seja efêmero nem sequestrado mesmo após expiração de TTL ou reinício do servidor (`RF-03`, `RF-33`).
  * Mantém registro de presença online em memória (`PresenceRegistryPort`: endereço observado, versão do protocolo, timestamp de heartbeat, canal de notificação ativa) com expiração por TTL.
  * Valida assinatura Ed25519 na posse do `DeviceId` (impede hijacking) e verifica compatibilidade mínima de protocolo (`RNF-20`), respondendo com erro tipado se cliente estiver obsoleto.
  * Emite `RelayTicket` assinado contendo `{ session_id, expires_at, max_bandwidth_hint, relay_node_addr }` para uso no `cc-relay-server`.
* **`cc-relay-server`:**
  * Totalmente *stateless* em relação a banco de dados: valida a assinatura do `RelayTicket` usando a chave pública do `cc-signal-server`.
  * Pareia os dois sockets (`A` e `B`) pelo `SessionId` e encaminha bytes opacos em loop assíncrono de baixa alocação (buffers reutilizados) sem inspecionar ou decifrar payload (`RNF-07`).
  * Aplica *rate limiting*, limite de sessões por IP e timeout de ociosidade para proteção contra abuso.

---

## 6. Padrões de Clean Code e Boas Práticas em Rust

Estas regras são **obrigatórias** para todo o código do repositório e verificadas automaticamente no pipeline de CI:

1. **Restrição Estrita de `unsafe`:**
   * `#![forbid(unsafe_code)]` no topo de `cc-domain`, `cc-protocol`, `cc-client-app`, `cc-cloud-app` e `apps/cc-signal-server` / `apps/cc-relay-server`.
   * `unsafe` permitido **apenas** nas fronteiras FFI de `cc-platform` e `cc-media`, obrigatoriamente encapsulado em funções seguras pequenas e documentado com comentário `// SAFETY: ...` justificando as invariantes.
2. **Zero Panics em Produção:**
   * Lints `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` habilitados no workspace para código de produção (liberados apenas em `#[cfg(test)]`).
3. **Modelagem Forte de Tipos (Tornar Estados Inválidos Irrepresentáveis):**
   * Usar *NewTypes* (`DeviceId`, `SessionId`, `PlainPassword`, `PasswordHash`) em vez de `String`/`u64` soltos.
   * Usar `enum` exaustivos para estados de sessão, resultados de elevação e políticas de conflito — evitar múltiplos `bool` interdependentes.
4. **Higiene de Segredos e Logs (`RNF-08`, `RNF-19`):**
   * Toda senha, chave de sessão e credencial administrativa temporária (`RF-38`) deve implementar `ZeroizeOnDrop` e `Debug` mascarado (`"[REDACTED]"`).
   * Logs nunca podem conter texto de clipboard, senhas ou conteúdo de arquivos.
5. **Clean Code Estrutural:**
   * **Responsabilidade Única (SRP):** cada caso de uso em `use_cases/` executa uma operação de negócio bem definida; funções devem ser curtas, coesas e com baixa profundidade de aninhamento (uso idiomático de `?` e *early returns*).
   * **Nomenclatura Expressiva:** nomes de módulos, traits, structs e testes refletem o vocabulário ubíquo do PRD em inglês técnico consistente (ex.: `AcceptAssistedSession`, `ElevationHandover`, `UnattendedAuthGuard`).
   * **Sem Dependência Oculta de Relógio ou Aleatoriedade:** tempo e RNG entram via traits (`ClockPort`, `RngCore`) para 100% de determinismo nos testes.
6. **Portões de Qualidade (Quality Gates):**
   * `cargo fmt --all -- --check`
   * `cargo clippy --workspace --all-targets -- -D warnings`
   * `cargo test --workspace`
   * `cargo deny check` / `cargo audit` (auditoria de vulnerabilidades e licenças).

---

## 7. Estratégia e Especificação de Testes (Mínimo 2 Testes por Recurso)

### 7.1. Pirâmide de Testes
1. **Testes Unitários de Domínio e Casos de Uso (`cc-domain`, `cc-client-app`, `cc-cloud-app`):** executam em milissegundos usando *fakes/mocks* determinísticos dos *Ports* (sem rede real, sem GUI, sem SO). Cobrem 100% das regras de negócio (`RN-01`..`RN-07`) e fluxos de erro.
2. **Testes de Contrato de Adaptadores (`cc-crypto`, `cc-protocol`, `cc-transport`, `cc-media`, `cc-platform`):** validam serialização binária, limites de segurança, criptografia E2EE, mapeamento de teclado, codecs e wrappers de SO (com testes condicionais por SO em runners Windows/macOS/Linux no CI).
3. **Testes de Integração Ponta a Ponta (`tests/`):** instanciam `cc-signal-server` + `cc-relay-server` + dois clientes em `localhost` simulando rede direta, bloqueio de P2P (forçando relay), microquedas, transferência real de arquivos e handover de elevação.

### 7.2. Matriz Obrigatória de Testes por Recurso Funcional (MVP — 2 Testes Mínimos por `RF`)

> **Regra de Aceite de PR:** nenhum recurso/funcionalidade é considerado concluído sem que **todos os testes mínimos listados abaixo** (no mínimo 2 por recurso) estejam implementados e passando no CI.

#### 5.1. Modos de Execução, Privilégios e Identificação

| Recurso | Camada | Casos de Teste Obrigatórios (Mínimo 2 por Recurso) |
| :--- | :---: | :--- |
| **RF-01** Execução Portátil | Unit / Integração | 1. `rf01_portable_starts_without_admin_or_install_and_leaves_no_background_service_on_exit` — inicia em modo portátil sem privilégio prévio, preserva apenas a identidade persistente `DeviceId` em espaço do usuário e confirma ausência de instalação/serviço ao encerrar (`RN-02`).<br>2. `rf01_portable_does_not_persist_unattended_or_system_changes_without_explicit_action` — valida que fechar sessão portátil sem acesso completo não altera arquivos de sistema nem ativa acesso não assistido automaticamente. |
| **RF-02** Modo Instalado (Serviço) | Unit / Contrato | 1. `rf02_install_service_registers_autostart_and_elevated_context` — confirma registro do serviço do sistema com flag de inicialização no boot e contexto elevado nativo.<br>2. `rf02_uninstall_service_removes_daemon_and_keeps_clean_state_on_failure` — valida remoção limpa e retorno de erro tipado se acionado sem privilégio administrativo. |
| **RF-03** Identificação Única (ID) | Unit / Integração | 1. `rf03_device_id_is_unique_persistent_and_formatted_in_readable_blocks` — verifica geração de ID de 9 dígitos, persistência permanente entre reinícios (inclusive no modo portátil) com mesma chave Ed25519 local e na nuvem, e formatação `123 456 789`.<br>2. `rf03_signal_server_rejects_duplicate_id_spoofing_with_wrong_public_key` — impede que outro dispositivo assuma um `DeviceId` existente (mesmo após expiração de TTL ou reinício do servidor) sem possuir a chave privada correspondente. |
| **RF-04** Status de Conectividade | Unit | 1. `rf04_status_transitions_connecting_to_online_on_signal_ack` — valida transição de `Offline -> Connecting -> Online` após registro bem-sucedido na nuvem.<br>2. `rf04_status_transitions_to_reconnecting_and_offline_with_clear_error_on_network_loss` — valida detecção de falha de heartbeat e exposição de motivo legível para a UI. |
| **RF-05** Nome Amigável do Solicitante | Unit | 1. `rf05_requester_display_name_is_persisted_and_sent_in_access_request` — confirma envio do nome configurado pelo técnico na mensagem `AccessRequest`.<br>2. `rf05_empty_or_oversized_display_name_is_sanitized_or_falls_back_to_device_id` — valida rejeição/truncamento seguro contra payloads inválidos e fallback para o ID do técnico. |
| **RF-38** Elevação de Privilégios como Modo Padrão *(P0)* | Unit / Integração | 1. `rf38_default_connection_offers_elevated_mode_and_completes_handover_preserving_session` — valida que o aceite padrão aciona elevação, autentica o token efêmero de handover IPC, promove para `ElevatedOnDemand` e mantém a mesma `SessionId` com acesso a pastas/ações administrativas.<br>2. `rf38_technician_can_elevate_standard_user_with_admin_credentials_zeroized_after_use` — valida envio E2EE de credenciais administrativas pelo técnico, promoção bem-sucedida da sessão e limpeza de memória (`zeroize`).<br>3. `rf38_elevation_denied_falls_back_transparently_to_standard_mode_with_on_demand_retry` — valida `RN-07`: se o usuário cancelar/não possuir admin, a sessão prossegue em `StandardFallback` com alerta ao técnico e opção ativa de solicitar elevação depois. |

#### 5.2. Acesso Assistido (Ad-Hoc)

| Recurso | Camada | Casos de Teste Obrigatórios (Mínimo 2 por Recurso) |
| :--- | :---: | :--- |
| **RF-06** Solicitação de Conexão por ID | Integração | 1. `rf06_connection_request_emits_ordered_states_locating_to_pending_approval` — valida máquina de estados e feedback de progresso ao solicitar conexão para dispositivo online.<br>2. `rf06_connection_request_to_offline_or_invalid_id_returns_specific_error` — valida retorno distinto para formato de ID inválido vs. dispositivo offline na nuvem. |
| **RF-07** Consentimento Explícito | Unit / Integração | 1. `rf07_assisted_session_never_activates_without_explicit_local_accept` — garante que pacotes de vídeo/input são bloqueados enquanto estado for `PendingApproval`.<br>2. `rf07_local_decline_immediately_notifies_controller_and_closes_channel` — valida transição para `Rejected` e encerramento limpo ao clicar em Recusar. |
| **RF-08** Permissões Granulares | Unit | 1. `rf08_initial_permissions_applied_on_accept_restrict_disabled_capabilities` — aceita sessão sem transferência de arquivos e valida que operações `FileMsg` são bloqueadas imediatamente.<br>2. `rf08_revoking_input_or_file_permission_mid_session_takes_immediate_effect` — valida `RN-04`: revogar permissão durante sessão ativa aborta transferência em andamento e muda sessão para somente visualização. |
| **RF-09** Controle Soberano / Encerramento | Unit / Integração | 1. `rf09_assisted_user_terminate_overrides_any_controller_action_immediately` — valida `RN-01`: comando local de encerramento derruba sessão com prioridade máxima mesmo sob fluxo intenso de input/arquivos.<br>2. `rf09_assisted_session_always_exposes_active_session_indicator_state` — valida `RNF-10`: garante que o estado de UI exposto ao assistido nunca oculta o indicador de sessão ativa. |
| **RF-10** Timeout de Solicitação | Unit | 1. `rf10_unanswered_request_expires_after_configured_120s_timeout` — usando `FakeClock`, confirma expiração exata após 120s e notificação de `TimedOut` para ambas as pontas.<br>2. `rf10_accept_before_timeout_cancels_expiration_timer` — garante que aceite aos 119s cancela o timer e evita encerramento espúrio aos 120s. |

#### 5.3. Acesso Não Assistido (Unattended Access)

| Recurso | Camada | Casos de Teste Obrigatórios (Mínimo 2 por Recurso) |
| :--- | :---: | :--- |
| **RF-11** Configuração de Senha Fixa | Unit | 1. `rf11_unattended_is_disabled_by_default_and_stores_argon2_hash_when_enabled` — valida `RN-03` (desativado por padrão tanto no modo instalado quanto no portátil) e armazenamento exclusivamente em hash Argon2id (nunca texto puro, `RNF-08`).<br>2. `rf11_weak_password_is_rejected_by_domain_policy` — valida rejeição de senhas abaixo do critério mínimo de comprimento/complexidade. |
| **RF-12** Autenticação Direta | Integração | 1. `rf12_valid_unattended_password_starts_session_without_local_approval` — autentica via desafio/resposta E2EE sem intervenção humana, entrando em `ActiveElevated` (serviço instalado) ou `ActiveStandard` (modo portátil com opção de elevação sob demanda `RF-38`).<br>2. `rf12_invalid_unattended_password_is_rejected_without_leaking_state` — rejeita senha incorreta e mantém máquina bloqueada sem iniciar captura de tela. |
| **RF-13** Disponibilidade Pré-Login | Contrato / Unit | 1. `rf13_service_mode_registers_online_and_accepts_unattended_session_without_user_login` — simula ausência de sessão de usuário interativa e valida que o serviço aceita autenticação e encaminha captura da tela de login.<br>2. `rf13_session_survives_transition_from_lock_screen_to_user_desktop` — valida continuidade da sessão quando o técnico efetua login no SO remoto e o desktop ativo muda. |
| **RF-14** Proteção Força Bruta e Revogação | Unit | 1. `rf14_consecutive_failed_attempts_trigger_progressive_backoff_and_lockout` — valida bloqueio temporário após N falhas consecutivas e liberação após janela de cooldown via `FakeClock`.<br>2. `rf14_password_rotation_or_disable_invalidates_previous_credentials_immediately` — altera/desabilita senha não assistida e confirma rejeição imediata da credencial antiga memorizada. |
| **RF-15** Perfil de Permissões Não Assistido | Unit | 1. `rf15_unattended_policy_enforces_configured_view_only_and_transfer_flags` — valida que sessão autenticada herda exatamente as permissões configuradas pelo administrador local.<br>2. `rf15_controller_cannot_self_escalate_beyond_unattended_policy` — valida `RN-05`: tentativa do controlador de habilitar input ou arquivo acima da política da máquina remota é rejeitada. |

#### 5.4. Controle Remoto de Tela e Periféricos

| Recurso | Camada | Casos de Teste Obrigatórios (Mínimo 2 por Recurso) |
| :--- | :---: | :--- |
| **RF-16** Transmissão de Tela em Tempo Real | Unit / Integração | 1. `rf16_screen_capture_encodes_transmits_and_decodes_frame_within_protocol` — pipeline completo `ScreenCapturePort -> VideoCodecPort -> Transport -> Decoder` com quadro válido entregue.<br>2. `rf16_congestion_drops_stale_intermediate_frames_and_requests_keyframe` — garante priorização de baixa latência (`RNF-03`) descartando frames obsoletos em backlog e recuperando imagem íntegra. |
| **RF-17** Controle Mouse e Teclado Multiplataforma | Unit / Contrato | 1. `rf17_mouse_coordinates_normalize_and_scale_accurately_across_resolutions` — valida tradução de cliques, arrastar e scroll entre diferentes resoluções e fatores de DPI.<br>2. `rf17_keyboard_maps_abnt2_and_cross_os_modifiers_ctrl_cmd_correctly` — valida mapeamento bidirecional de teclas modificadoras (`Ctrl`/`Cmd`), dead keys e acentuação ABNT2 entre Win/macOS/Linux. |
| **RF-18** Múltiplos Monitores | Unit | 1. `rf18_monitor_enumeration_and_switching_updates_capture_target_and_bounds` — alterna entre monitores individuais (Monitor 1 e Monitor 2, incluindo coordenadas negativas no desktop virtual) e verifica retângulo de captura/input.<br>2. `rf18_disconnected_monitor_falls_back_gracefully_to_primary_display` — simula desconexão de monitor secundário durante sessão e confirma fallback sem crash. |
| **RF-19** Modos de Escala e Visualização | Unit | 1. `rf19_scale_modes_compute_expected_viewport_and_pointer_projection` — testa projeção de coordenadas nos modos *Ajustar à janela*, *1:1 com scroll* e *Tela Cheia*.<br>2. `rf19_aspect_ratio_letterboxing_ignores_out_of_bounds_pointer_clicks` — garante que cliques nas faixas laterais de letterboxing não enviam coordenadas inválidas ao remoto. |
| **RF-20** Modos de Qualidade vs. Fluidez | Unit | 1. `rf20_switching_quality_profile_reconfigures_encoder_bitrate_and_fps_targets` — valida parâmetros distintos para *Balanceado*, *Melhor Qualidade* e *Melhor Velocidade*.<br>2. `rf20_auto_profile_adapts_down_on_packet_loss_and_recovers_on_stable_link` — simula perda de pacotes e confirma redução automática de bitrate seguida de recuperação gradual. |
| **RF-21** Exibição do Cursor Remoto | Unit | 1. `rf21_cursor_shape_and_hotspot_updates_propagate_to_controller` — valida transmissão de alterações de cursor (seta, texto, carregando) e coordenadas de hotspot.<br>2. `rf21_unchanged_cursor_shape_is_deduplicated_to_save_bandwidth` — garante que formas de cursor idênticas não reenviam bitmap repetidamente. |
| **RF-22** Múltiplas Sessões Simultâneas | Integração | 1. `rf22_controller_maintains_two_independent_sessions_without_cross_talk` — conecta simultaneamente a 2 alvos e valida isolamento total de vídeo, input, clipboard e permissões.<br>2. `rf22_closing_or_dropping_one_session_keeps_other_active_sessions_unaffected` — encerra/derruba a sessão A e confirma continuidade normal da sessão B. |
| **RF-23** Modo Somente Visualização | Unit | 1. `rf23_view_only_blocks_all_outbound_mouse_and_keyboard_events` — confirma que nenhum `InputMsg` é enviado enquanto `view_only = true`, mantendo recebimento de vídeo.<br>2. `rf23_toggling_view_only_mid_session_releases_currently_held_keys` — ao ativar view-only com tecla pressionada, envia soltura (`KeyUp`) para evitar teclas presas. |
| **RF-24** Atalhos Especiais do Sistema | Unit / Contrato | 1. `rf24_special_shortcut_message_dispatches_os_specific_handler` — valida envio de `Ctrl+Alt+Del`, `Alt+Tab` e `Win/Cmd` e invocação correta do adaptador da plataforma.<br>2. `rf24_ctrl_alt_del_without_elevated_service_returns_informative_warning` — valida tratamento gracioso quando acionado em sessão portátil não elevada. |

#### 5.5. Transferência de Arquivos

| Recurso | Camada | Casos de Teste Obrigatórios (Mínimo 2 por Recurso) |
| :--- | :---: | :--- |
| **RF-25** Gerenciador Bidirecional | Integração | 1. `rf25_bidirectional_upload_and_download_preserves_directory_tree_and_checksum` — envia e coleta arquivo + pasta aninhada verificando integridade byte a byte (SHA-256).<br>2. `rf25_path_traversal_and_unauthorized_transfer_attempts_are_blocked` — valida proteção contra `../` malicioso e bloqueio quando `allow_file_transfer = false`. |
| **RF-26** Modo Arquivos Integrado e Direto | Integração | 1. `rf26_direct_file_only_session_transfers_files_without_starting_video_pipeline` — inicia conexão direta em modo arquivos e comprova que `ScreenCapturePort` não é iniciado.<br>2. `rf26_direct_file_mode_enforces_same_assisted_accept_or_unattended_auth` — confirma que modo direto nunca contorna aceite explícito ou senha não assistida. |
| **RF-27** Progresso e Cancelamento | Unit / Integração | 1. `rf27_transfer_emits_monotonic_progress_speed_and_completion_events` — verifica emissão de eventos de bytes transferidos, taxa estimada e conclusão.<br>2. `rf27_cancelling_active_transfer_stops_chunks_and_cleans_partial_temp_file` — cancela transferência no meio e garante remoção do arquivo temporário incompleto (`.part`) no destino. |
| **RF-28** Conflitos e Operações Básicas | Unit / Integração | 1. `rf28_conflict_strategies_overwrite_skip_and_rename_behave_as_specified` — testa as três resoluções (incluindo *aplicar a todos*) sobre arquivo existente no destino.<br>2. `rf28_remote_mkdir_rename_and_delete_succeed_when_permitted_and_fail_safely_on_error` — valida criação de pasta, renomeação, exclusão e retorno de erro tipado em caso de permissão negada/arquivo inexistente. |
| **RF-29** Arrastar e Soltar (Drag & Drop) | Unit | 1. `rf29_drop_event_queues_multiple_local_paths_to_active_remote_directory` — converte lista de caminhos recebidos via drop em `TransferTask`s válidas.<br>2. `rf29_drop_event_is_ignored_with_feedback_when_file_permission_is_disabled` — garante respeito às permissões da sessão ao arrastar arquivos na janela. |

#### 5.6. Sincronização de Área de Transferência (Clipboard)

| Recurso | Camada | Casos de Teste Obrigatórios (Mínimo 2 por Recurso) |
| :--- | :---: | :--- |
| **RF-30** Sincronização Bidirecional de Texto | Unit / Integração | 1. `rf30_text_copied_on_either_peer_syncs_to_opposite_peer_utf8_intact` — testa ida e volta com caracteres UTF-8/acentuação.<br>2. `rf30_received_clipboard_update_does_not_trigger_infinite_echo_loop` — valida supressão de eco (hash/origem da última atualização) impedindo ping-pong infinito entre as pontas. |
| **RF-31** Controle Rápido de Ativação | Unit | 1. `rf31_pausing_clipboard_blocks_both_outbound_and_inbound_sync` — desativa clipboard na sessão e confirma bloqueio imediato nos dois sentidos.<br>2. `rf31_reenabling_clipboard_does_not_retroactively_leak_secret_copied_while_paused` — garante que texto copiado enquanto o clipboard estava pausado não é enviado automaticamente ao reativar. |
| **RF-32** Imagens e Arquivos via Clipboard | Unit | 1. `rf32_image_payload_within_size_limit_syncs_correctly` — transfere captura de imagem válida dentro do limite seguro.<br>2. `rf32_oversized_clipboard_payload_is_rejected_without_stalling_session` — rejeita payload acima do limite configurado com aviso não bloqueante. |

#### 5.7. Produtividade Essencial do Técnico

| Recurso | Camada | Casos de Teste Obrigatórios (Mínimo 2 por Recurso) |
| :--- | :---: | :--- |
| **RF-33** Histórico Recente e Favoritos | Unit | 1. `rf33_successful_connection_records_recent_entry_with_editable_alias_and_favorite_flag` — valida persistência, atualização de apelido e ordenação (favoritos + mais recentes).<br>2. `rf33_history_respects_max_capacity_and_recovers_from_corrupted_storage_file` — testa limite de entradas recentes e fallback seguro caso o arquivo local esteja corrompido. |
| **RF-34** Barra de Ferramentas Não Intrusiva | Unit (MVU) | 1. `rf34_toolbar_collapse_and_expand_updates_ui_state_and_preserves_viewport` — testa alternância retrátil e disponibilidade de todos os comandos essenciais.<br>2. `rf34_toolbar_actions_reflect_live_session_permissions_and_elevation_badge` — confirma que botões de arquivo/clipboard/elevação refletem o estado real da sessão em tempo real. |
| **RF-35** Captura de Tela Local (Screenshot) | Unit | 1. `rf35_screenshot_saves_latest_decoded_remote_frame_as_valid_png` — gera e grava PNG válido a partir do último frame recebido.<br>2. `rf35_screenshot_before_first_frame_or_on_unwritable_path_returns_handled_error` — valida tratamento limpo sem panic quando não há frame ou o diretório de destino não permite escrita. |

#### 5.8. Contratos de Extensibilidade Fase 2 (`RF-36` e `RF-37`)

| Recurso | Camada | Casos de Teste Obrigatórios (Mínimo 2 por Recurso) |
| :--- | :---: | :--- |
| **RF-36** Modo Privacidade *(Fase 2)* | Unit (Contrato) | 1. `rf36_mvp_handshake_advertises_privacy_screen_unsupported_safely` — garante negociação limpa de capacidades sem quebrar clientes futuros.<br>2. `rf36_privacy_guard_contract_restores_display_and_input_on_drop_failsafe` — valida na abstração RAII de domínio que qualquer desconexão/drop executa restauração obrigatória da tela/periféricos. |
| **RF-37** Reinício com Reconexão *(Fase 2)* | Unit (Contrato) | 1. `rf37_mvp_handshake_advertises_remote_reboot_unsupported_safely` — garante rejeição limpa se solicitado em build MVP.<br>2. `rf37_reboot_state_machine_contract_transitions_to_awaiting_return_and_reconnects` — valida transição preparada no FSM para a Fase 2. |

### 7.3. Matriz Obrigatória de Testes da Nuvem e RNFs Críticos (Mínimo 2 por Capacidade)

| Capacidade / RNF | Camada | Casos de Teste Obrigatórios (Mínimo 2) |
| :--- | :---: | :--- |
| **Cloud Signal Server** (Descoberta, Identidade e Presença) | Unit / Integração | 1. `cloud_signal_registers_resolves_and_expires_stale_device_after_heartbeat_ttl` — registra dispositivo persistindo `DeviceId -> PublicKey`, resolve ID online, expira apenas presença após TTL via `FakeClock` e mantém vínculo permanente contra spoofing mesmo após reinício.<br>2. `cloud_signal_rejects_incompatible_protocol_version_and_invalid_signature` — valida rejeição de assinatura Ed25519 inválida e de versão de protocolo incompatível (`RNF-20`), tanto em QUIC quanto no fallback TCP/TLS 443. |
| **Cloud Relay Server** (Retransmissão Opaca) | Integração | 1. `cloud_relay_pairs_valid_tickets_and_forwards_encrypted_bytes_opaquely` — valida pareamento de dois clientes com `RelayTicket` assinado e encaminhamento integral sem acesso a plaintext (`RNF-07`, `RNF-14`).<br>2. `cloud_relay_rejects_expired_or_tampered_ticket_and_enforces_idle_timeout` — rejeita tickets adulterados/expirados e encerra sessões ociosas automaticamente. |
| **E2EE (`RNF-06`, `RNF-07`)** | Unit | 1. `crypto_noise_handshake_establishes_e2ee_and_detects_ciphertext_tampering` — confirma confidencialidade e rejeição de qualquer bit alterado em trânsito.<br>2. `crypto_rejects_mitm_with_mismatched_peer_ed25519_identity` — garante detecção imediata de ataque *man-in-the-middle* caso a chave pública do peer não corresponda à identidade esperada. |
| **QoS e Priorização (`RNF-05`)** | Integração | 1. `transport_qos_delivers_input_and_control_ahead_of_bulk_file_transfer` — satura canal de arquivos com payload grande e mede entrega prioritária de mensagens de controle/input sem travamento.<br>2. `transport_backpressure_throttles_file_stream_without_dropping_control_channel` — garante estabilidade de memória e ausência de queda do canal de controle sob banda restrita. |
| **Resiliência e Fail-Safe (`RNF-15`, `RNF-16`)** | Integração / Unit | 1. `session_auto_reconnects_within_window_after_transient_network_drop` — interrompe e restaura transporte dentro da janela configurada e confirma retomada da sessão.<br>2. `abrupt_disconnect_triggers_failsafe_releasing_all_held_keys_and_mouse_buttons` — simula queda súbita com `Shift`+`A`+botão esquerdo pressionados e confirma síntese imediata de todos os eventos de soltura. |
| **Permissões de SO e Redação de Logs (`RNF-12`, `RNF-19`)** | Unit | 1. `platform_permission_check_detects_missing_screen_or_input_grants_and_builds_guide` — valida detecção de permissões ausentes (macOS/Linux) e geração dos passos guiados em `pt-BR`.<br>2. `structured_logger_redacts_passwords_admin_credentials_and_clipboard_content` — inspeciona saída de log em memória durante fluxos de autenticação/elevação/clipboard e comprova zero vazamento de segredos. |

---

## 8. Build, Otimização de Binário, Empacotamento e CI/CD

### 8.1. Perfil de Compilação `release` (Alinhado ao `RNF-13`)
Para manter o executável portátil ad-hoc enxuto e rápido para download:
* `lto = "fat"` (Link-Time Optimization completa)
* `codegen-units = 1`
* `strip = "symbols"` (símbolos separados em artefatos de debug para diagnóstico interno)
* `panic = "abort"` nos binários de produção (reduz tamanho do executável)
* Verificação automatizada no CI com alerta caso o binário portátil ultrapasse o orçamento de tamanho alvo (meta proposta: **≤ 15 MiB**; alerta acima de **20 MiB**).

### 8.2. Empacotamento e Distribuição por Plataforma
* **Windows:** executável único `c-connect.exe` (modo portátil + comando interno de instalação como Serviço Windows), assinado digitalmente com certificado Authenticode (mitigação de SmartScreen da Matriz de Riscos do PRD).
* **macOS:** bundle `.app` / `.dmg` universal (Apple Silicon + Intel), assinado e notarizado pela Apple (mitigação de Gatekeeper), com onboarding assistido para permissões de *Gravação de Tela* e *Acessibilidade* (`RNF-12`) e instalação de `LaunchDaemon` para modo serviço.
* **Linux:** binário único / `AppImage` + pacotes `.deb`/`.rpm` opcionais com unidade `systemd` para modo instalado, suporte dual X11 + Wayland (XDG Desktop Portal / PipeWire) e elevação via `pkexec`/Polkit.
* **Nuvem (`cc-signal-server` e `cc-relay-server`):** binários estáticos Linux (`musl` ou `glibc` mínimo) empacotados em imagens OCI *distroless/scratch* mínimas para deploy em **Oracle Cloud (São Paulo/Vinhedo)**, **VPS SP (Vultr/Linode)** ou **Fly.io (`gru`)**.

### 8.3. Pipeline de CI Obrigatório
Cada *Pull Request* deve passar por:
1. **Qualidade Estática:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, validação de `#![forbid(unsafe_code)]` nas camadas internas e `cargo deny`/`cargo audit`.
2. **Matriz de Testes Multiplataforma:** execução completa e obrigatória de `cargo test --workspace` em runners **Windows** e **Linux** desde o início (com runner **macOS** adicional para compatibilidade arquitetural).
3. **Verificação de Cobertura de Requisitos:** conferência da suíte de testes contra a Matriz da Seção 7 (garantindo ≥ 2 testes por recurso implementado).
4. **Build de Artefatos:** compilação `release` dos 3 binários (`cc-desktop`, `cc-signal-server`, `cc-relay-server`) e validação do orçamento de tamanho do executável portátil.

---

## 9. Plano de Implementação Incremental (Marcos Técnicos)

Para manter entregas verificáveis e aderentes à Clean Architecture, recomenda-se executar o desenvolvimento nesta ordem:

| Marco | Crates / Escopo | Critério de Saída (Done) |
| :--- | :--- | :--- |
| **Marco 1 — Núcleo e Protocolo** | `cc-domain`, `cc-crypto`, `cc-protocol` | Domínio completo, regras `RN-01`..`RN-07`, Noise E2EE, Argon2id, wire protocol versionado + ≥ 2 testes por regra/entidade passando em CI. |
| **Marco 2 — Nuvem e Transporte** | `cc-cloud-app`, `cc-cloud-infra`, `cc-signal-server`, `cc-relay-server`, `cc-transport` | Descoberta de ID, presença, travessia QUIC P2P, fallback opaco via Relay, QoS multi-stream e testes de integração E2E em `localhost`. |
| **Marco 3 — Casos de Uso Locais e Elevação (`RF-38`)** | `cc-client-app`, `cc-platform` (Serviço, Elevação/Handover, Keyring, FileSystem, Clipboard) | Fluxos completo assistido e não assistido, elevação administrativa como padrão (`RF-38`) com handover e fallback (`RN-07`), todos testados por SO. |
| **Marco 4 — Mídia, Controle Remoto e Transferência** | `cc-media`, `cc-platform` (Captura/Input Win/macOS/Linux) | Streaming adaptativo multi-monitor, mapeamento ABNT2/cross-OS, cursor, clipboard bidirecional e transferência de arquivos resiliente sob QoS. |
| **Marco 5 — Interface Desktop e Empacotamento** | `apps/cc-desktop` (`iced`), assinatura digital, CI release | Todas as telas do MVP em `pt-BR`, modo portátil enxuto validado em Win/macOS/Linux, 100% da matriz de testes (≥ 2 testes por RF) verde. |
