# Documento de Requisitos de Produto (PRD) — C-Connect

| Atributo | Detalhe |
| :--- | :--- |
| **Produto** | **C-Connect** *(nome de trabalho)* |
| **Categoria** | Aplicação Desktop de Suporte e Acesso Remoto |
| **Versão do Documento** | 1.2 |
| **Data** | 08/12/2026 |
| **Modelo de Uso** | Uso Interno Proprietário (sem comercialização direta) |
| **Plataformas Alvo** | Desktop: Windows e Linux (suporte completo e testado desde o início) e macOS (compatibilidade arquitetural) |
| **Status** | Baseline Inicial de Requisitos de Produto |

---

## 1. Visão Geral e Propósito do Produto

### 1.1. Contexto e Problema
Equipes de suporte técnico profissional dependem diariamente de ferramentas de acesso remoto para diagnosticar, configurar e solucionar incidentes em estações de trabalho e servidores. Soluções comerciais de mercado frequentemente impõem custos elevados por licença/canal simultâneo, restrições arbitrárias de uso, dependência de fornecedores externos sobre o tráfego corporativo ou processos burocráticos para que um usuário final consiga receber atendimento.

### 1.2. Proposta de Valor
O **C-Connect** é uma aplicação desktop proprietária, multiplataforma e de uso interno voltada para **suporte técnico profissional**, combinando:
1. **Atendimento Ad-Hoc de Fricção Zero:** capacidade imprescindível de iniciar uma sessão de suporte rapidamente, **sem necessidade de instalação** na máquina do usuário assistido.
2. **Acesso Não Assistido Confiável:** administração contínua de estações e servidores previamente configurados, sem exigir intervenção humana no local.
3. **Execução Local nas Duas Pontas:** experiência nativa de desktop tanto para quem presta suporte quanto para quem recebe, apoiada por uma camada enxuta em nuvem apenas para descoberta, endereçamento e intermediação inicial da conexão.

### 1.3. Princípios de Produto
* **Conexão Rápida Acima de Tudo:** um usuário leigo deve conseguir baixar/abrir o aplicativo e receber suporte em menos de um minuto, sem processos de instalação, cadastro ou configuração de rede.
* **Soberania e Transparência para o Assistido:** em sessões assistidas, o usuário remoto mantém controle claro sobre o aceite, as permissões concedidas e o encerramento imediato da sessão.
* **Desempenho Percebido de Nível Profissional:** responsividade de mouse, teclado e visualização de tela suficiente para trabalho técnico fluido, mesmo em redes com largura de banda limitada.
* **Segurança por Padrão:** nenhuma sessão ocorre sem autenticação ou consentimento explícito, e todo o conteúdo trafegado entre as pontas deve ser protegido ponta a ponta.
* **Escopo Enxuto e Focado:** priorizar excelência nos recursos essenciais de suporte antes de adicionar funcionalidades periféricas.

---

## 2. Escopo do Produto e Fronteiras

### 2.1. Escopo da Versão Inicial (MVP — Release 1.0)
* Aplicação desktop local para **Windows, macOS e Linux**, com capacidade **bidirecional** (qualquer ponta pode atuar como controladora ou controlada).
* **Modo Portátil (Sem Instalação)** para atendimento rápido ad-hoc e **Modo Instalado (Serviço)** para técnicos e máquinas com acesso permanente.
* **Acesso Assistido (Ad-Hoc):** identificação por código/ID único, solicitação de conexão e aceite explícito na máquina remota.
* **Acesso Não Assistido:** configuração de credencial/senha fixa para conexão direta a máquinas e servidores sem operador local.
* **Privilégios Administrativos / Elevação (Admin / UAC / Root) como Modo Padrão:** garantia de que o técnico possa instalar softwares/serviços, alterar configurações do SO, interagir com telas elevadas (UAC) e acessar pastas/arquivos de sistema, sendo o modo elevado oferecido por padrão na conexão.
* **Controle Remoto Completo:** visualização de tela em tempo real, controle de teclado/mouse, suporte a múltiplos monitores e ajuste de qualidade/desempenho.
* **Transferência de Arquivos:** troca bidirecional de arquivos e pastas entre controlador e controlado (incluindo diretórios protegidos quando em sessão elevada).
* **Sincronização de Área de Transferência (Clipboard):** compartilhamento bidirecional de conteúdo copiado entre as máquinas durante a sessão.
* **Serviço de Intermediação em Nuvem:** registro de endereços/IDs, verificação de disponibilidade e estabelecimento de conexão através de firewalls/NAT corporativos.

### 2.2. Implementação Futura Planejada (Fase 2 — Recursos Avançados de Suporte)
* **Modo Privacidade (Tela de Privacidade):** escurecimento/ocultação do monitor físico remoto e bloqueio opcional da entrada local durante tarefas sensíveis.
* **Reinicialização Remota com Reconexão Automática:** reiniciar a máquina remota (incluindo suporte a modo seguro quando aplicável) e restabelecer a sessão automaticamente após o retorno do sistema.

