use std::collections::{HashMap, HashSet};

use crate::index::{normalize, tokenize, ProductIndex};
use crate::models::Product;

#[derive(Debug)]
pub struct SearchFilters {
	pub brand: Option<String>,
	pub category: Option<String>,
}

impl SearchFilters {
	pub fn empty() -> Self {
		Self {
			brand: None,
			category: None,
		}
	}
}

pub fn search_products(
	index: &ProductIndex,
	query: &str,
	filters: &SearchFilters,
) -> Vec<Product> {
	let tokens = tokenize(query);

	let mut scores: HashMap<u32, i32> = HashMap::new();

	for product in index.products_by_id.values() {
		let mut score = 0;

		let name = normalize(&product.name);
		let brand = normalize(&product.brand);
		let category = normalize(&product.category);

		for token in &tokens {
			if name.contains(token) {
				score += 5;
			}

			if brand.contains(token) {
				score += 3;
			}

			if category.contains(token) {
				score += 1;
			}
		}

		if score > 0 {
			scores.insert(product.id, score);
		}
	}

	let mut candidate_ids: Vec<u32> = if scores.is_empty() {
		index.products_by_id.keys().copied().collect()
	} else {
		scores.keys().copied().collect()
	};

	if let Some(brand) = &filters.brand {
		let brand_key = normalize(brand);
		let allowed: HashSet<u32> = index
			.brand_index
			.get(&brand_key)
			.cloned()
			.unwrap_or_default()
			.into_iter()
			.collect();

		candidate_ids.retain(|id| allowed.contains(id));
	}

	if let Some(category) = &filters.category {
		let category_key = normalize(category);
		let allowed: HashSet<u32> = index
			.category_index
			.get(&category_key)
			.cloned()
			.unwrap_or_default()
			.into_iter()
			.collect();

		candidate_ids.retain(|id| allowed.contains(id));
	}

	let mut products: Vec<Product> = candidate_ids
		.into_iter()
		.filter_map(|id| index.get_product(&id).cloned())
		.collect();

	products.sort_by(|a, b| {
		scores[&b.id]
			.cmp(&scores[&a.id])
			.then_with(|| a.name.cmp(&b.name))
	});

	products
}

pub fn autocomplete(index: &ProductIndex, prefix: &str) -> Vec<String> {
	let prefix = normalize(prefix);

	let mut suggestions = Vec::new();

	for product in index.products_by_id.values() {
		let name = normalize(&product.name);

		if name.starts_with(&prefix) {
			suggestions.push(product.name.clone());
		}
	}

	suggestions.sort();
	suggestions.dedup();

	suggestions
}
