<h1 align="center">🔍 MegaStore Search</h1>
<p align="center">Motor de busca otimizado para catálogo de produtos — implementado em Rust</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white"/>
  <img src="https://img.shields.io/badge/Data%20Structures-HashMap%20%2B%20Grafos-orange?style=for-the-badge"/>
  <img src="https://img.shields.io/badge/Tests-cargo%20test-brightgreen?style=for-the-badge"/>
</p>

---

## 📌 Sobre o projeto

Sistema de busca para e-commerce desenvolvido como projeto acadêmico na disciplina de **Data Structures Strategy and Implementation** — UNIFECAF.

Simula o motor de busca de plataformas como Amazon e Mercado Livre, aplicando estruturas de dados eficientes para alta performance com grandes volumes de produtos.

---

## 🛠️ Estruturas de dados utilizadas

| Estrutura | Uso | Complexidade |
|-----------|-----|-------------|
| `HashMap<String, Vec<Product>>` | Índice invertido para busca | O(1) média |
| Grafo de adjacência | Recomendação de relacionados | O(E) |
| Tokenização + normalização | Busca sem acento, case-insensitive | O(t) |
| Ranking por score | Ordenação por relevância | O(k log k) |

---

## 📁 Estrutura do projeto

```
src/
├── main.rs      ← Interface CLI interativa
├── models.rs    ← Struct Product
├── index.rs     ← Indexação com HashMap invertido
├── search.rs    ← Lógica de busca + ranking
├── graph.rs     ← Sistema de recomendação com grafos
└── data.rs      ← Catálogo de produtos simulado
```

---

## ⚡ Como rodar

```bash
# Pré-requisito: https://rustup.rs/
git clone https://github.com/Henrizinn1006/megastore_search.git
cd megastore_search

cargo run    # rodar o sistema
cargo test   # rodar os testes
```

---

## 🧠 Algoritmo de ranking

| Campo do produto | Peso |
|-----------------|------|
| Nome | +5 |
| Marca | +3 |
| Categoria | +1 |

Os resultados são ordenados por score decrescente. Produtos com mesma categoria ou marca são conectados no grafo e retornados como recomendações.

---

## ✅ Testes automatizados

```bash
cargo test
```

Cobertos:
- Busca correta por palavra-chave
- Filtros por categoria e marca
- Integridade do sistema de recomendação por grafo

---

## 👨‍💻 Autor

**Henrique Tavares** — UNIFECAF
- GitHub: [@Henrizinn1006](https://github.com/Henrizinn1006)
- LinkedIn: [linkedin.com/in/henriquetavares1006](https://linkedin.com/in/henriquetavares1006)