### 2.3. Evoluções Opcionais (Backlog / Fase 3+ — Sob Demanda)
* Chat textual integrado à sessão e anotações visuais na tela (ponteiro/destaque).
* Catálogo centralizado de dispositivos (Address Book corporativo) e agrupamento por setor/cliente.
* Gravação de sessões em vídeo e trilha centralizada de auditoria/compliance.

### 2.4. Explicitamente Fora de Escopo (Non-Goals)
* **Aplicação Web / Acesso via Navegador:** ambas as pontas devem operar via aplicativo desktop local; não haverá cliente web nem agente executado em navegador.
* **Plataformas Móveis (Android e iOS):** fora do escopo tanto como controlador quanto como dispositivo controlado.
* **Recursos Comerciais e de Monetização:** não haverá planos, assinaturas, gateways de pagamento, gestão de licenças comerciais, versão freemium ou estrutura multi-tenant para revenda externa.

---

## 3. Personas e Perfis de Uso

### Persona 1: Técnico de Suporte (Operador / Controlador)
* **Perfil:** Analista de suporte técnico, service desk ou especialista de TI que realiza múltiplos atendimentos diários em diferentes sistemas operacionais.
* **Objetivos:** Conectar-se à máquina do usuário o mais rápido possível; diagnosticar problemas com imagem nítida e baixa latência; enviar/coletar arquivos de log ou instaladores sem recorrer a e-mail ou links externos; copiar comandos e textos facilmente entre sua máquina e a do cliente.
* **Principais Dores:** Perder tempo orientando o usuário a instalar softwares pesados ou configurar permissões complexas; sessões travadas ou lentas; necessidade de lidar com múltiplos monitores remotos e atalhos de teclado entre SOs diferentes.

### Persona 2: Usuário Assistido (Atendimento Ad-Hoc)
* **Perfil:** Colaborador interno ou usuário final atendido pela equipe de suporte, frequentemente com baixo conhecimento técnico e urgência para resolver um problema.
* **Objetivos:** Abrir o aplicativo com um clique (sem instalar nada e sem precisar de senha de administrador), informar um código curto ao técnico, aprovar o acesso com segurança e acompanhar visualmente tudo o que está sendo feito.
* **Principais Dores:** Medo de deixar um programa rodando permanentemente sem saber; telas confusas cheias de opções técnicas; dificuldade para encerrar a sessão caso deseje interromper o acesso.

### Persona 3: Administrador de Infraestrutura / TI (Acesso Não Assistido)
* **Perfil:** Profissional responsável por servidores, estações desacompanhadas, terminais dedicados ou máquinas de filiais.
* **Objetivos:** Instalar o C-Connect uma única vez em modo serviço, definir uma credencial segura de acesso não assistido e conseguir acessar a máquina a qualquer momento — inclusive antes do login do usuário do sistema operacional.
* **Principais Dores:** Perder acesso à máquina após reinicializações ou travamentos da sessão de usuário; exposição de máquinas críticas a acessos não autorizados.

---

## 4. Visão Conceitual de Operação

Embora a definição tecnológica fique para a etapa de arquitetura técnica, o comportamento operacional do produto segue um modelo claro de três componentes conceituais:

```mermaid
flowchart LR
    Tech["Aplicação Local<br/>(Técnico / Controlador)<br/>Win / macOS / Linux"]
    Cloud["Ambiente em Nuvem<br/>(Descoberta, Endereçamento<br/>e Intermediação de Conexão)"]
    Client["Aplicação Local<br/>(Assistido / Controlado)<br/>Portátil ou Instalado"]

    Tech <-->|"1. Consulta ID e solicita sessão"| Cloud
    Client <-->|"Registro de ID e disponibilidade"| Cloud
    Tech <-->|"2. Sessão criptografada ponta a ponta<br/>(Direta preferencial ou via retransmissão)"| Client
```

### 4.1. Papel do Ambiente em Nuvem (Visão de Produto)
* Atribuir e manter o mapeamento entre o **ID único do dispositivo** e sua disponibilidade atual na rede.
* Mediar a negociação inicial da conexão entre as duas aplicações locais sem exigir que nenhuma das pontas configure roteadores, VPNs ou liberação manual de portas.
* Atuar de forma transparente como ponte de retransmissão (relay) quando restrições de rede impedirem comunicação direta entre as duas pontas, garantindo que a conexão funcione mesmo em redes corporativas restritivas.
* **Restrição de Privacidade:** o ambiente em nuvem não deve ter visibilidade sobre imagens de tela, teclas digitadas, arquivos transferidos ou conteúdo da área de transferência.

### 4.2. Jornadas Principais de Uso

