use std::collections::{HashMap, HashSet};

use crate::models::{Product, ProductId};
use crate::tokenizer::tokenize;

pub struct SearchIndex {
    products: HashMap<ProductId, Product>,
    text_index: HashMap<String, HashSet<ProductId>>,
    brand_index: HashMap<String, HashSet<ProductId>>,
    category_index: HashMap<String, HashSet<ProductId>>,
}

impl SearchIndex {
    pub fn new() -> Self {
        Self {
            products: HashMap::new(),
            text_index: HashMap::new(),
            brand_index: HashMap::new(),
            category_index: HashMap::new(),
        }
    }

    pub fn insert_product(&mut self, product: Product) {
        let product_id = product.id;

        for token in tokenize(&format!("{} {}", product.name, product.description)) {
            self.text_index
                .entry(token)
                .or_insert_with(HashSet::new)
                .insert(product_id);
        }

        for token in tokenize(&product.brand) {
            self.brand_index
                .entry(token)
                .or_insert_with(HashSet::new)
                .insert(product_id);
        }

        for token in tokenize(&product.category) {
            self.category_index
                .entry(token)
                .or_insert_with(HashSet::new)
                .insert(product_id);
        }

        self.products.insert(product_id, product);
    }

    pub fn get_product(&self, id: &ProductId) -> Option<&Product> {
        self.products.get(id)
    }

    pub fn all_product_ids(&self) -> HashSet<ProductId> {
        self.products.keys().copied().collect()
    }

    pub fn search_text_token(&self, token: &str) -> HashSet<ProductId> {
        self.text_index.get(token).cloned().unwrap_or_default()
    }

    pub fn search_brand_token(&self, token: &str) -> HashSet<ProductId> {
        self.brand_index.get(token).cloned().unwrap_or_default()
    }

    pub fn search_category_token(&self, token: &str) -> HashSet<ProductId> {
        self.category_index.get(token).cloned().unwrap_or_default()
    }

    pub fn product_count(&self) -> usize {
        self.products.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Product;

    #[test]
    fn deve_inserir_produto_no_indice() {
        let mut index = SearchIndex::new();

        let product = Product::new(
            1,
            "Smartphone Galaxy S24",
            "Samsung",
            "Eletrônicos",
            "Câmera avançada",
            3999.90,
            10,
        );

        index.insert_product(product);

        assert_eq!(index.product_count(), 1);
        assert!(index.get_product(&1).is_some());
    }

    #[test]
    fn deve_indexar_por_texto() {
        let mut index = SearchIndex::new();

        let product = Product::new(
            1,
            "Notebook Inspiron",
            "Dell",
            "Eletrônicos",
            "Notebook com 16GB RAM",
            4500.0,
            5,
        );

        index.insert_product(product);

        let resultado = index.search_text_token("notebook");
        assert!(resultado.contains(&1));
    }

    #[test]
    fn deve_indexar_por_marca() {
        let mut index = SearchIndex::new();

        let product = Product::new(
            2,
            "Tênis Air Zoom",
            "Nike",
            "Vestuário",
            "Tênis esportivo",
            599.90,
            20,
        );

        index.insert_product(product);

        let resultado = index.search_brand_token("nike");
        assert!(resultado.contains(&2));
    }

    #[test]
    fn deve_indexar_por_categoria() {
        let mut index = SearchIndex::new();

        let product = Product::new(
            3,
            "Smart TV 50",
            "LG",
            "Eletrônicos",
            "TV 4K UHD",
            2899.0,
            3,
        );

        index.insert_product(product);

        let resultado = index.search_category_token("eletrônicos");
        assert!(resultado.contains(&3));
    }
}