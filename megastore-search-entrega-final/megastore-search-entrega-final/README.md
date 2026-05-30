# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

Projeto acadêmico desenvolvido em **Rust** para otimizar buscas em catálogos de e-commerce utilizando estruturas de dados baseadas em **HashMap**.

## Autor

Lucas Martins Vital

## Objetivo

Criar um sistema de busca eficiente para o catálogo da MegaStore, permitindo localizar produtos rapidamente por nome, marca e categoria.

## Funcionalidades

- Cadastro de produtos de exemplo
- Listagem de produtos
- Busca por nome
- Busca por marca
- Busca por categoria
- Indexação eficiente com HashMap
- Menu interativo no terminal
- Testes automatizados

## Tecnologias Utilizadas

- Rust
- Cargo
- HashMap
- Git
- GitHub
- Cargo Test

## Estrutura do Projeto

```text
megastore-search/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── product.rs
│   ├── catalog.rs
│   └── search.rs
├── tests/
│   └── integration_test.rs
├── evidencias/
│   └── exemplo_execucao.txt
├── Cargo.toml
├── README.md
├── .gitignore
└── Documentacao_MegaStore_Completa.pdf
```

## Como Executar

1. Instale o Rust: https://www.rust-lang.org/tools/install

2. Abra o terminal dentro da pasta do projeto.

3. Execute:

```bash
cargo run
```

## Como Executar os Testes

```bash
cargo test
```

## Exemplos de Uso

Ao executar o sistema, será exibido um menu:

```text
1 - Listar todos os produtos
2 - Buscar por nome
3 - Buscar por marca
4 - Buscar por categoria
0 - Sair
```

Exemplo de busca por nome:

```text
Digite o nome do produto: Notebook
```

Resultado esperado:

```text
Notebook Dell
Notebook Lenovo
```

## Arquitetura do Sistema

O sistema foi organizado em módulos:

- `product.rs`: define a estrutura de produto
- `catalog.rs`: controla a lista de produtos
- `search.rs`: implementa o mecanismo de busca com HashMap
- `main.rs`: apresenta o menu interativo
- `lib.rs`: expõe os módulos para testes
- `tests/`: contém testes automatizados

## Estruturas de Dados

A principal estrutura utilizada foi o `HashMap`, que permite busca rápida por chave.

Os produtos são indexados por:

- Nome
- Marca
- Categoria

A busca possui complexidade média **O(1)**.

## Testes

O projeto possui testes para verificar:

- Busca por nome
- Busca por marca
- Busca por categoria
- Busca sem resultados

## Documentação

A documentação completa está disponível no arquivo:

```text
Documentacao_MegaStore_Completa.pdf
```

## Conclusão

O sistema demonstra como estruturas de dados eficientes podem melhorar a busca em catálogos de e-commerce, reduzindo o tempo de resposta e melhorando a experiência do usuário.
