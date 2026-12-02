# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

- **Quem contrata sistema:** clínica, empresa ou gestor que precisa de um sistema com IA feito sob medida
  e procura quem o construa e o leve até a produção.
- **Recrutador de tecnologia:** empresa de software ou de saúde digital que avalia Iago para uma vaga ou
  consultoria e quer ver, rápido, trabalho real em produção.

Os dois chegam em busca de prova: querem saber se ele entrega, o que já está no ar e como falar com ele.

## Product Purpose

Portfólio público de Iago Leal, médico de família e comunidade e estudante de engenharia de software.
Mostra os sistemas que ele já tem em produção, a maioria com IA embarcada. O sucesso é o visitante
**entrar em contato** para encomendar um sistema ou propor trabalho.

## Positioning

Um médico que conhece por dentro o consultório, o plantão e a perícia, e que escreve e opera ele mesmo os
sistemas, do problema clínico à produção. Os projetos são reais e estão no ar, não são exercícios.

## Operating Context

- O visitante chega pelo GitHub (`github.com/iago-leal`), por indicação ou pela busca do Google; a página
  precisa ser encontrável e legível pelos robôs.
- Cada projeto privado aparece só por vitrine (apresentação, telas e arquitetura em repositório próprio),
  nunca pelo código; projetos abertos e canais ligam direto ao destino.

## Capabilities and Constraints

- HTML e CSS puros, escritos à mão, sem JavaScript; o único `<script>` é o de dados estruturados.
- HTML semântico, sem `div` nem `span`; CSS por variáveis em `:root`, com reset e camadas. Tudo isso é
  conferido por ferramentas em Rust (`scripts/verificar.sh`), no pré-commit e na CI.
- Hospedagem no GitHub Pages, em `iago-leal.github.io`; domínio próprio adiado.
- Repositório público: nada de dado pessoal de terceiros, segredo nem código privado.
- **Em aberto:** o canal de contato que a página vai oferecer (e-mail, LinkedIn ou outro). Hoje a página
  não tem nenhum, e não se inventa um.

## Brand Commitments

- Textos em português do Brasil, em registro formal.
- Nada visual é fixo: retrato, pixel art, cores e tipografia podem mudar no redesenho, desde que os
  projetos e os fatos continuem verdadeiros.

## Evidence on Hand

- 9 projetos em produção (5 com IA embarcada), 1 em desenvolvimento e 1 aberto, descritos em
  `site/index.html`; vitrines públicas no GitHub para Portal Medicina Leal, Nosso Bolso, Painel de uma
  mineradora e Planejador de residência; canais no YouTube do Carcará Editorial e do Ouvidor.
- Retrato dividido entre foto e pixel art em `site/img/retrato.webp`.
- Não há depoimentos, clientes citáveis, números de uso nem preços: não devem ser inventados.

## Product Principles

1. Prova antes de promessa: cada afirmação aponta para algo que está no ar.
2. Privacidade como ofício: nenhum paciente, cliente ou dado sensível aparece, nem por acidente.
3. O caminho até o contato é curto e evidente.
4. A dupla formação é o diferencial, e a página a torna legível em segundos.

## Accessibility & Inclusion

Lighthouse com 100 em acessibilidade como piso; tema claro e escuro; respeito a `prefers-reduced-motion`.
