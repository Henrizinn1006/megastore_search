use std::collections::HashMap;

use crate::models::Product;

#[derive(Debug)]
pub struct RecommendationGraph {
	adjacency: HashMap<u32, Vec<(u32, i32)>>,
}

impl RecommendationGraph {
	pub fn new(products: &[Product]) -> Self {
		let mut adjacency: HashMap<u32, Vec<(u32, i32)>> = HashMap::new();

		for product in products {
			let mut related: Vec<(u32, i32)> = Vec::new();

			for other in products {
				if product.id == other.id {
					continue;
				}

				let mut score = 0;

				if product.category == other.category {
					score += 3;
				}

				if product.brand == other.brand {
					score += 2;
				}

				if score > 0 {
					related.push((other.id, score));
				}
			}

			related.sort_by(|a, b| b.1.cmp(&a.1));

			adjacency.insert(product.id, related);
		}

		Self { adjacency }
	}

	pub fn recommend(&self, product_id: u32) -> Vec<u32> {
		self.adjacency
			.get(&product_id)
			.unwrap_or(&Vec::new())
			.iter()
			.map(|(id, _)| *id)
			.collect()
	}
}
