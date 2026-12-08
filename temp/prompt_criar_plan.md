Leia com atenção os arquivos `prd.md` e `spec.md` na raiz do projeto. Com base neles, crie um arquivo `plan.md` com o plano de implementação.

## Antes de escrever
- Se houver contradições entre o PRD e a spec, ou requisitos ambíguos, liste-os e me pergunte antes de criar o plano. Não invente requisitos.

## Estrutura do plan.md
1. **Resumo**: objetivo da entrega em 3 a 5 linhas, com referência às seções do PRD e da spec.
2. **Decisões técnicas**: arquitetura, crates externas (com justificativa), estratégia de tratamento de erros, uso de async/concorrência e qualquer uso de `unsafe` (justificado ou evitado).
3. **Fases e tarefas**: divida em fases incrementais, cada uma entregando algo compilável e testável. Para cada tarefa, informe:
   - descrição curta e o requisito do PRD/spec que ela atende;
   - arquivos e módulos afetados;
   - dependências de outras tarefas;
   - critério de aceite verificável.
4. **Estratégia de testes**: testes unitários, de integração e, quando fizer sentido, property-based ou benchmarks.
5. **Portões de qualidade**: cada fase só é concluída quando passar em `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` e `cargo test`.
6. **Riscos e pontos em aberto**: o que pode dar errado e o que ainda depende de decisão.
7. **Rastreabilidade**: tabela relacionando cada requisito do PRD/spec às tarefas que o cobrem, para garantir que nada ficou de fora.

## Regras
- Use checkboxes (`- [ ]`) nas tarefas para acompanhar o progresso.
- Tarefas pequenas o bastante para serem feitas em um único commit.
- Não escreva código de implementação no plano, apenas assinaturas de tipos ou traits quando ajudarem a esclarecer o design.
- Ao terminar, mostre um resumo do plano e aguarde minha aprovação antes de implementar qualquer coisa.