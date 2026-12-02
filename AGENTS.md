# portfolio-iago

Portfólio público de Iago Leal: uma página que mostra os sistemas que ele já tem em produção.
A página é HTML e CSS puros, em `site/`; o Rust é a linguagem das ferramentas do projeto, a
começar pela conferência automática da página.

Este arquivo guarda só o que é imutável no projeto. Estado, andamento e pendências vivem no
`ESTADO.md`; o motivo de cada escolha, em `docs/decisoes/`.

## Onde fica a memória

| Camada | Arquivo | Muda? | Quando ler |
|---|---|---|---|
| Constituição | `AGENTS.md` | Raramente, só por decisão registrada | Sempre |
| Estado | `ESTADO.md` | A cada tarefa | No início de cada sessão |
| Decisões | `docs/decisoes/NNNN-*.md` | Nunca; cresce por acréscimo | Antes de propor desfazer ou mudar algo estabelecido |

## Regras

1. **HTML e CSS puros na página.** O que vai ao navegador é HTML e CSS escritos à mão, sem
   JavaScript e sem framework. O único `<script>` aceito é o de dados estruturados
   (`application/ld+json`). Toda ferramenta do projeto é escrita em Rust.
2. **HTML semântico.** Cada elemento diz o que o conteúdo é (`header`, `nav`, `main`,
   `section`, `article`, `footer`), com um só `h1` e títulos que descem um nível por vez. Não
   se usa `div` nem `span`. A conferência em `src/semantica.rs` cobra essas regras.
3. **CSS por variáveis e flexível.** Cores, espaços, tamanhos de tipo e medidas de leiaute
   nascem como variáveis em `:root`, e o resto da folha os usa por `var()`. Cor literal fora de
   `:root` e variável usada sem definição são recusadas por `src/variaveis.rs`. O reset vem em `reset.css`, antes da
   folha principal, e a ordem das camadas (`@layer`) é declarada nele. O leiaute usa grid,
   flexbox e unidades de viewport, sem largura fixa que quebre em tela pequena.
4. **Toda mudança entra por pull request.** Ninguém, humano ou agente, envia commit direto
   para `main`. Cada mudança nasce num ramo, abre um PR e só entra com a CI verde.
5. **Uma verificação só.** `scripts/verificar.sh` é a única definição das checagens: o gancho
   de pré-commit roda o modo rápido, e a CI roda o modo `completo`. Checagem nova entra no
   script, nunca só num dos lados. O gancho não se pula com `--no-verify`.
6. **Repositório público.** Aqui não entra código de projeto privado, segredo, credencial nem
   dado pessoal de terceiros. Projeto privado aparece só por vitrine: apresentação, telas e
   arquitetura, sem o código-fonte.
7. **Estado.** Ao fim de cada tarefa, atualize o `ESTADO.md`. Nada que mude com o tempo entra
   neste arquivo.
8. **Decisões.** Um arquivo em `docs/decisoes/` não se edita depois de commitado. Para mudar de
   rumo, crie uma decisão nova que cite a anterior como substituída. Toda mudança neste
   `AGENTS.md` nasce de uma decisão registrada.
9. **Idioma.** Textos da página, documentação, mensagens de commit e nomes do domínio no código
   ficam em português do Brasil.
