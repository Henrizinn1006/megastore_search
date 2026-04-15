use crate::models::Product;

pub fn sample_products() -> Vec<Product> {
    vec![
        Product::new(1, "Notebook Gamer Nitro 5", "Acer", "Eletronicos", 450000),
        Product::new(2, "Notebook Inspiron 15", "Dell", "Eletronicos", 380000),
        Product::new(3, "Mouse Gamer RGB", "Logitech", "Perifericos", 15000),
        Product::new(4, "Teclado Mecanico Red", "HyperX", "Perifericos", 25000),
        Product::new(5, "Smartphone Galaxy S23", "Samsung", "Celulares", 320000),
        Product::new(6, "Smartphone iPhone 14", "Apple", "Celulares", 500000),
        Product::new(7, "Fone Bluetooth Tune 520", "JBL", "Audio", 22000),
        Product::new(8, "Caixa de Som Go 3", "JBL", "Audio", 18000),
        Product::new(9, "Monitor 24 Full HD", "LG", "Monitores", 70000),
        Product::new(10, "Monitor 27 Gamer 144Hz", "AOC", "Monitores", 120000),
    ]
}
