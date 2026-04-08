use megastore_search::index::SearchIndex;
use megastore_search::models::{Product, SearchQuery};
use megastore_search::search::SearchEngine;

#[test]
fn deve_realizar_busca_integrada_com_texto_categoria_e_estoque() {
    let mut index = SearchIndex::new();

    index.insert_product(Product::new(
        1,
        "Smartphone Galaxy S24",
        "Samsung",
        "Eletrônicos",
        "Smartphone com câmera avançada e 256GB",
        3999.90,
        12,
    ));

    index.insert_product(Product::new(
        2,
        "Cafeteira Elétrica Aroma",
        "Philips",
        "Casa",
        "Cafeteira prática para o dia a dia",
        249.90,
        0,
    ));

    index.insert_product(Product::new(
        3,
        "Smart TV 50 Polegadas 4K",
        "LG",
        "Eletrônicos",
        "Televisão 4K UHD com HDR e apps integrados",
        2899.00,
        6,
    ));

    let engine = SearchEngine::new(index);

    let query = SearchQuery::new()
        .with_text("smartphone")
        .with_category("Eletrônicos")
        .in_stock_only();

    let results = engine.search(&query);

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].product.id, 1);
    assert_eq!(results[0].product.brand, "Samsung");
}

#[test]
fn deve_retornar_vazio_quando_nao_houver_correspondencia() {
    let mut index = SearchIndex::new();

    index.insert_product(Product::new(
        1,
        "Arroz Integral 1kg",
        "Camil",
        "Alimentos",
        "Arroz integral tipo 1 pacote 1kg",
        9.99,
        120,
    ));

    let engine = SearchEngine::new(index);

    let query = SearchQuery::new().with_text("notebook gamer");
    let results = engine.search(&query);

    assert!(results.is_empty());
}