use axum::{
    Json,
    response::IntoResponse,
    http::StatusCode,
};
use jsonwebtoken::{encode, Header, EncodingKey};
use crate::models::{Claims, LoginRequest, LoginResponse, MessageResponse};

// GET /login - Shows login instructions
pub async fn login_info() -> impl IntoResponse {
    println!("→ Handler: login_info");

    let response = Json(serde_json::json!({
        "message": "This endpoint requires a POST request",
        "method": "POST",
        "content-type": "application/json",
        "body": {
            "username": "any username",
            "password": "any password"
        },
        "example_curl": "curl -X POST http://localhost:3000/login -H \"Content-Type: application/json\" -d '{\"username\":\"test\",\"password\":\"pass\"}'"
    }));

    println!("← Handler: login_info - Returning instructions");
    (StatusCode::OK, response)
}

// POST /login - Creates a JWT token
pub async fn login(
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    println!("→ Handler: login");
    println!("   📦 Request body deconstructed:");
    println!("      - username: {}", payload.username);
    println!("      - password: [REDACTED]");

    // In a real app, you'd verify password against database
    // For demo purposes, we accept any password

    // Create JWT claims
    let expiration = (chrono::Utc::now() + chrono::Duration::hours(24))
        .timestamp() as usize;

    let claims = Claims {
        sub: payload.username.clone(),
        role: "user".to_string(), // Default role
        exp: expiration,
    };

    // Sign the JWT - hardcoded secret for this example
    // In production, load this from environment variables!
    let secret = "your-secret-key";

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| {
        println!("   ✗ Failed to create JWT token: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    println!("   ✓ JWT token created successfully");
    println!("← Handler: login - Returning token");

    Ok(Json(LoginResponse { token }))
}

// Public handler - no auth needed
pub async fn public_handler() -> impl IntoResponse {
    println!("→ Handler: public_handler");

    let response = Json(MessageResponse {
        message: "This is a public endpoint, no authentication required!".to_string()
    });

    println!("← Handler: public_handler - Returning public data");
    (StatusCode::OK, response)
}

// Protected handler - requires JWT authentication
pub async fn protected_handler(
    claims: auth_middleware::Claims,  // Automatically extracted by middleware
) -> impl IntoResponse {
    println!("→ Handler: protected_handler");
    println!("   User authenticated: {}", claims.sub);
    println!("   Role: {}", claims.role);

    let response = Json(serde_json::json!({
        "message": "Access granted! This is protected data.",
        "user": claims.sub,
        "role": claims.role
    }));

    println!("← Handler: protected_handler - Returning protected data");
    (StatusCode::OK, response)
}
