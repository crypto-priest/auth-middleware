use serde::{Deserialize, Serialize};

// JWT Claims structure
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,        // Subject (user ID/username)
    pub exp: usize,         // Expiration time (Unix timestamp)
    pub role: String,       // User role (for RBAC later)
}

// Login request body
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

// Login response
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
}

// Generic JSON response
#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub message: String,
}