#### Jornada A — Atendimento Ad-Hoc (Acesso Assistido sem Instalação)
1. O usuário assistido baixa ou recebe o executável portátil do C-Connect e o executa diretamente (sem instalador).
2. A aplicação abre em segundos, conecta-se automaticamente ao serviço de coordenação e exibe em destaque o **ID deste dispositivo** (com botão de copiar com 1 clique).
3. O usuário informa o ID ao técnico (por telefone, mensagem ou chamado).
4. O técnico insere o ID em sua aplicação C-Connect e solicita a conexão.
5. Na tela do usuário assistido surge uma janela clara de solicitação de acesso, informando quem está solicitando, oferecendo por padrão o **modo administrativo/elevado** (para permitir instalação de softwares, ajustes do SO e acesso a arquivos de sistema) e exibindo as permissões habilitadas (controle de tela, clipboard, arquivos).
6. O usuário clica em **Aceitar** (aprovando o prompt de elevação do SO quando aplicável, ou prosseguindo em modo padrão caso não possua direitos administrativos — situação na qual o técnico também pode elevar a sessão fornecendo credenciais administrativas). A sessão é estabelecida e um indicador persistente (barra ou borda sutil + botão **Encerrar Sessão**) permanece visível para o assistido.
7. Ao encerrar a sessão e fechar o aplicativo portátil, nenhum serviço permanente fica ativo em segundo plano na máquina do usuário.

#### Jornada B — Acesso Não Assistido (Servidores / Máquinas Gerenciadas)
1. O administrador instala o C-Connect na máquina alvo em modo serviço e ativa a opção **Permitir Acesso Não Assistido**, definindo uma senha de acesso.
2. Em qualquer momento posterior (mesmo com a tela bloqueada ou na tela de login do sistema), o técnico digita o ID da máquina ou a seleciona em sua lista de favoritos/recentes.
3. O C-Connect solicita a senha de acesso não assistido (com opção de memorização segura na máquina do técnico, caso permitido).
4. Validada a credencial, a sessão remota inicia imediatamente sem necessidade de aceite humano na máquina alvo.

#### Jornada C — Transferência de Arquivos
1. Com uma sessão de controle remoto ativa (ou iniciando diretamente em modo Transferência de Arquivos a partir do ID), o técnico abre o painel de arquivos.
2. O técnico navega pelos diretórios locais e remotos, seleciona arquivos ou pastas e transfere nos dois sentidos (envio ou coleta), acompanhando o progresso em tempo real sem interromper o atendimento.

---

## 5. Requisitos Funcionais (RF)

As prioridades seguem a convenção:
* **P0 (Obrigatório no MVP):** essencial para o lançamento inicial (Release 1.0).
* **P1 (Importante no MVP):** agrega alta produtividade ao suporte inicial, podendo entrar na segunda metade do ciclo 1.0.
* **F2 (Fase 2 — Implementação Futura):** escopo explicitamente planejado para evolução pós-MVP.

### 5.1. Modos de Execução, Privilégios e Identificação

| ID | Requisito | Descrição Funcional e Critérios de Aceitação | Prioridade |
| :--- | :--- | :--- | :---: |
| **RF-01** | **Execução Portátil (Sem Instalação)** | O aplicativo deve poder ser executado diretamente a partir de um único artefato executável/pacote portátil sem exigir processo de instalação. Deve iniciar mesmo sem privilégios administrativos prévios (para que qualquer usuário consiga receber suporte), oferecendo elevação administrativa como modo padrão no estabelecimento da sessão (**RF-38**). Mantém apenas a identidade persistente do dispositivo (`DeviceId`/chaves em espaço do usuário) e preferências explicitamente configuradas; ao ser fechado, não deve deixar processos residentes nem serviços em execução. | P0 |
| **RF-02** | **Modo Instalado (Serviço do Sistema)** | O usuário/administrador deve poder optar, a partir do próprio aplicativo ou instalador dedicado, por instalar o C-Connect no sistema operacional, permitindo inicialização automática com o SO, contexto elevado nativo e disponibilidade em segundo plano (pré-requisito para disponibilidade pré-login e tela bloqueada — **RF-13**). | P0 |
| **RF-03** | **Identificação Única do Dispositivo (ID)** | Cada dispositivo deve receber um identificador numérico único, **sempre persistente (nunca efêmero)** — inclusive no modo portátil — armazenado localmente e vinculado permanentemente ao dispositivo na nuvem, fácil de ditar verbalmente (ex.: blocos separados visualmente, como `123 456 789`), exibido em destaque na tela inicial com ação de cópia rápida e servindo de base para o histórico de conexões (**RF-33**). | P0 |
| **RF-04** | **Indicador de Status de Conectividade** | A interface deve exibir de forma inequívoca se o aplicativo está pronto para receber/iniciar conexões (conectado ao serviço em nuvem), reconectando ou offline, com mensagem clara em caso de falha de rede. | P0 |
| **RF-05** | **Identificação Amigável do Solicitante** | O técnico deve poder configurar um nome de exibição (ex.: *"João Silva — Suporte TI"*) que será apresentado na janela de aceite do usuário assistido para aumentar a confiança no atendimento. | P1 |
| **RF-38** | **Elevação de Privilégios e Acesso Administrativo Padrão (Admin / UAC / Root)** | Garantir que o técnico (controlador) possua privilégios administrativos na máquina remota para instalar softwares/serviços, alterar configurações do sistema operacional, acessar pastas/arquivos protegidos de sistema (inclusive na transferência de arquivos) e visualizar/interagir com prompts administrativos (como telas UAC no Windows). **Este deve ser o modo oferecido por padrão na conexão:** em máquinas instaladas como serviço, opera elevado nativamente; em sessões ad-hoc portáteis, o aceite padrão aciona a elevação (via aprovação local ou fornecimento de credenciais administrativas pelo técnico), reiniciando/promovendo o agente e retomando automaticamente a mesma sessão sem fricção. Caso a elevação não seja possível ou concedida, deve permitir fallback explícito para sessão sem privilégios, sinalizando a limitação ao técnico com opção de **Solicitar Elevação** a qualquer momento. | P0 |

