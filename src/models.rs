#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Product {
	pub id: u32,
	pub name: String,
	pub brand: String,
	pub category: String,
	pub price_cents: u32,
}

impl Product {
	pub fn new(id: u32, name: &str, brand: &str, category: &str, price_cents: u32) -> Self {
		Self {
			id,
			name: name.to_string(),
			brand: brand.to_string(),
			category: category.to_string(),
			price_cents,
		}
	}
}
