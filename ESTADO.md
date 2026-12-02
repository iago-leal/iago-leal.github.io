# Quadro do portfolio-iago

O portfolio-iago é a página pública que mostra os sistemas de Iago Leal em produção, feita em HTML e CSS puros e conferida por ferramentas em Rust. A fundação está pronta e no ar, em iago-leal.github.io: a página tem cabeçalho, apresentação, seção dos projetos e rodapé, com tema claro e escuro conforme o sistema, e toda mudança passa por PR com a verificação automática. Falta o conteúdo, que vem do levantamento dos seus repositórios.

## Próximos passos

- você | quando quiser | Dar a largada no levantamento | dizer «pode levantar» para o agente varrer seus repositórios e separar o que está em produção
- agora | próximo PR | Ícone da página | os arquivos que o navegador e os buscadores procuram e ainda não existem
- depois | após o levantamento | Cartões dos projetos | um cartão por sistema em produção
- depois | após o levantamento | Vitrines dos privados | no molde das do planejador de residência e do doctorOS

## Depende de você

### Dar a largada no levantamento dos repositórios
selo: quando quiser
Dizer ao agente «pode levantar». Ele lê seus repositórios no GitHub, separa os que estão em produção e mostra a lista, dividida entre públicos e privados, para você escolher o que entra no portfólio.

## Em andamento

## Falta entregar

### Ícone, robots.txt e sitemap
O navegador procura o ícone da página e os buscadores procuram o robots.txt; hoje os dois dão «não encontrado». O sitemap ajuda o Google a achar a página; ele e o robots.txt esperam o domínio, para nascerem com o endereço definitivo.

### Conteúdo do portfólio
Cada sistema em produção entra com nome, o que faz, onde roda e, se o código for público, o link.

### Vitrines dos projetos privados
Para os sistemas de código fechado: apresentação, telas e arquitetura, sem o código, como foi feito no planejador de residência e no doctorOS.

### Domínio próprio
selo: adiado
Por decisão de 02/12/2026, a página fica no endereço do GitHub Pages por enquanto. Quando houver domínio: apontar o domínio para o GitHub Pages, ativar o HTTPS e gerar o sitemap e a URL canônica com o endereço definitivo.

## Entregue

### Endereço curto
selo: 02/12/2026
id: decisão 0004
O repositório passou a se chamar iago-leal.github.io, e a página responde na raiz: iago-leal.github.io. O endereço antigo, com /portfolio-iago, saiu do ar antes de alguém tê-lo visto.

### Página no ar
selo: 02/12/2026
id: PR #3
A página está publicada em iago-leal.github.io e volta ao ar sozinha a cada PR aceito.

### Quadro do projeto
selo: 02/12/2026
id: PR #2
Este painel, aberto no Maestri, que se atualiza a cada commit.

### Escolha da hospedagem
selo: 02/12/2026
id: decisão 0003
GitHub Pages, com um domínio próprio com o seu nome. O subdomínio do Ánago Dados ficou de fora porque o endereço não diria de quem é a página.

### Fundação no GitHub
selo: 02/12/2026
id: PR #1
Repositório público com o ramo principal protegido: só entra mudança por PR com a verificação verde. A verificação confere o HTML e o CSS, a formatação, o código em Rust e as licenças das dependências.

### Página em HTML e CSS puros
selo: 02/12/2026
Página semântica, sem JavaScript, com reset, variáveis e leiaute que se ajusta do celular ao computador. Na auditoria do Chrome (Lighthouse), tirou 100 em acessibilidade, boas práticas e SEO.

### Prévia no Maestri
selo: 02/12/2026
A página aberta no portal «Portfólio», ao lado do terminal, para acompanhar o que vai sendo construído.

<!-- commits:inicio -->
- 2026-12-02 · 1a1268e · Publicação no GitHub Pages a cada mudança no main
- 2026-12-02 · 3c28ec8 · Quadro do projeto: ESTADO.md no formato do painel e ganchos
<!-- commits:fim -->

