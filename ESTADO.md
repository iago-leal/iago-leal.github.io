# Quadro do portfolio-iago

O portfolio-iago é a página pública que mostra os sistemas de Iago Leal em produção, feita em HTML e CSS puros e conferida por ferramentas em Rust. A fundação está pronta e no GitHub: a página tem cabeçalho, apresentação, seção dos projetos e rodapé, com tema claro e escuro conforme o sistema, e toda mudança passa por PR com a verificação automática. Falta o conteúdo, que vem do levantamento dos seus repositórios.

## Próximos passos

- você | quando quiser | Dar a largada no levantamento | dizer «pode levantar» para o agente varrer seus repositórios e separar o que está em produção
- você | quando puder | Escolher onde hospedar | onde a página vai morar e com qual endereço
- agora | próximo PR | Ícone, robots.txt e sitemap | os arquivos que o navegador e os buscadores procuram e ainda não existem
- depois | após o levantamento | Cartões dos projetos | um cartão por sistema em produção
- depois | após o levantamento | Vitrines dos privados | no molde das do planejador de residência e do doctorOS

## Depende de você

### Dar a largada no levantamento dos repositórios
selo: quando quiser
Dizer ao agente «pode levantar». Ele lê seus repositórios no GitHub, separa os que estão em produção e mostra a lista, dividida entre públicos e privados, para você escolher o que entra no portfólio.

### Escolher onde a página vai morar
selo: quando puder
A página é um punhado de arquivos prontos, que qualquer hospedagem de páginas estáticas serve (GitHub Pages ou Cloudflare Pages, por exemplo). Falta decidir qual e com que endereço; com isso, o agente prepara a publicação automática a cada PR aceito.

## Em andamento

### Quadro do projeto
selo: em andamento
Este painel, aberto no Maestri, que se atualiza a cada commit.

## Falta entregar

### Ícone, robots.txt e sitemap
O navegador procura o ícone da página e os buscadores procuram o robots.txt; hoje os dois dão «não encontrado». O sitemap ajuda o Google a achar a página.

### Conteúdo do portfólio
Cada sistema em produção entra com nome, o que faz, onde roda e, se o código for público, o link.

### Vitrines dos projetos privados
Para os sistemas de código fechado: apresentação, telas e arquitetura, sem o código, como foi feito no planejador de residência e no doctorOS.

### Publicação automática
Depois da escolha da hospedagem: cada PR aceito publica a página sozinho.

## Entregue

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
