use std::collections::{HashMap, HashSet};

use crate::index::SearchIndex;
use crate::models::{ProductId, SearchQuery, SearchResult};
use crate::tokenizer::tokenize;

pub struct SearchEngine {
    pub index: SearchIndex,
}

impl SearchEngine {
    pub fn new(index: SearchIndex) -> Self {
        Self { index }
    }

    pub fn search(&self, query: &SearchQuery) -> Vec<SearchResult> {
        let mut candidate_ids = self.index.all_product_ids();
        let mut scores: HashMap<ProductId, usize> = HashMap::new();

        if let Some(text) = &query.text {
            let text_tokens = tokenize(text);

            if !text_tokens.is_empty() {
                let mut text_union: HashSet<ProductId> = HashSet::new();

                for token in text_tokens {
                    let matches = self.index.search_text_token(&token);

                    for id in &matches {
                        *scores.entry(*id).or_insert(0) += 10;
                    }

                    text_union.extend(matches);
                }

                candidate_ids = intersection(&candidate_ids, &text_union);
            }
        }

        if let Some(brand) = &query.brand {
            let brand_tokens = tokenize(brand);
            let mut brand_union: HashSet<ProductId> = HashSet::new();

            for token in brand_tokens {
                let matches = self.index.search_brand_token(&token);

                for id in &matches {
                    *scores.entry(*id).or_insert(0) += 20;
                }

                brand_union.extend(matches);
            }

            candidate_ids = intersection(&candidate_ids, &brand_union);
        }

        if let Some(category) = &query.category {
            let category_tokens = tokenize(category);
            let mut category_union: HashSet<ProductId> = HashSet::new();

            for token in category_tokens {
                let matches = self.index.search_category_token(&token);

                for id in &matches {
                    *scores.entry(*id).or_insert(0) += 15;
                }

                category_union.extend(matches);
            }

            candidate_ids = intersection(&candidate_ids, &category_union);
        }

        let mut results = Vec::new();

        for id in candidate_ids {
            if let Some(product) = self.index.get_product(&id) {
                if let Some(min_price) = query.min_price {
                    if product.price < min_price {
                        continue;
                    }
                }

                if let Some(max_price) = query.max_price {
                    if product.price > max_price {
                        continue;
                    }
                }

                if query.only_in_stock && product.stock == 0 {
                    continue;
                }

                results.push(SearchResult {
                    product: product.clone(),
                    score: *scores.get(&id).unwrap_or(&0),
                });
            }
        }

        results.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| {
                    a.product
                        .price
                        .partial_cmp(&b.product.price)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        });

        results
    }
}

fn intersection(a: &HashSet<ProductId>, b: &HashSet<ProductId>) -> HashSet<ProductId> {
    a.intersection(b).copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Product, SearchQuery};

    fn create_engine() -> SearchEngine {
        let mut index = SearchIndex::new();

        index.insert_product(Product::new(
            1,
            "Smartphone Galaxy S24",
            "Samsung",
            "Eletrônicos",
            "Smartphone com câmera avançada",
            3999.90,
            12,
        ));

        index.insert_product(Product::new(
            2,
            "Notebook Inspiron 15",
            "Dell",
            "Eletrônicos",
            "Notebook para estudo e trabalho",
            4599.00,
            8,
        ));

        index.insert_product(Product::new(
            3,
            "Cafeteira Elétrica Aroma",
            "Philips",
            "Casa",
            "Cafeteira prática",
            249.90,
            0,
        ));

        SearchEngine::new(index)
    }

    #[test]
    fn deve_buscar_por_texto() {
        let engine = create_engine();

        let query = SearchQuery::new().with_text("smartphone");
        let results = engine.search(&query);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].product.id, 1);
    }

    #[test]
    fn deve_buscar_por_categoria() {
        let engine = create_engine();

        let query = SearchQuery::new().with_category("Eletrônicos");
        let results = engine.search(&query);

        assert_eq!(results.len(), 2);
    }

    #[test]
    fn deve_filtrar_por_estoque() {
        let engine = create_engine();

        let query = SearchQuery::new()
            .with_category("Casa")
            .in_stock_only();

        let results = engine.search(&query);

        assert_eq!(results.len(), 0);
    }

    #[test]
    fn deve_filtrar_por_preco() {
        let engine = create_engine();

        let query = SearchQuery::new()
            .with_category("Eletrônicos")
            .with_max_price(4000.0);

        let results = engine.search(&query);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].product.id, 1);
    }
}