### 5.2. Acesso Assistido (Ad-Hoc)

| ID | Requisito | Descrição Funcional e Critérios de Aceitação | Prioridade |
| :--- | :--- | :--- | :---: |
| **RF-06** | **Solicitação de Conexão por ID** | O controlador deve poder informar o ID da máquina remota e iniciar uma solicitação de conexão assistida. O sistema deve fornecer feedback claro dos estados: *Localizando dispositivo*, *Aguardando aceite do usuário*, *Recusado*, *Tempo esgotado* ou *Dispositivo offline*. | P0 |
| **RF-07** | **Consentimento Explícito (Aceite/Recusa)** | Nenhuma sessão assistida pode iniciar sem ação afirmativa do usuário local. A janela de solicitação deve trazer foco visual, exibir o nome/ID do solicitante e oferecer botões claros de **Aceitar** e **Recusar**. | P0 |
| **RF-08** | **Permissões Granulares na Sessão Assistida** | Antes de aceitar e durante a sessão ativa, o usuário assistido deve poder habilitar ou revogar permissões específicas: (1) Controle de mouse e teclado, (2) Sincronização de área de transferência e (3) Transferência de arquivos. | P0 |
| **RF-09** | **Controle Soberano e Encerramento Imediato** | Durante toda a sessão assistida, deve existir um indicador visual persistente e discreto na máquina controlada mostrando que o acesso está ativo e oferecendo um botão de 1 clique para **Encerrar Sessão** imediatamente. | P0 |
| **RF-10** | **Timeout de Solicitação** | Caso o usuário assistido não responda à solicitação de conexão dentro de um intervalo configurável (padrão sugerido: 120 segundos), a solicitação deve expirar automaticamente e notificar ambas as pontas. | P1 |

### 5.3. Acesso Não Assistido (Unattended Access)

| ID | Requisito | Descrição Funcional e Critérios de Aceitação | Prioridade |
| :--- | :--- | :--- | :---: |
| **RF-11** | **Configuração de Senha Fixa** | Tanto em dispositivos instalados quanto em modo portátil (quando explicitamente habilitado pelo usuário), deve ser possível ativar o acesso não assistido definindo uma senha fixa sujeita a critérios mínimos de segurança (comprimento e complexidade). | P0 |
| **RF-12** | **Autenticação Direta sem Intervenção Local** | Ao conectar-se a um ID com acesso não assistido habilitado, o técnico pode optar por autenticar-se com a senha configurada e iniciar a sessão imediatamente, mesmo sem ninguém diante da máquina remota. | P0 |
| **RF-13** | **Disponibilidade Pré-Login e Tela Bloqueada** | No modo instalado como serviço, o dispositivo deve permanecer acessível mesmo quando a estação estiver na tela de bloqueio ou na tela de login do sistema operacional (sem sessão de usuário aberta). | P0 |
| **RF-14** | **Proteção Contra Força Bruta e Revogação** | Tentativas consecutivas falhas de senha devem aplicar atraso progressivo ou bloqueio temporário. O administrador local deve poder alterar a senha ou desabilitar o acesso não assistido a qualquer momento, invalidando credenciais salvas anteriormente. | P0 |
| **RF-15** | **Perfil de Permissões do Acesso Não Assistido** | O administrador da máquina remota deve poder definir quais capacidades o acesso não assistido concede (ex.: controle completo, apenas visualização, permitir transferência de arquivos e clipboard). | P1 |

### 5.4. Controle Remoto de Tela e Periféricos

