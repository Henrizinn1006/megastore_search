Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore
Descricao do Projeto

Este projeto consiste na implementação de um sistema de busca otimizado para um catálogo de produtos de e-commerce, desenvolvido na linguagem Rust.

A solução foi projetada para lidar com grandes volumes de dados, oferecendo buscas rápidas, relevantes e escaláveis, além de um sistema de recomendação de produtos baseado em grafos.

O sistema simula o comportamento de plataformas como Amazon e Mercado Livre, permitindo:

Busca por palavras-chave
Sugestões automáticas (autocomplete)
Filtros por categoria e marca
Recomendação de produtos relacionados
Tecnologias Utilizadas
Rust (linguagem principal)
std::collections::HashMap → indexação eficiente
Estruturas de dados:
Tabelas Hash
Grafos
Testes com cargo test
Como Executar o Projeto
Pré-requisitos
Rust instalado: https://rustup.rs/
Passos
# Entrar na pasta do projeto
cd megastore_search

# Rodar o sistema
cargo run
Como Executar os Testes
cargo test
Como Utilizar

Após rodar o sistema:

Digite um termo de busca no terminal:
notebook
mouse
smartphone
fone
O sistema irá:
Mostrar sugestões (autocomplete)
Retornar resultados ordenados por relevância
Exibir recomendações relacionadas
Para sair:
sair
Arquitetura do Sistema

O projeto está organizado em módulos:

src/
├── main.rs        → Interface do usuário (CLI)
├── models.rs      → Estrutura de dados (Product)
├── index.rs       → Indexação com HashMap
├── search.rs      → Lógica de busca e ranking
├── graph.rs       → Sistema de recomendação (grafo)
├── data.rs        → Dados simulados
Estruturas de Dados e Algoritmos
HashMap (Tabela Hash)

Utilizado para:

Indexação de produtos
Busca rápida (complexidade média O(1))

Exemplo:

HashMap<String, Vec<u32>>
Tokenizacao e Normalizacao
Remove acentos
Converte para minúsculo
Permite buscas mais flexíveis
Algoritmo de Busca (Ranking)

Sistema de pontuação:

Nome do produto → peso alto (+5)
Marca → peso médio (+3)
Categoria → peso baixo (+1)

Resultados são ordenados por relevância.

Grafos (Recomendacao)

Produtos são conectados por:

Mesma categoria
Mesma marca

Cada conexão possui um score, permitindo recomendar produtos mais relevantes.

Desempenho e Escalabilidade
Uso de HashMap garante buscas rápidas
Evita busca sequencial em grandes listas
Estrutura escalável para milhões de produtos
Baixo custo de memória e alta performance (Rust)
Funcionalidades Implementadas

✔ Busca por palavra-chave
✔ Autocomplete
✔ Filtro por categoria
✔ Ranking de relevância
✔ Sistema de recomendação (grafo)
✔ Interface interativa (CLI)
✔ Testes automatizados

Testes

Foram implementados testes para garantir:

Busca correta de produtos
Funcionamento dos filtros
Sistema de recomendação
Consideracoes Finais

Este projeto demonstra como o uso adequado de estruturas de dados eficientes e boas práticas em Rust pode resolver problemas reais de performance em sistemas de grande escala.

A solução proposta melhora significativamente:

Tempo de resposta
Precisão dos resultados
Experiência do usuário
Autor

Projeto desenvolvido para a disciplina de
Data Structures Strategy and Implementation

Licenca

Uso acadêmico.