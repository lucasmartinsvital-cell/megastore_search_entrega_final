use megastore_search::product::Product;
use megastore_search::search::SearchEngine;

#[test]
fn should_search_product_by_name() {
    let mut engine = SearchEngine::new();

    let product = Product::new(1, "Notebook", "Dell", "Eletronicos", 3500.00);
    engine.index_product(product);

    let results = engine.search_by_name("Notebook");

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].name, "Notebook");
}

#[test]
fn should_search_product_by_brand() {
    let mut engine = SearchEngine::new();

    let product1 = Product::new(1, "Notebook", "Dell", "Eletronicos", 3500.00);
    let product2 = Product::new(2, "Mouse", "Dell", "Eletronicos", 150.00);

    engine.index_product(product1);
    engine.index_product(product2);

    let results = engine.search_by_brand("Dell");

    assert_eq!(results.len(), 2);
}

#[test]
fn should_search_product_by_category() {
    let mut engine = SearchEngine::new();

    let product = Product::new(1, "Camiseta", "Nike", "Vestuario", 120.00);
    engine.index_product(product);

    let results = engine.search_by_category("Vestuario");

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].category, "Vestuario");
}

#[test]
fn should_return_empty_when_product_does_not_exist() {
    let engine = SearchEngine::new();

    let results = engine.search_by_name("Produto Inexistente");

    assert!(results.is_empty());
}