| ID | Requisito | Descrição Funcional e Critérios de Aceitação | Prioridade |
| :--- | :--- | :--- | :---: |
| **RF-16** | **Transmissão de Tela em Tempo Real** | Capturar e exibir a tela da máquina remota com baixa latência, atualizando dinamicamente conforme alterações visuais e adaptando-se às condições de rede disponíveis. | P0 |
| **RF-17** | **Controle de Mouse e Teclado Multiplataforma** | Transmitir eventos de ponteiro (movimento, cliques esquerdo/direito/meio, duplo clique, arrastar, scroll vertical/horizontal) e teclado, garantindo tradução coerente de teclas modificadoras e layouts entre Windows, macOS e Linux (incluindo acentuação ABNT2 e mapeamento `Ctrl`/`Cmd`). | P0 |
| **RF-18** | **Suporte a Múltiplos Monitores** | Quando a máquina remota possuir mais de um monitor, o técnico deve conseguir identificar todos os monitores disponíveis e alternar rapidamente entre monitores individuais. | P0 |
| **RF-19** | **Modos de Escala e Visualização** | Permitir ao técnico alternar entre: *Ajustar à janela* (proporcional), *Tamanho original (1:1)* com rolagem e *Modo Tela Cheia*. | P0 |
| **RF-20** | **Modos de Qualidade vs. Fluidez** | Permitir ao técnico escolher entre perfis de transmissão: *Automático/Balanceado* (padrão), *Melhor Qualidade Visual* (para leitura de textos finos/interfaces detalhadas) e *Melhor Velocidade* (para conexões lentas/instáveis). | P0 |
| **RF-21** | **Exibição do Cursor Remoto** | O técnico deve conseguir visualizar com precisão o formato e a posição do cursor na máquina remota, evitando ambiguidade quando houver movimento simultâneo ou atraso de rede. | P1 |
| **RF-22** | **Múltiplas Sessões Simultâneas** | Um técnico deve conseguir manter múltiplas sessões remotas abertas simultaneamente (organizadas em abas ou janelas separadas) para atender mais de um incidente ou consultar um servidor enquanto apoia um usuário. | P1 |
| **RF-23** | **Modo Somente Visualização (View-Only)** | Permitir ao técnico alternar temporariamente para modo somente leitura (sem enviar cliques ou digitação acidentais) ou conectar-se já nesse modo para acompanhamento/treinamento. | P1 |
| **RF-24** | **Envio de Atalhos Especiais do Sistema** | Fornecer menu/botões rápidos na barra da sessão para enviar combinações interceptadas pelo SO local do técnico (ex.: `Ctrl+Alt+Del` em máquinas Windows instaladas como serviço, `Alt+Tab`, `Win/Cmd`). | P1 |

### 5.5. Transferência de Arquivos

| ID | Requisito | Descrição Funcional e Critérios de Aceitação | Prioridade |
| :--- | :--- | :--- | :---: |
| **RF-25** | **Gerenciador de Arquivos Bidirecional** | Disponibilizar interface de navegação em painel duplo (arquivos locais ↔ arquivos remotos) permitindo envio (upload) e coleta (download) de arquivos individuais, múltiplos arquivos e pastas completas. | P0 |
| **RF-26** | **Acesso ao Modo Arquivos (Integrado e Direto)** | Permitir abrir a transferência de arquivos tanto a partir de uma sessão de tela já ativa quanto diretamente a partir da tela inicial (conexão focada em transferência de arquivos sem precisar abrir o streaming de vídeo, respeitando o mesmo fluxo de aceite ou senha não assistida). | P1 |
| **RF-27** | **Acompanhamento e Controle da Transferência** | Exibir barra de progresso por arquivo e total, tamanho, velocidade estimada, status de conclusão/erro e ações para **Cancelar** transferências em andamento. | P0 |
| **RF-28** | **Tratamento de Conflitos e Operações Básicas** | Ao transferir arquivos que já existem no destino, o usuário deve poder escolher entre *Substituir*, *Ignorar* ou *Renomear* (com opção de aplicar a todos). O gerenciador também deve permitir criar pastas, renomear e excluir itens remotos (quando permitido). | P1 |
| **RF-29** | **Arrastar e Soltar (Drag & Drop)** | Permitir arrastar arquivos do gerenciador de arquivos do sistema operacional local diretamente para a janela da sessão remota (ou vice-versa, quando suportado pelo SO) para iniciar transferência rápida. | P1 |

### 5.6. Sincronização de Área de Transferência (Clipboard)

| ID | Requisito | Descrição Funcional e Critérios de Aceitação | Prioridade |
| :--- | :--- | :--- | :---: |
| **RF-30** | **Sincronização Bidirecional de Texto** | Copiar texto em uma ponta (`Ctrl+C` / `Cmd+C`) deve disponibilizá-lo automaticamente para colagem (`Ctrl+V` / `Cmd+V`) na outra ponta durante a sessão ativa, respeitando a permissão de clipboard. | P0 |
| **RF-31** | **Controle Rápido de Ativação** | Ambas as pontas devem poder pausar ou desativar a sincronização de área de transferência rapidamente durante a sessão, prevenindo vazamento acidental de senhas ou dados copiados localmente. | P0 |
| **RF-32** | **Sincronização de Imagens/Arquivos via Clipboard** | Estender a sincronização do clipboard para suportar cópia/colagem de capturas de imagem e arquivos pequenos entre as pontas, com limite de tamanho seguro para não travar a sessão. | P1 |

