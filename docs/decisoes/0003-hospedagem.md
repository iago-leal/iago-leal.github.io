# 0003 — Hospedagem no GitHub Pages, com domínio próprio

Data: 2026-12-02

## Contexto

O portfólio precisa ser o mais visível possível: para quem procura Iago Leal e para quem
passa por acaso, pela busca ou por um link compartilhado. Estavam em jogo um subdomínio do
Ánago Dados e o GitHub Pages.

## Decisão

- A página é publicada pelo GitHub Pages, a partir da pasta `site/`, pelo workflow
  `.github/workflows/publicar.yml`, a cada mudança que entra no `main`.
- O endereço definitivo será um domínio próprio com o nome de Iago, apontado para o GitHub
  Pages. Até ele ser registrado, a página responde em `iago-leal.github.io/portfolio-iago/`,
  e o GitHub redireciona esse endereço para o domínio quando este for configurado.
- O subdomínio do Ánago Dados foi descartado: o endereço não diria de quem é a página e
  prenderia o portfólio à vida de outra marca.

## Consequências

- Os caminhos da página são relativos (`css/estilo.css`, não `/css/estilo.css`), para
  funcionarem tanto na subpasta do `github.io` quanto na raiz do domínio.
- O `sitemap.xml`, o `robots.txt` e a URL canônica esperam o domínio, para nascerem com o
  endereço definitivo.
