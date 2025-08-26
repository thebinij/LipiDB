use db::{
    executor::QueryExecutor, parser::Parser, schema::Row,
    storage_engine::FileSystem,
};
use std::collections::HashMap;
mod db;

fn main() {
    let mut filesystem = FileSystem::new("database.db");
    
    // Create users table
    filesystem.create_table(
        "users",
        vec![
            "id".to_string(),
            "name".to_string(),
            "email".to_string(),
            "age".to_string(),
        ],
        Some("id"), // Specify 'id' as the primary key
    );

    // Insert first user
    filesystem
        .insert_row(
            "users",
            Row {
                data: HashMap::from([
                    ("id".to_string(), "1".to_string()),
                    ("name".to_string(), "Anthony Etienne".to_string()),
                    ("email".to_string(), "anthony.etienne@gmail.com".to_string()),
                    ("age".to_string(), "25".to_string()),
                ]),
            },
        )
        .unwrap();

    // Insert second user
    filesystem
        .insert_row(
            "users",
            Row {
                data: HashMap::from([
                    ("id".to_string(), "2".to_string()),
                    ("name".to_string(), "Jane Doe".to_string()),
                    ("email".to_string(), "jane.doe@example.com".to_string()),
                    ("age".to_string(), "31".to_string()),
                ]),
            },
        )
        .unwrap();

    // Test SELECT query
    let input = "SELECT id, email FROM users WHERE id = '2'";
    let ast = Parser::parse(input).unwrap();

    // Execute query
    let mut execution_engine = QueryExecutor::new(&mut filesystem);
    let result = execution_engine.execute(ast).unwrap();
    println!("Query result: {:?}", result);

    // Test DELETE query - remove users older than 30
    let delete_query = "DELETE FROM users WHERE age > 30";
    let delete_ast = Parser::parse(delete_query).unwrap();
    let _delete_result = execution_engine.execute(delete_ast).unwrap();
    println!("Deleted users older than 30");

    // // Test UPDATE query - update user with id = 1
    // let update_query = "UPDATE users SET name = 'Updated Anthony' WHERE id = 1";
    // let update_ast = Parser::parse(update_query).unwrap();
    // let update_result = execution_engine.execute(update_ast).unwrap();
    // println!("Update result: {:?}", update_result);

    // // Test INSERT query
    // let insert_query = "INSERT INTO users (id, name, email, age) VALUES (3, 'New User', 'new@example.com', 28)";
    // let insert_ast = Parser::parse(insert_query).unwrap();
    // let _insert_result = execution_engine.execute(insert_ast).unwrap();
    // println!("Inserted new user");

    // Show final table state
    println!("Final table state:");
    println!("{:?}", filesystem.storage_engine.tables);
}