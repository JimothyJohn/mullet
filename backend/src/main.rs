#![warn(missing_docs)]
//! Lambda HTTP backend serving the shared [`app_core`] state over a REST API.

/// Database abstraction and DynamoDB / in-memory implementations.
pub mod db;

use app_core::{AppState, Customer, Page, Product, Project};
use aws_config::BehaviorVersion;
use db::{Database, DynamoDatabase};
use lambda_http::{run, service_fn, Body, Error, Request, Response};
use std::env;
use std::sync::Arc;

/// Main Lambda Entrypoint
#[tokio::main]
async fn main() -> Result<(), Error> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .without_time()
        .init();

    tracing::info!("Starting Backend Lambda (DynamoDB Edition)...");

    // Initialize AWS Client
    let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let client = aws_sdk_dynamodb::Client::new(&config);

    // Get Table Names from Env
    let t_proj = env::var("TABLE_PROJECTS").unwrap_or_else(|_| "projects".to_string());
    let t_cust = env::var("TABLE_CUSTOMERS").unwrap_or_else(|_| "customers".to_string());
    let t_prod = env::var("TABLE_PRODUCTS").unwrap_or_else(|_| "products".to_string());

    let db = Arc::new(DynamoDatabase::new(client, t_proj, t_cust, t_prod));

    run(service_fn(|req| function_handler(req, db.clone()))).await
}

async fn function_handler(req: Request, db: Arc<impl Database>) -> Result<Response<Body>, Error> {
    let method = req.method().clone();
    let uri = req.uri().path();

    tracing::info!("Request: {} {}", method, uri);

    match (method.as_str(), uri) {
        ("GET", "/state") => handle_get_state(db).await,
        ("POST", "/project") => handle_add_project(db, req).await,
        ("PUT", "/project") => handle_update_project(db, req).await,
        ("DELETE", "/project") => handle_delete_project(db, req).await,

        ("POST", "/customer") => handle_add_customer(db, req).await,
        ("PUT", "/customer") => handle_update_customer(db, req).await,
        ("DELETE", "/customer") => handle_delete_customer(db, req).await,

        ("POST", "/product") => handle_add_product(db, req).await,
        ("PUT", "/product") => handle_update_product(db, req).await,
        ("DELETE", "/product") => handle_delete_product(db, req).await,

        ("OPTIONS", _) => Ok(Response::builder()
            .status(200)
            .header("Access-Control-Allow-Origin", "*")
            .header(
                "Access-Control-Allow-Methods",
                "GET, POST, PUT, DELETE, OPTIONS",
            )
            .header("Access-Control-Allow-Headers", "Content-Type")
            .body(Body::Empty)
            .unwrap()),

        _ => Ok(Response::builder().status(404).body("Not Found".into())?),
    }
}

// --- Logic ---

async fn handle_get_state(db: Arc<impl Database>) -> Result<Response<Body>, Error> {
    let projects = db.get_projects().await.map_err(|e| {
        tracing::error!("Get Projects Error: {}", e);
        Error::from(e)
    })?;
    let customers = db.get_customers().await.map_err(Error::from)?;
    let products = db.get_products().await.map_err(Error::from)?;

    let mut state = AppState::default();
    state.current_page = Page::Dashboard;
    state.projects = projects.into_iter().collect();
    state.customers = customers.into_iter().collect();
    state.products = products.into_iter().collect();

    // Calculate next_id
    state.next_id = state
        .projects
        .iter()
        .map(|p| p.id)
        .max()
        .max(state.customers.iter().map(|c| c.id).max())
        .max(state.products.iter().map(|p| p.id).max())
        .unwrap_or(0)
        + 1;

    let body = serde_json::to_string(&state)?;
    Ok(json_response(body))
}

async fn handle_add_project(db: Arc<impl Database>, req: Request) -> Result<Response<Body>, Error> {
    let body = req.body();
    let p: Project = serde_json::from_slice(body).map_err(|e| {
        tracing::error!("Deserialize Error: {}", e);
        Error::from(e)
    })?;
    db.put_project(p).await.map_err(|e| {
        tracing::error!("Put Error: {}", e);
        Error::from(e)
    })?;
    Ok(json_response("{\"status\": \"ok\"}".into()))
}

