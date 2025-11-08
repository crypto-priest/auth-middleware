mod models;
mod handlers;

use axum::{
    Router,
    routing::get,
    response::Html,
    middleware,
    extract::Request,
    http::StatusCode,
};
use tower_http::cors::{CorsLayer, Any};
use handlers::{login, login_info, public_handler, protected_handler};
use auth_middleware::{jwt_auth_middleware, JwtConfig};

async fn serve_frontend() -> Html<&'static str> {
    Html(include_str!("../index.html"))
}

// Request logging middleware
async fn log_request(
    request: Request,
    next: middleware::Next,
) -> Result<axum::response::Response, StatusCode> {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let path = uri.path();

    println!("📥 Incoming request: {} {}", method, path);

    // Call the next middleware/handler
    let response = next.run(request).await;

    let status = response.status();
    println!("📤 Response: {} {} -> {}", method, path, status);

    Ok(response)
}

#[tokio::main]
async fn main() {
    println!("🔧 Initializing server...");

    // CORS configuration - allow frontend to call API
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    println!("✓ CORS configured");

    // JWT configuration - hardcoded secret for this example
    // In production, load this from environment variables!
    let jwt_config = JwtConfig::new("your-secret-key".to_string());

    println!("✓ JWT config created");

    // Build our application with routes

    // Protected routes - require JWT authentication
    let protected_routes = Router::new()
        .route("/protected", get(protected_handler))
        .layer(middleware::from_fn(jwt_auth_middleware))  // Apply JWT auth (inner - runs second)
        .layer(axum::Extension(jwt_config));  // Inject JWT config (outer - runs first)

    // Public routes - no authentication required
    let app = Router::new()
        .route("/", get(serve_frontend))
        .route("/login", get(login_info).post(login))
        .route("/public", get(public_handler))
        .merge(protected_routes)  // Merge protected routes
        .layer(middleware::from_fn(log_request))  // Request logging for all routes
        .layer(cors);

    println!("✓ Routes configured");

    // Run the server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("🚀 Server running on http://localhost:3000");
    println!("🌐 Frontend: http://localhost:3000");
    println!("📝 API endpoints:");
    println!("   POST   http://localhost:3000/login");
    println!("   GET    http://localhost:3000/public");
    println!("   GET    http://localhost:3000/protected");
    println!("════════════════════════════════════════════════");

    axum::serve(listener, app).await.unwrap();
}
