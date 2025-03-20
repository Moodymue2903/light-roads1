use dotenv::dotenv;
use std::env;

fn main() {
    dotenv().ok(); // Load .env file
    let grpc_url = env::var("GRPC_URL").expect("GRPC_URL not set");
    println!("GRPC_URL: {}", grpc_url);
}
