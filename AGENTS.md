# portfolio-iago

Portfólio público de Iago Leal: uma página que mostra os sistemas que ele já tem em produção.
A página é escrita em Rust puro, desenhada com Iced e compilada para WebAssembly; serve também
de bancada para experimentos de interface.

Este arquivo guarda só o que é imutável no projeto. Estado, andamento e pendências vivem no
`ESTADO.md`; o motivo de cada escolha, em `docs/decisoes/`.

## Onde fica a memória

| Camada | Arquivo | Muda? | Quando ler |
|---|---|---|---|
| Constituição | `AGENTS.md` | Raramente, só por decisão registrada | Sempre |
| Estado | `ESTADO.md` | A cada tarefa | No início de cada sessão |
| Decisões | `docs/decisoes/NNNN-*.md` | Nunca; cresce por acréscimo | Antes de propor desfazer ou mudar algo estabelecido |

## Regras

1. **Rust puro.** Todo o código do projeto é Rust; a interface é feita com Iced e compilada
   para `wasm32-unknown-unknown` pelo Trunk. O único arquivo que não é Rust na página é o
   `index.html`, casca mínima que o Trunk exige. Nada de framework JavaScript ou TypeScript.
2. **Toda mudança entra por pull request.** Ninguém, humano ou agente, envia commit direto
   para `main`. Cada mudança nasce num ramo, abre um PR e só entra com a CI verde.
3. **Uma verificação só.** `scripts/verificar.sh` é a única definição das checagens: o gancho
   de pré-commit roda o modo rápido, e a CI roda o modo `completo`. Checagem nova entra no
   script, nunca só num dos lados. O gancho não se pula com `--no-verify`.
4. **Repositório público.** Aqui não entra código de projeto privado, segredo, credencial nem
   dado pessoal de terceiros. Projeto privado aparece só por vitrine: apresentação, telas e
   arquitetura, sem o código-fonte.
5. **Estado.** Ao fim de cada tarefa, atualize o `ESTADO.md`. Nada que mude com o tempo entra
   neste arquivo.
6. **Decisões.** Um arquivo em `docs/decisoes/` não se edita depois de commitado. Para mudar de
   rumo, crie uma decisão nova que cite a anterior como substituída. Toda mudança neste
   `AGENTS.md` nasce de uma decisão registrada.
7. **Idioma.** Textos da página, documentação, mensagens de commit e nomes do domínio no código
   ficam em português do Brasil.