### 5.7. Produtividade Essencial do Técnico

| ID | Requisito | Descrição Funcional e Critérios de Aceitação | Prioridade |
| :--- | :--- | :--- | :---: |
| **RF-33** | **Histórico Local de Conexões Recentes e Favoritos** | Armazenar localmente na máquina do técnico os últimos IDs conectados (com apelido editável) e permitir marcar dispositivos como **Favoritos** para reconexão ágil. | P1 |
| **RF-34** | **Barra de Ferramentas Não Intrusiva** | Durante a sessão remota, os controles do técnico (monitores, qualidade, escala, arquivos, clipboard, ações de sistema, encerrar) devem ficar acessíveis em uma barra compacta/retrátil que não obstrua a área de trabalho remota. | P0 |
| **RF-35** | **Captura de Tela Local (Screenshot)** | Permitir ao técnico salvar rapidamente uma imagem da tela remota em sua máquina local para registro em chamados técnicos. | P1 |

### 5.8. Recursos Avançados de Suporte (Fase 2 — Implementação Futura)

| ID | Requisito | Descrição Funcional e Critérios de Aceitação | Prioridade |
| :--- | :--- | :--- | :---: |
| **RF-36** | **Modo Privacidade (Privacy Screen)** | Permitir ao técnico ativar o escurecimento/ocultação do monitor físico da máquina remota e o bloqueio temporário de teclado/mouse locais ao digitar credenciais administrativas ou manipular informações confidenciais. Deve existir salvaguarda obrigatória: ao encerrar ou perder a conexão, a tela e os periféricos locais devem ser restaurados automaticamente. | F2 |
| **RF-37** | **Reinicialização Remota com Reconexão Automática** | Permitir acionar o reinício da máquina remota (modo normal e, quando suportado pelo SO, modo seguro com rede) a partir da barra de sessão, mantendo a sessão do técnico em estado de *Aguardando retorno do dispositivo* e reconectando automaticamente assim que o serviço remoto voltar online. | F2 |

---

## 6. Requisitos Não Funcionais (RNF)

### 6.1. Desempenho e Responsividade
* **RNF-01 — Tempo de Início do Executável Portátil:** O executável ad-hoc deve abrir e apresentar o ID pronto para conexão em até **5 segundos** em hardware corporativo padrão com conexão estável.
* **RNF-02 — Tempo de Estabelecimento de Sessão:** Após o aceite do usuário ou validação da senha não assistida, o primeiro quadro da tela remota deve aparecer em até **3 segundos** em condições normais de rede.
* **RNF-03 — Fluidez de Interação:** A latência percebida entre o movimento/clique do técnico e o retorno visual deve manter-se confortável para uso interativo contínuo, priorizando baixa latência sobre taxa de quadros fixa em conexões degradadas.
* **RNF-04 — Impacto Reduzido na Máquina Assistida:** A execução do aplicativo não deve degradar perceptivelmente o desempenho da máquina em atendimento (evitando consumo excessivo de CPU/memória que mascare ou agrave o problema diagnosticado).
* **RNF-05 — Transferência de Arquivos Resiliente:** Transferências de arquivos grandes não devem congelar o controle de tela/teclado da sessão ativa (priorização de tráfego interativo sobre transferência em massa).

### 6.2. Segurança e Privacidade
* **RNF-06 — Criptografia Ponta a Ponta:** Todo o tráfego de sessão (vídeo, eventos de entrada, área de transferência e arquivos) deve ser criptografado de ponta a ponta entre as duas aplicações locais.
* **RNF-07 — Isolamento da Camada de Nuvem:** O ambiente em nuvem deve processar apenas metadados mínimos necessários para descoberta, autenticação de sessão e roteamento/retransmissão opaca, nunca tendo acesso em texto claro ao conteúdo da sessão.
* **RNF-08 — Proteção de Credenciais Locais:** Senhas de acesso não assistido nunca devem ser armazenadas em texto puro. Caso o técnico opte por memorizar senhas de máquinas gerenciadas, estas devem ser protegidas utilizando mecanismos seguros do sistema operacional local.
* **RNF-10 — Sem Acesso Silencioso Indevido:** Em sessões assistidas, é proibido ocultar o estado de conexão ativa do usuário local. O modo privacidade (Fase 2) só poderá ser permitido mediante política/configuração explícita em máquinas autorizadas.

### 6.3. Compatibilidade e Experiência Multiplataforma
* **RNF-11 — Paridade Funcional Desktop:** As funcionalidades do MVP devem operar com suporte completo e testado desde o início em **Windows** e **Linux** (principais distribuições desktop), mantendo compatibilidade arquitetural para **macOS**.
* **RNF-12 — Orientação Guiada para Permissões do SO:** Quando o sistema operacional exigir autorizações específicas para captura de tela ou controle de entrada (ex.: permissões de *Gravação de Tela* e *Acessibilidade* no macOS, ou confirmações de sessão gráfica no Linux), o aplicativo deve detectar a ausência de permissão e guiar o usuário passo a passo com instruções claras em português e atalho direto para a configuração do sistema.
* **RNF-13 — Tamanho Enxuto do Artefato Portátil:** O executável portátil para suporte ad-hoc deve ser leve o suficiente para download quase instantâneo (meta de produto: tamanho enxuto, idealmente na casa de poucos megabytes) para facilitar o envio em atendimentos emergenciais.

