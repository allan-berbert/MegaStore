use std::env;

use megastore_search::index::SearchIndex;
use megastore_search::models::{Product, SearchQuery};
use megastore_search::search::SearchEngine;

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut query = SearchQuery::new();

    // Exemplo:
    // cargo run smartphone Eletrônicos stock

    if args.len() > 1 {
        query = query.with_text(&args[1]);
    }

    if args.len() > 2 {
        query = query.with_category(&args[2]);
    }

    if args.len() > 3 && args[3] == "stock" {
        query = query.in_stock_only();
    }

    // ===============================
    // PRODUTOS
    // ===============================

    let mut index = SearchIndex::new();

    let products = vec![
        
        Product::new(
            1,
            "Smartphone Galaxy S24",
            "Samsung",
            "Eletrônicos",
            "Smartphone com câmera avançada e 256GB",
            3999.90,
            12,
        ),
        Product::new(
            2,
            "Notebook Inspiron 15",
            "Dell",
            "Eletrônicos",
            "Notebook para trabalho e estudo com 16GB RAM",
            4599.00,
            8,
        ),
        Product::new(
            3,
            "Tênis Air Zoom",
            "Nike",
            "Vestuário",
            "Tênis esportivo confortável para corrida",
            599.90,
            25,
        ),
        Product::new(
            4,
            "Cafeteira Elétrica Aroma",
            "Philips",
            "Casa",
            "Cafeteira prática para o dia a dia",
            249.90,
            0,
        ),
        Product::new(
            5,
            "Arroz Integral 1kg",
            "Camil",
            "Alimentos",
            "Arroz integral tipo 1 pacote 1kg",
            9.99,
            120,
        ),
        Product::new(
            6,
            "Smart TV 50 Polegadas 4K",
            "LG",
            "Eletrônicos",
            "Televisão 4K UHD com HDR e apps integrados",
            2899.00,
            6,
        ),
        Product::new(
            7,
            "Cadeira Gamer Pro",
            "ThunderX3",
            "Móveis",
            "Cadeira ergonômica para escritório e jogos",
            1399.90,
            4,
        ),
        Product::new(
            8,
            "Smartphone iPhone 13",
            "Apple",
            "Eletrônicos",
            "iPhone com excelente câmera",
            4999.90,
            5,
        ),
        Product::new(
            9,
            "Smartphone Moto G84",
            "Motorola",
            "Eletrônicos",
            "Bom custo benefício com câmera",
            1799.90,
            10,
        ),
        Product::new(
            10,
            "Smartphone Xiaomi Redmi Note",
            "Xiaomi",
            "Eletrônicos",
            "Tela grande e câmera de alta resolução",
            1599.90,
            7,
        ),
    ];

    for product in products {
        index.insert_product(product);
    }

    let engine = SearchEngine::new(index);

    let results = engine.search(&query);

    println!("=== RESULTADOS DA BUSCA ===");

    if results.is_empty() {
        println!("Nenhum produto encontrado.");
    } else {
        for (i, result) in results.iter().take(10).enumerate() {
            println!(
                "{}. {} | Marca: {} | Categoria: {} | Preço: R$ {:.2} | Estoque: {} | Score: {}",
                i + 1,
                result.product.name,
                result.product.brand,
                result.product.category,
                result.product.price,
                result.product.stock,
                result.score
            );
        }
    }
}