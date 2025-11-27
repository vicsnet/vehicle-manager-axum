use axum::{ Router, routing::{get, post}};

mod vehicle;

#[tokio::main]
async fn main() {
    // create axum router

    
    let router01 = Router::new()
    .route("/vehicle", get(vehicle::vehicle_get))
    .route("/vehicle", post(vehicle::vehicle_post));

    // Define the Ip and port listener (TCP)
    let address = "0.0.0.0:6570";
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();

    // axum serve to launch the web server
    axum::serve(listener, router01).await.unwrap();


}


