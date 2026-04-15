use std::collections::HashMap;

use crate::models::Product;

#[derive(Debug)]
pub struct ProductIndex {
	pub products_by_id: HashMap<u32, Product>,
	pub term_index: HashMap<String, Vec<u32>>,
	pub brand_index: HashMap<String, Vec<u32>>,
	pub category_index: HashMap<String, Vec<u32>>,
}

impl ProductIndex {
	pub fn new(products: Vec<Product>) -> Self {
		let mut products_by_id = HashMap::new();
		let mut term_index: HashMap<String, Vec<u32>> = HashMap::new();
		let mut brand_index: HashMap<String, Vec<u32>> = HashMap::new();
		let mut category_index: HashMap<String, Vec<u32>> = HashMap::new();

		for product in products {
			let id = product.id;

			for token in tokenize(&product.name) {
				term_index.entry(token).or_default().push(id);
			}

			brand_index
				.entry(normalize(&product.brand))
				.or_default()
				.push(id);

			category_index
				.entry(normalize(&product.category))
				.or_default()
				.push(id);

			products_by_id.insert(id, product);
		}

		Self {
			products_by_id,
			term_index,
			brand_index,
			category_index,
		}
	}

	pub fn get_product(&self, id: &u32) -> Option<&Product> {
		self.products_by_id.get(id)
	}

	pub fn all_products(&self) -> Vec<&Product> {
		self.products_by_id.values().collect()
	}
}

pub fn normalize(text: &str) -> String {
	text.to_lowercase()
		.replace('á', "a")
		.replace('à', "a")
		.replace('â', "a")
		.replace('ã', "a")
		.replace('é', "e")
		.replace('ê', "e")
		.replace('í', "i")
		.replace('ó', "o")
		.replace('ô', "o")
		.replace('õ', "o")
		.replace('ú', "u")
		.replace('ç', "c")
}

pub fn tokenize(text: &str) -> Vec<String> {
	normalize(text)
		.split(|c: char| !c.is_alphanumeric())
		.filter(|t| !t.is_empty())
		.map(|t| t.to_string())
		.collect()
}
