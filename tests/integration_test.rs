use megastore_search::data::sample_products;
use megastore_search::graph::RecommendationGraph;
use megastore_search::index::ProductIndex;
use megastore_search::search::{search_products, SearchFilters};

#[test]
fn should_find_notebooks() {
	let products = sample_products();
	let index = ProductIndex::new(products);

	let filters = SearchFilters::empty();
	let results = search_products(&index, "notebook", &filters);

	assert!(!results.is_empty());
	assert!(results.iter().any(|p| p.name.contains("Notebook")));
}

#[test]
fn should_filter_by_category() {
	let products = sample_products();
	let index = ProductIndex::new(products);

	let filters = SearchFilters {
		brand: None,
		category: Some("Celulares".to_string()),
	};

	let results = search_products(&index, "smartphone", &filters);

	assert!(!results.is_empty());
	assert!(results.iter().all(|p| p.category == "Celulares"));
}

#[test]
fn should_recommend_related_products() {
	let products = sample_products();
	let graph = RecommendationGraph::new(&products);

	let recommendations = graph.recommend(7);

	assert!(!recommendations.is_empty());
}
