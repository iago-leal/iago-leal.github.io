# 0004 — Página na raiz de iago-leal.github.io

Data: 2026-12-02
Substitui, da decisão 0003, o endereço provisório `iago-leal.github.io/portfolio-iago/`.

## Contexto

O GitHub Pages serve na raiz da conta (`iago-leal.github.io`) só o repositório que tem
exatamente esse nome. Com o repositório chamado `portfolio-iago`, a página ficava numa
subpasta, com um endereço mais longo para lembrar, digitar e pôr numa bio. O domínio próprio
ficou adiado.

## Decisão

- O repositório passa a se chamar `iago-leal.github.io`, e a página responde na raiz,
  `https://iago-leal.github.io/`.
- O nome do projeto, do crate e da pasta no Mac continua `portfolio-iago`.

## Consequências

- O endereço antigo `iago-leal.github.io/portfolio-iago/` passa a dar 404. A troca foi feita
  minutos depois da primeira publicação, antes de qualquer indexação ou compartilhamento.
- Os links antigos do repositório (clone, PRs) são redirecionados pelo GitHub.
- Quando houver domínio próprio, ele aponta para este mesmo repositório, e o GitHub redireciona
  `iago-leal.github.io` para o domínio.
