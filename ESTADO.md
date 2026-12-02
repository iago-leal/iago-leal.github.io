# Quadro do portfolio-iago

O portfolio-iago é a página pública que mostra os sistemas de Iago Leal em produção, feita em Rust com Iced e compilada para WebAssembly. A fundação está pronta: a página abre no navegador com nome, apresentação e troca de tema, e as checagens rodam no pré-commit e na CI. Falta o conteúdo, que vem do levantamento dos repositórios.

## Próximos passos

- depois | segundo momento | Levantar o que está em produção | varrer os repositórios do GitHub e separar públicos de privados
- depois | após o levantamento | Vitrines dos privados | no molde das do planejador de residência e do doctorOS
- depois | a decidir | Hospedagem da página | onde publicar o `dist/` e com qual domínio

## Depende de você

## Em andamento

## Falta entregar

### Conteúdo do portfólio
A página tem só o esqueleto. Cada sistema em produção entra com nome, o que faz, onde roda e, se o código for público, o link.

### Hospedagem
Nenhuma escolhida. O Trunk gera a página estática em `dist/`, que pode ir para qualquer hospedagem de arquivos estáticos.

## Versões

- Rust 1.95.0 (`rust-toolchain.toml`), Iced 0.14, Trunk 0.22, edição 2024.