async fn handle_update_project(
    db: Arc<impl Database>,
    req: Request,
) -> Result<Response<Body>, Error> {
    let body = req.body();
    let p: Project = serde_json::from_slice(body).map_err(|e| {
        tracing::error!("Deserialize Error: {}", e);
        Error::from(e)
    })?;
    db.update_project(p).await.map_err(|e| {
        tracing::error!("Update Error: {}", e);
        Error::from(e)
    })?;
    Ok(json_response("{\"status\": \"updated\"}".into()))
}

async fn handle_delete_project(
    db: Arc<impl Database>,
    req: Request,
) -> Result<Response<Body>, Error> {
    // Architectural Decision:
    // We use a JSON body `{"id": ...}` for DELETE requests instead of path parameters (e.g. `/project/123`).
    // While strictly RESTful APIs prefer path params, using a body allows us to reuse the exact same
    // Serde deseralization patterns as POST/PUT handlers and keeps the router implementation simpler.

    #[derive(serde::Deserialize)]
    struct DeleteReq {
        id: usize,
    }
    let body = req.body();
    let d: DeleteReq = serde_json::from_slice(body).map_err(Error::from)?;
    db.delete_project(d.id).await.map_err(Error::from)?;
    Ok(json_response("{\"status\": \"deleted\"}".into()))
}

async fn handle_add_customer(
    db: Arc<impl Database>,
    req: Request,
) -> Result<Response<Body>, Error> {
    let body = req.body();
    let c: Customer = serde_json::from_slice(body)?;
    db.put_customer(c).await.map_err(Error::from)?;
    Ok(json_response("{\"status\": \"ok\"}".into()))
}

async fn handle_update_customer(
    db: Arc<impl Database>,
    req: Request,
) -> Result<Response<Body>, Error> {
    let body = req.body();
    let c: Customer = serde_json::from_slice(body)?;
    db.update_customer(c).await.map_err(Error::from)?;
    Ok(json_response("{\"status\": \"updated\"}".into()))
}

async fn handle_delete_customer(
    db: Arc<impl Database>,
    req: Request,
) -> Result<Response<Body>, Error> {
    #[derive(serde::Deserialize)]
    struct DeleteReq {
        id: usize,
    }
    let body = req.body();
    let d: DeleteReq = serde_json::from_slice(body)?;
    db.delete_customer(d.id).await.map_err(Error::from)?;
    Ok(json_response("{\"status\": \"deleted\"}".into()))
}

async fn handle_add_product(db: Arc<impl Database>, req: Request) -> Result<Response<Body>, Error> {
    let body = req.body();
    let p: Product = serde_json::from_slice(body)?;
    db.put_product(p).await.map_err(Error::from)?;
    Ok(json_response("{\"status\": \"ok\"}".into()))
}

async fn handle_update_product(
    db: Arc<impl Database>,
    req: Request,
) -> Result<Response<Body>, Error> {
    let body = req.body();
    let p: Product = serde_json::from_slice(body)?;
    db.update_product(p).await.map_err(Error::from)?;
    Ok(json_response("{\"status\": \"updated\"}".into()))
}

async fn handle_delete_product(
    db: Arc<impl Database>,
    req: Request,
) -> Result<Response<Body>, Error> {
    #[derive(serde::Deserialize)]
    struct DeleteReq {
        id: usize,
    }
    let body = req.body();
    let d: DeleteReq = serde_json::from_slice(body)?;
    db.delete_product(d.id).await.map_err(Error::from)?;
    Ok(json_response("{\"status\": \"deleted\"}".into()))
}

