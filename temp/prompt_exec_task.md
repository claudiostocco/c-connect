Desenvolvimento seguindo o `plan.md`.

## Contexto
- Siga as instruções do `AGENTS.md` em todo o trabalho.
- Use `prd.md` e `spec.md` como fontes de verdade para requisitos. Se o plano divergir deles, pare e me avise.

## Escopo desta sessão
Implemente apenas a próxima **Fase** do `plan.md`. Não avance para a próxima fase sem minha aprovação.

## Como trabalhar
1. Releia a Fase a ser implementada e confirme em poucas linhas o que vai implementar e em que ordem.
2. Execute uma tarefa por vez, respeitando as dependências entre elas.
3. Para cada tarefa:
   - escreva os testes junto com o código (ou antes, quando fizer sentido);
   - rode `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings` e `cargo test`;
   - corrija todos os erros e warnings antes de seguir; não silencie lints com `#[allow(...)]` sem justificativa em comentário;
   - marque a tarefa como concluída (`- [x]`) no `plan.md`;
   - faça um commit pequeno com mensagem descritiva no padrão do projeto.
4. Se encontrar ambiguidade, um requisito impossível ou a necessidade de mudar o design, pare e me pergunte. Não improvise decisões de arquitetura, API pública ou novas dependências.
5. Se descobrir algo que o plano não previa, registre em uma seção "Notas de implementação" no `plan.md`.

## Ao final da fase
Apresente um resumo com:
- tarefas concluídas e commits feitos;
- resultado final de fmt, clippy e testes;
- desvios em relação ao plano e o motivo;
- pontos de atenção ou dívidas técnicas;
- o que a próxima Fase vai exigir.

Depois, aguarde minha revisão.