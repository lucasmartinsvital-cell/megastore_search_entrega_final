use std::collections::HashMap;
use crate::product::Product;

pub struct SearchEngine {
    name_index: HashMap<String, Vec<Product>>,
    brand_index: HashMap<String, Vec<Product>>,
    category_index: HashMap<String, Vec<Product>>,
}

impl SearchEngine {
    pub fn new() -> Self {
        Self {
            name_index: HashMap::new(),
            brand_index: HashMap::new(),
            category_index: HashMap::new(),
        }
    }

    pub fn index_product(&mut self, product: Product) {
        self.name_index
            .entry(product.name.to_lowercase())
            .or_insert(Vec::new())
            .push(product.clone());

        self.brand_index
            .entry(product.brand.to_lowercase())
            .or_insert(Vec::new())
            .push(product.clone());

        self.category_index
            .entry(product.category.to_lowercase())
            .or_insert(Vec::new())
            .push(product);
    }

    pub fn search_by_name(&self, name: &str) -> Vec<Product> {
        self.name_index
            .get(&name.to_lowercase())
            .cloned()
            .unwrap_or_else(Vec::new)
    }

    pub fn search_by_brand(&self, brand: &str) -> Vec<Product> {
        self.brand_index
            .get(&brand.to_lowercase())
            .cloned()
            .unwrap_or_else(Vec::new)
    }

    pub fn search_by_category(&self, category: &str) -> Vec<Product> {
        self.category_index
            .get(&category.to_lowercase())
            .cloned()
            .unwrap_or_else(Vec::new)
    }
}
