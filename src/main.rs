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
const Ok_Response: &str = "HTTP/1.1 200 OK\r\nContent-Type: application/json";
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
    let request = String::new();

    match stream.read(&mut buffer) {
        Ok(size) => {
            request.push_str(&String::from_utf8_lossy(&buffer[..size]).as_ref());

            let (status_line, content) = match &*request.as_str() {
                r if request_with("POST /users") => handle_post_request(r),
                r if request_with("GET /users/") => handle_get_request(r),
                r if request_with("GET /users") => handle_get_request(r),
                r if request_with("PUT /users") => handle_put_request(r),
                r if request_with("DELETE /users") => handle_delete_request(r),
                _ => (Not_Found_Response, "Not Found"),
            };

            stream.write_all(format!("{}{}", status_line, content).as_bytes()).unwrap();
        }
        Err(e) => {
            println!("Error reading request: {}", e);
        }
    }
}

fn request_with(pattern: &str) -> bool {
    request.contains(pattern)
}

fn handle_post_request(request: &str) -> (&str, &str) {
    (Ok_Response, "POST request received")
}

fn handle_get_request(request: &str) -> (&str, &str) {
    (Ok_Response, "GET request received")
}

fn handle_put_request(request: &str) -> (&str, &str) {
    (Ok_Response, "PUT request received")
}

fn handle_delete_request(request: &str) -> (&str, &str) {
    (Ok_Response, "DELETE request received")
}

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
