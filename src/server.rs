use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use mc_item_renderer::{render_to_bytes, AssetLoader, Renderer};
use serde::Deserialize;
use std::path::Path as StdPath;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tower_http::cors::{Any, CorsLayer};

struct AppState {
    loader: AssetLoader,
    renderer: Mutex<Renderer>,
}

#[derive(Deserialize)]
struct RenderParams {
    #[serde(default = "default_size")]
    size: u32,
    #[serde(default)]
    enchanted: bool,
}

fn default_size() -> u32 {
    64
}

#[tokio::main]
async fn main() {
    env_logger::init();

    let assets_path = std::env::var("ASSETS_PATH").unwrap_or_else(|_| "./assets".to_string());

    println!("Initializing GPU renderer...");
    let renderer = Renderer::new().expect("Failed to initialize GPU renderer");
    println!("GPU renderer initialized");

    let state = Arc::new(AppState {
        loader: AssetLoader::new(StdPath::new(&assets_path)),
        renderer: Mutex::new(renderer),
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        // Query param routes (legacy)
        .route("/render/{item_id}", get(render_handler))
        .route("/render/{namespace}/{item_id}", get(render_with_namespace_handler))
        // Path param routes (CDN-friendly, namespaced only)
        .route("/render/{namespace}/{item_id}/{size}", get(render_path_ns_handler))
        .route("/render/{namespace}/{item_id}/{size}/{enchanted}", get(render_path_ns_full_handler))
        .layer(cors)
        .with_state(state);

    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    println!("Starting server on {}", bind_addr);

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("Failed to bind to address");

    axum::serve(listener, app).await.expect("Server error");
}

async fn render_handler(
    Path(item_id): Path<String>,
    Query(params): Query<RenderParams>,
    State(state): State<Arc<AppState>>,
) -> Response {
    render_item_impl(&item_id, params, &state)
}

async fn render_with_namespace_handler(
    Path((namespace, item_id)): Path<(String, String)>,
    Query(params): Query<RenderParams>,
    State(state): State<Arc<AppState>>,
) -> Response {
    let full_id = format!("{}:{}", namespace, item_id);
    render_item_impl(&full_id, params, &state)
}

// CDN-friendly path parameter handlers (namespaced only)
async fn render_path_ns_handler(
    Path((namespace, item_id, size)): Path<(String, String, u32)>,
    State(state): State<Arc<AppState>>,
) -> Response {
    let full_id = format!("{}:{}", namespace, item_id);
    let params = RenderParams { size, enchanted: false };
    render_item_impl(&full_id, params, &state)
}

async fn render_path_ns_full_handler(
    Path((namespace, item_id, size, enchanted)): Path<(String, String, u32, bool)>,
    State(state): State<Arc<AppState>>,
) -> Response {
    let full_id = format!("{}:{}", namespace, item_id);
    let params = RenderParams { size, enchanted };
    render_item_impl(&full_id, params, &state)
}

fn render_item_impl(item_id: &str, params: RenderParams, state: &AppState) -> Response {
    // Validate size
    if params.size == 0 || params.size > 1024 {
        return (
            StatusCode::BAD_REQUEST,
            "Size must be between 1 and 1024",
        )
            .into_response();
    }

    let start = Instant::now();

    match render_to_bytes(
        item_id,
        params.size,
        params.enchanted,
        &state.loader,
        &state.renderer,
    ) {
        Ok((bytes, timings)) => {
            let total_us = start.elapsed().as_micros();

            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "image/png")
                .header(header::CACHE_CONTROL, "public, max-age=86400, immutable")
                .header("x-image-size", params.size.to_string())
                .header("x-time-total-us", total_us.to_string())
                .header("x-time-model-loading-us", timings.model_loading.as_micros().to_string())
                .header("x-time-mesh-generation-us", timings.mesh_generation.as_micros().to_string())
                .header("x-time-gpu-init-us", timings.gpu_init.as_micros().to_string())
                .header("x-time-rendering-us", timings.rendering.as_micros().to_string())
                .header("x-time-glint-us", timings.glint.as_micros().to_string())
                .header("x-time-encoding-us", timings.saving.as_micros().to_string())
                .body(axum::body::Body::from(bytes))
                .unwrap()
        }
        Err(e) => {
            let error_msg = e.to_string();

            if error_msg.contains("Failed to load item")
                || error_msg.contains("Failed to read items file")
                || error_msg.contains("No model found")
            {
                (StatusCode::NOT_FOUND, format!("Item not found: {}", item_id)).into_response()
            } else if error_msg.contains("Special render type") {
                (
                    StatusCode::BAD_REQUEST,
                    format!("Cannot render item: {}", error_msg),
                )
                    .into_response()
            } else {
                eprintln!("Render error for '{}': {:?}", item_id, e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Render failed: {}", error_msg),
                )
                    .into_response()
            }
        }
    }
}