fn json_response(body: String) -> Response<Body> {
    Response::builder()
        .status(200)
        .header("content-type", "application/json")
        .header("Access-Control-Allow-Origin", "*") // IMPORTANT: CORS for all responses
        .body(body.into())
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::InMemoryDatabase;
    use app_core::{Project, ProjectType};
    use lambda_http::{http, Body}; // Import http module

    #[tokio::test]
    async fn test_update_project() {
        let db = Arc::new(InMemoryDatabase::new());

        // 1. Insert initial project manually
        let p_init = Project {
            id: 1,
            name: "Initial Name".try_into().unwrap(),
            description: "Initial Desc".try_into().unwrap(),
            project_type: ProjectType::One,
            expensive: false,
        };
        db.put_project(p_init).await.unwrap();

        // 2. Create Update Request
        let p = Project {
            id: 1,
            name: "Updated Name".try_into().unwrap(),
            description: "Updated Desc".try_into().unwrap(),
            project_type: ProjectType::Two,
            expensive: true,
        };
        let body = serde_json::to_vec(&p).unwrap();
        let req = Request::new(Body::from(body));

        // 3. Call Handler direct logic (bypassing routing for this unit test)
        let resp = handle_update_project(db.clone(), req).await.unwrap();
        assert_eq!(resp.status(), 200);

        // 4. Verify DB
        let projects = db.get_projects().await.unwrap();
        let updated = projects.iter().find(|p| p.id == 1).unwrap();

        assert_eq!(updated.name, "Updated Name");
    }

    #[tokio::test]
    async fn test_delete_project_integration() {
        let db = Arc::new(InMemoryDatabase::new());
        // 1. Insert
        let p_init = Project {
            id: 999,
            name: "To Delete".try_into().unwrap(),
            description: "Desc".try_into().unwrap(),
            project_type: ProjectType::One,
            expensive: false,
        };
        db.put_project(p_init).await.unwrap();

        // 2. HTTP Request for DELETE
        // Note: function_handler expects a Request.
        // We construct a mocked Request object.
        let body = serde_json::to_string(&serde_json::json!({ "id": 999 })).unwrap();
        let request = http::Request::builder()
            .method("DELETE")
            .uri("/project")
            .body(Body::from(body))
            .unwrap();

        // 3. Call Routable Handler
        let resp = function_handler(request, db.clone()).await.unwrap();
        assert_eq!(resp.status(), 200);

        // 4. Verify
        let projects = db.get_projects().await.unwrap();
        assert!(projects.is_empty());
    }

    #[tokio::test]
    async fn test_post_project_integration() {
        // This tests the exact path blocking the user (500 error)
        let db = Arc::new(InMemoryDatabase::new());
        let p = Project {
            id: 50,
            name: "New Project".try_into().unwrap(),
            description: "Desc".try_into().unwrap(),
            project_type: ProjectType::Three,
            expensive: true,
        };
        let body = serde_json::to_vec(&p).unwrap();
        let request = http::Request::builder()
            .method("POST")
            .uri("/project")
            .body(Body::from(body))
            .unwrap();

        let resp = function_handler(request, db.clone()).await.unwrap();
        assert_eq!(resp.status(), 200);
    }

    #[tokio::test]
    async fn test_update_customer() {
        let db = Arc::new(InMemoryDatabase::new());

        let c_init = Customer {
            id: 1,
            name: "Old Name".try_into().unwrap(),
            email: "old@test.com".try_into().unwrap(),
            active: false,
        };
        db.put_customer(c_init).await.unwrap();

        let c = Customer {
            id: 1,
            name: "New Name".try_into().unwrap(),
            email: "new@test.com".try_into().unwrap(),
            active: true,
        };
        let body = serde_json::to_vec(&c).unwrap();
        let req = Request::new(Body::from(body));

        let resp = handle_update_customer(db.clone(), req).await.unwrap();
        assert_eq!(resp.status(), 200);

        let customers = db.get_customers().await.unwrap();
        let updated = customers.iter().find(|c| c.id == 1).unwrap();

        assert_eq!(updated.name, "New Name");
        assert_eq!(updated.email, "new@test.com");
        assert!(updated.active);
    }
}