### 6.4. Confiabilidade e Operação em Redes Corporativas
* **RNF-14 — Travessia Transparente de NAT e Firewalls:** O produto deve operar de forma transparente atrás de redes domésticas, Wi-Fi corporativo, NAT restritivo e proxies padrão, sem exigir configurações de rede pelo usuário assistido.
* **RNF-15 — Recuperação de Microquedas:** Em caso de oscilação breve de internet em qualquer uma das pontas, a sessão deve tentar reconectar automaticamente por uma janela curta antes de encerrar definitivamente, informando o status ao usuário.
* **RNF-16 — Fail-Safe de Periféricos e Tela:** Em caso de queda abrupta ou encerramento inesperado do controlador, a máquina controlada deve liberar imediatamente quaisquer teclas pressionadas (evitando teclas "presas"), restaurar a entrada local e encerrar o estado de sessão ativa.

### 6.5. Usabilidade (UX) e Manutenibilidade
* **RNF-17 — Simplicidade da Tela Inicial:** A janela principal deve apresentar duas áreas inequívocas: **"Receber Suporte (Este Dispositivo)"** (com ID grande e botão de copiar) e **"Prestar Suporte (Conectar a Outro Dispositivo)"** (campo para digitar ID + lista de recentes/favoritos).
* **RNF-18 — Idioma:** Interface completa em **Português do Brasil (pt-BR)** desde o MVP, estruturada para suportar internacionalização futura se necessário.
* **RNF-19 — Diagnóstico e Logs Operacionais:** Gerar logs locais rotacionados para diagnóstico de falhas de conexão e desempenho, com política estrita de não registrar senhas, conteúdo de clipboard ou dados pessoais desnecessários.
* **RNF-20 — Compatibilidade e Atualização:** O aplicativo deve alertar quando houver versão obrigatória incompatível com o serviço de nuvem e oferecer atualização simplificada para instalações permanentes.

---

## 7. Regras de Negócio (RN)

* **RN-01 — Prioridade do Usuário Local na Sessão Assistida:** Em qualquer atendimento ad-hoc, o comando de encerramento acionado pelo usuário assistido tem prioridade absoluta e imediata sobre qualquer ação do técnico.
* **RN-02 — Independência do Modo Portátil:** O uso do C-Connect em modo portátil nunca deve alterar configurações permanentes do sistema operacional, instalar serviços silenciosamente ou habilitar acesso não assistido sem ação explícita do usuário (**Se não estiver com acesso completo**). A persistência em modo portátil limita-se à identidade única do dispositivo (`DeviceId` e chaves locais) e a configurações explicitamente habilitadas pelo usuário (como senha de acesso não assistido).
* **RN-03 — Bloqueio de Acesso Não Assistido por Padrão:** Tanto no modo instalado quanto no modo portátil, o acesso não assistido deve vir **desabilitado por padrão** até que o usuário/administrador configure explicitamente uma senha válida.
* **RN-04 — Permissões Dinâmicas em Tempo Real:** Se o usuário assistido revogar uma permissão durante a sessão (ex.: desmarcar *Transferência de Arquivos* ou *Controle de Teclado/Mouse*), a restrição deve entrar em vigor imediatamente, interrompendo eventuais transferências em curso e passando o técnico para modo somente visualização quando o controle de entrada for revogado.
* **RN-05 — Prevalência de Política de Segurança:** Se uma máquina estiver configurada para aceitar apenas conexões autorizadas ou somente modo visualização, o solicitante não pode elevar suas próprias permissões unilateralmente.
* **RN-06 — Política de Encerramento por Inatividade (Configurável):** Sessões não assistidas podem opcionalmente suportar timeout por inatividade prolongada para reduzir a superfície de exposição em servidores críticos (**Desativado por padrão**).
* **RN-07 — Acesso Elevado como Padrão e Fallback Transparente:** Toda solicitação de suporte deve oferecer o modo com privilégios administrativos como padrão para garantir capacidade plena de manutenção (instalação de softwares/serviços, configurações do SO e acesso a diretórios de sistema). Caso a elevação seja recusada ou indisponível no momento, o aplicativo deve permitir fallback para sessão de usuário comum, exibindo ao técnico um indicador claro de que a sessão não está elevada.

---

## 8. Riscos de Produto, Premissas e Restrições

### 8.1. Premissas
1. As máquinas atendidas possuem acesso básico à internet (saída padrão) para alcançar o ambiente de coordenação em nuvem.
2. Os usuários ad-hoc possuem permissão mínima no sistema operacional para baixar e executar o binário portátil fornecido pela equipe de suporte.
3. O Técnico (Controlador) pode precisar instalar software/serviços, alterar configurações do SO e ter acesso pastas/arquivos de sistema que exigem direitos administrativos. Isso precisa ser garantido.

