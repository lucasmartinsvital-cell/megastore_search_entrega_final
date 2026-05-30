use std::io::{self, Write};

use megastore_search::catalog::Catalog;
use megastore_search::product::Product;
use megastore_search::search::SearchEngine;

fn read_input(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().expect("Erro ao limpar o buffer.");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Erro ao ler entrada.");

    input.trim().to_string()
}

fn show_results(results: Vec<Product>) {
    if results.is_empty() {
        println!("Nenhum produto encontrado.");
    } else {
        println!("Produtos encontrados:");
        for product in results {
            product.display();
        }
    }
}

fn main() {
    let mut catalog = Catalog::new();
    let mut search_engine = SearchEngine::new();

    let sample_products = vec![
        Product::new(1, "Notebook", "Dell", "Eletronicos", 3500.00),
        Product::new(2, "Notebook", "Lenovo", "Eletronicos", 2800.00),
        Product::new(3, "Smartphone", "Samsung", "Eletronicos", 2200.00),
        Product::new(4, "Camiseta", "Nike", "Vestuario", 120.00),
        Product::new(5, "Tenis", "Nike", "Vestuario", 399.90),
        Product::new(6, "Sofa", "CasaBella", "Decoracao", 1500.00),
        Product::new(7, "Arroz", "Tio Joao", "Alimentos", 25.90),
    ];

    for product in sample_products {
        catalog.add_product(product.clone());
        search_engine.index_product(product);
    }

    loop {
        println!("\n=== Sistema de Busca MegaStore ===");
        println!("1 - Listar todos os produtos");
        println!("2 - Buscar por nome");
        println!("3 - Buscar por marca");
        println!("4 - Buscar por categoria");
        println!("0 - Sair");

        let option = read_input("Escolha uma opcao: ");

        match option.as_str() {
            "1" => {
                println!("Catalogo de produtos:");
                for product in catalog.list_products() {
                    product.display();
                }
            }
            "2" => {
                let name = read_input("Digite o nome do produto: ");
                let results = search_engine.search_by_name(&name);
                show_results(results);
            }
            "3" => {
                let brand = read_input("Digite a marca: ");
                let results = search_engine.search_by_brand(&brand);
                show_results(results);
            }
            "4" => {
                let category = read_input("Digite a categoria: ");
                let results = search_engine.search_by_category(&category);
                show_results(results);
            }
            "0" => {
                println!("Encerrando o sistema...");
                break;
            }
            _ => {
                println!("Opcao invalida.");
            }
        }
    }
}
