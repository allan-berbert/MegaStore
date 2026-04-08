use serde::{Deserialize, Serialize};

pub type ProductId = u64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: ProductId,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub description: String,
    pub price: f64,
    pub stock: u32,
}

impl Product {
    pub fn new(
        id: ProductId,
        name: &str,
        brand: &str,
        category: &str,
        description: &str,
        price: f64,
        stock: u32,
    ) -> Self {
        Self {
            id,
            name: name.to_string(),
            brand: brand.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            price,
            stock,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SearchQuery {
    pub text: Option<String>,
    pub brand: Option<String>,
    pub category: Option<String>,
    pub min_price: Option<f64>,
    pub max_price: Option<f64>,
    pub only_in_stock: bool,
}

impl SearchQuery {
    pub fn new() -> Self {
        Self {
            text: None,
            brand: None,
            category: None,
            min_price: None,
            max_price: None,
            only_in_stock: false,
        }
    }

    pub fn with_text(mut self, text: &str) -> Self {
        self.text = Some(text.to_string());
        self
    }

    pub fn with_brand(mut self, brand: &str) -> Self {
        self.brand = Some(brand.to_string());
        self
    }

    pub fn with_category(mut self, category: &str) -> Self {
        self.category = Some(category.to_string());
        self
    }

    pub fn with_min_price(mut self, price: f64) -> Self {
        self.min_price = Some(price);
        self
    }

    pub fn with_max_price(mut self, price: f64) -> Self {
        self.max_price = Some(price);
        self
    }

    pub fn in_stock_only(mut self) -> Self {
        self.only_in_stock = true;
        self
    }
}

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub product: Product,
    pub score: usize,
}