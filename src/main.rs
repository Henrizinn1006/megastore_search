use std::io;

mod data;
mod graph;
mod index;
mod models;
mod search;

use data::sample_products;
use graph::RecommendationGraph;
use index::ProductIndex;
use search::{autocomplete, search_products, SearchFilters};

fn main() {
	let products = sample_products();

	let index = ProductIndex::new(products.clone());
	let graph = RecommendationGraph::new(&products);

	println!("=== MegaStore Search ===");

	loop {
		println!("\nDigite sua busca (ou 'sair'):");

		let mut query = String::new();
		io::stdin().read_line(&mut query).unwrap();
		let query = query.trim();

		if query == "sair" {
			break;
		}

		// autocomplete
		println!("\nSugestões:");
		for s in autocomplete(&index, query) {
			println!("- {}", s);
		}

		let filters = SearchFilters::empty();

		let results = search_products(&index, query, &filters);

		println!("\nResultados:");
		for product in &results {
			println!(
				"- [{}] {} | {} | {} | R$ {:.2}",
				product.id,
				product.name,
				product.brand,
				product.category,
				product.price_cents as f64 / 100.0
			);
		}

		// recomendação do primeiro
		if let Some(first) = results.first() {
			println!("\nRecomendações para '{}':", first.name);

			for id in graph.recommend(first.id) {
				if let Some(p) = index.get_product(&id) {
					println!("- {}", p.name);
				}
			}
		}
	}

	println!("Encerrado.");
}
