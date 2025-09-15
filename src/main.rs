use postgres::{Client, NoTls};
use postgres::Error as PostgresError;
use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use std::env;
use serde_derive::{Serialize, Deserialize};

// Define the User struct with id, name, and email
#[derive(Serialize, Deserialize)]
struct User {
    id: Option<i32>,
    name: String,
    email: String,
}

// Database URL compiled into the binary at build time
// Set it when building: `DATABASE_URL=postgres://... cargo run`
const DATABASE_URL: &str = env!("DATABASE_URL");

// Constanst
const Ok_Response: &str = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n";
const Not_Found_Response: &str = "HTTP/1.1 404 Not Found\r\n\r\n";
const Internal_Server_Error_Response: &str = "HTTP/1.1 500 Internal Server Error\r\n\r\n";

// Define the main function
fn main() {
    // set database
    if let Err(e) = set_database() {
        println!("Error setting database: {}", e);
        return;
    }

    // start server and print port
    let listener = TcpListener::bind("0.0.0.0:8080").unwrap();
    println!("Server is running on port 8080"); 

    // handle client
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                handle_client(stream);
            }
            Err(e) => {
                println!("Error handling client: {}", e);
            }
        }
    }
}

// handle client function 
fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    let mut request = String::new();

    match stream.read(&mut buffer) {
        Ok(size) => {
            request.push_str(&String::from_utf8_lossy(&buffer[..size]).as_ref());

            let (status_line, content) = match &*request.as_str() {
                r if request_with(r, "POST /users") => handle_post_request(r),
                r if request_with(r, "GET /users/") => handle_get_request(r),
                r if request_with(r, "GET /users") => handle_get_all_request(r),
                r if request_with(r, "PUT /users/") => handle_put_request(r),
                r if request_with(r, "DELETE /users/") => handle_delete_request(r),
                _ => (String::from(Not_Found_Response), String::from("Not Found")),
            };

            stream.write_all(format!("{}{}", status_line, content).as_bytes()).unwrap();
        }
        Err(e) => {
            println!("Error reading request: {}", e);
        }
    }
}

fn request_with(request: &str, pattern: &str) -> bool {
    request.starts_with(pattern)
}

// Controllers functions

// Handle POST request
fn handle_post_request(request: &str) -> (String, String) {
    match (get_user_request_body(&request), Client::connect(DATABASE_URL, NoTls)) {
        (Ok(user), Ok(mut client)) => {
            client.execute(
                "INSERT INTO users (name, email) VALUES ($1, $2)",
                &[&user.name, &user.email]
            ).unwrap();
            (String::from(Ok_Response), String::from("User created successfully"))
        }
        _ => (String::from(Internal_Server_Error_Response), String::from("Error")), 
    }
}

// Handle GET request
fn handle_get_request(request: &str) -> (String, String) {
    match (get_id(&request).parse::<i32>(), Client::connect(DATABASE_URL, NoTls)) {
        (Ok(id), Ok(mut client)) => 
            match client.query_one("SELECT * FROM users WHERE id = $1", &[&id]) {
                Ok(row) => {
                    let user = User {
                        id: row.get(0),
                        name: row.get(1),
                        email: row.get(2),
                    };
                (String::from(Ok_Response), serde_json::to_string(&user).unwrap())
                }
                _ => (String::from(Not_Found_Response), String::from("User not found")),
            }
        _ => (String::from(Internal_Server_Error_Response), String::from("Error"))
    }
}

// Handle get all requests

fn handle_get_all_request(request: &str) -> (String, String) {
    match Client::connect(DATABASE_URL, NoTls){
        Ok(mut client) => {
            let mut users = Vec::new();

            for row in client.query("SELECT * FROM users", &[]).unwrap(){
                users.push(User{
                    id: row.get(0),
                    name: row.get(1),
                    email: row.get(2),
                });
            }
            (String::from(Ok_Response), serde_json::to_string(&users).unwrap())
        }
        _ => (String::from(Internal_Server_Error_Response), String::from("Error"))
    }
}

//handle put request
fn handle_put_request(request: &str) -> (String, String) {
    match (get_id(&request).parse::<i32>(), get_user_request_body(&request), Client::connect(DATABASE_URL, NoTls)){
        (Ok(id), Ok(user), Ok(mut client)) => {
            client.execute(
                "UPDATE users SET name = $1, email = $2 WHERE id = $3",
                &[&user.name, &user.email, &id]
            ).unwrap();
            (String::from(Ok_Response), String::from("User Updated"))
        },
        _ => (String::from(Internal_Server_Error_Response), String::from("Error"))
    }
}

// handle delete function
fn handle_delete_request(request: &str) -> (String, String) {
    match (get_id(&request).parse::<i32>(), Client::connect(DATABASE_URL, NoTls)){
        (Ok(id), Ok(mut client)) => {
            client.execute(
                "DELETE FROM users WHERE id = $1",
                &[&id]
            ).unwrap();

            (String::from(Ok_Response), String::from("User Deleted"))
        },
        _ => (String::from(Internal_Server_Error_Response), String::from("Error"))
    }
}

// setup DB
fn set_database() -> Result<(), PostgresError> {
    let mut client = Client::connect(DATABASE_URL, NoTls)?;

    //Create Table
    client.execute(
        "CREATE TABLE IF NOT EXISTS users (
        id SERIAL PRIMARY KEY, 
        name VARCHAR(255), 
        email VARCHAR(255)
        )", 
        &[]
    )?;

    Ok(())
}

fn get_id(request: &str) -> &str {
    request.split("/").nth(2).unwrap_or_default().split_whitespace().next().unwrap_or_default()
}

//deserialize user from request
fn get_user_request_body(request: &str) -> Result<User, serde_json::Error> {
    serde_json::from_str(request.split("\r\n\r\n").last().unwrap_or_default())
}