### 8.2. Matriz de Riscos de Produto

| Risco | Impacto | Probabilidade | Mitigação sob a Ótica de Produto |
| :--- | :---: | :---: | :--- |
| **Fricção de permissões no macOS e Linux moderno** (bloqueio de captura de tela/input sem aprovação do SO) | Alto | Alta | Criar fluxo de onboarding visual assistido no primeiro uso ad-hoc que abre diretamente a tela de permissões do sistema com passo a passo ilustrado. |
| **Alertas de antivírus / SmartScreen / Gatekeeper** no executável portátil proprietário | Alto | Alta | Prever no processo de distribuição a assinatura digital oficial dos executáveis por plataforma e distribuição via canal/portal oficial confiável da organização. |
| **Restrição de UAC / elevação administrativa em contas sem privilégio no modo portátil** (usuário final padrão não consegue aprovar elevação local sem credencial de administrador) | Alto | Alta | Implementar o **RF-38 (P0)** já no MVP oferecendo conexão elevada por padrão, com suporte para o técnico fornecer credenciais administrativas e retomar a sessão elevada automaticamente, além de fallback transparente para sessão restrita quando não houver credencial disponível. |
| **Redes corporativas com bloqueio total de conexões diretas** aumentando tráfego na nuvem | Médio | Média | Prever dimensionamento e políticas de controle de banda/qualidade adaptativa para o canal de retransmissão em nuvem. |
| **Uso indevido da infraestrutura por terceiros** caso o executável vaze externamente | Médio | Média | No MVP, mitigar com rate limiting, tickets de relay assinados de curta duração e proteção contra força bruta; autenticação organizacional dedicada permanece fora da v1.0 para evitar complexidade prematura, podendo ser avaliada em evoluções futuras. |

---

## 9. Roadmap de Entregas e Critérios de Sucesso

### 9.1. Fases Sugeridas

| Fase | Foco Principal | Entregáveis de Produto |
| :--- | :--- | :--- |
| **Fase 1 (MVP — Release 1.0)** | Núcleo de suporte remoto confiável e ágil | Executável portátil ad-hoc + modo instalado (Win/macOS/Linux); Elevação de privilégios (Admin/UAC/Root) oferecida como modo padrão de conexão (**RF-38**); ID único e nuvem de descoberta/intermediação; Acesso assistido com aceite e permissões granulares; Acesso não assistido com senha; Controle remoto multi-monitor com ajuste de qualidade; Transferência de arquivos bidirecional; Sincronização de clipboard; Recentes/favoritos locais. |
| **Fase 2 (Recursos Avançados)** | Paridade com cenários avançados de TI | Modo Privacidade (escurecer tela + bloqueio local com fail-safe); Reinicialização remota com reconexão automática. |
| **Fase 3 (Evolução Opcional)** | Escala operacional e governança *(se houver demanda)* | Catálogo centralizado de dispositivos; Chat integrado e ponteiro/anotação na tela; Logs centralizados de auditoria e gravação opcional de sessões. |

### 9.2. Métricas de Sucesso (KPIs)
* **Tempo até o Primeiro Atendimento Ad-Hoc:** ≥ 90% dos novos usuários assistidos conseguem abrir o app e conceder acesso em **menos de 60 segundos**.
* **Taxa de Sucesso de Conexão:** ≥ 98% das tentativas de conexão com dispositivos online estabelecem sessão na primeira tentativa (incluindo fallback via nuvem).
* **Estabilidade de Sessão:** < 2% de sessões encerradas por falha inesperada do aplicativo.
* **Adoção Interna:** Substituição gradual das ferramentas pagas de terceiros nos atendimentos rotineiros da equipe de suporte, com alta satisfação reportada pelos técnicos (pesquisa interna recorrente).
* **Eficiência de Transferência:** Redução da necessidade de canais paralelos (e-mail, mensageiros, compartilhamentos temporários) para envio de arquivos durante chamados.

---

## 10. Próximos Passos Recomendados

1. **Validação deste PRD:** revisar e confirmar prioridades (P0 vs. P1), limites de escopo e regras de negócio com os stakeholders de suporte e TI.
2. **Design de Experiência (UX / Wireframes):** prototipar as 4 telas críticas do produto antes do desenvolvimento:
   * Tela Inicial Unificada (Receber vs. Conectar);
   * Modal de Aceite Ad-Hoc e Permissões;
   * Janela de Sessão Remota e Barra Retrátil do Técnico;
   * Gerenciador de Transferência de Arquivos.
3. **Documento de Arquitetura Técnica (HLD / ADRs):** após aprovação do PRD, iniciar a definição técnica (linguagem, protocolos de mídia/transporte, estratégia de travessia de NAT/relay em nuvem, empacotamento por SO e assinatura digital).
